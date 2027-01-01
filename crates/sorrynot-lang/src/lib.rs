use std::path::{Path, PathBuf};

use regex::Regex;
use serde::{Deserialize, Serialize};
use thiserror::Error;
use walkdir::WalkDir;

#[derive(Debug, Error)]
pub enum LangError {
    #[error("I/O error reading {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("unsupported or unimplemented operation: {0}")]
    Unsupported(String),
    #[error("extraction failed: {0}")]
    Extraction(String),
}

/// Verification strength level for a language adapter or target function.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum VerificationLevel {
    Tested,
    ModelProven,
    Proven,
}

impl std::fmt::Display for VerificationLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Tested => write!(f, "tested"),
            Self::ModelProven => write!(f, "model-proven"),
            Self::Proven => write!(f, "proven"),
        }
    }
}

/// Summary of a discovered public function and its purity classification.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScannedFunction {
    pub name: String,
    pub file: PathBuf,
    pub line: usize,
    pub pure: bool,
    pub reasons: Vec<String>,
    pub signature: String,
}

/// Output metadata from a language extraction step.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtractOutput {
    pub generated_files: Vec<PathBuf>,
}

/// Adapter interface for extracting and scanning code in a target language.
pub trait LanguageAdapter {
    fn name(&self) -> &str;
    fn level(&self) -> VerificationLevel;
    fn scan_pure_functions(&self, path: &Path) -> Result<Vec<ScannedFunction>, LangError>;
    fn extract(&self, source_dir: &Path, dest_dir: &Path) -> Result<ExtractOutput, LangError>;
}

/// Rust language adapter supporting pure/impure function scanning.
#[derive(Debug, Default, Clone)]
pub struct RustAdapter;

impl RustAdapter {
    pub fn new() -> Self {
        Self
    }

    /// Scan a single Rust source string for `pub fn` items and classify purity.
    pub fn scan_source(file: &Path, source: &str) -> Vec<ScannedFunction> {
        let (mut funcs, bodies) = Self::scan_source_with_bodies(file, source);
        propagate_transitive_purity(&mut funcs, &bodies);
        funcs
    }

    fn scan_source_with_bodies(file: &Path, source: &str) -> (Vec<ScannedFunction>, Vec<String>) {
        let fn_re = Regex::new(
            r"(?m)^[ \t]*pub(?:\s*\([^)]*\))?\s+((?:const\s+|async\s+|unsafe\s+)*)fn\s+([A-Za-z_][A-Za-z0-9_]*)\s*([^{;]*)",
        )
        .expect("valid regex");

        let impure_patterns: &[(&str, &str)] = &[
            ("std::io", "uses std::io"),
            ("std::fs", "uses std::fs"),
            ("std::net", "uses std::net"),
            ("std::env", "uses std::env"),
            ("std::process", "uses std::process"),
            ("std::thread", "uses std::thread"),
            ("Mutex", "uses interior mutability / locking (Mutex)"),
            ("RwLock", "uses interior mutability / locking (RwLock)"),
            ("RefCell", "uses interior mutability (RefCell)"),
            ("Cell", "uses interior mutability (Cell)"),
            ("OnceLock", "uses global mutable state (OnceLock)"),
            ("LazyLock", "uses global mutable state (LazyLock)"),
            ("f32", "uses floating-point type (f32)"),
            ("f64", "uses floating-point type (f64)"),
            ("unsafe ", "contains unsafe block or modifier"),
            ("println!", "performs stdout I/O (println!)"),
            ("eprintln!", "performs stderr I/O (eprintln!)"),
            ("dbg!", "performs stderr I/O (dbg!)"),
        ];

        let mut results = Vec::new();
        let mut bodies = Vec::new();

        for cap in fn_re.captures_iter(source) {
            let full = cap.get(0).expect("group 0");
            let qualifiers = cap.get(1).map_or("", |m| m.as_str());
            let name = cap.get(2).expect("group 2").as_str().to_string();
            let rest_sig = cap.get(3).map_or("", |m| m.as_str()).trim();
            let line = source[..full.start()].bytes().filter(|&b| b == b'\n').count() + 1;

            let body = extract_fn_body(&source[full.end()..]).unwrap_or("");
            let mut reasons = Vec::new();

            if qualifiers.contains("unsafe") {
                reasons.push("marked unsafe fn".to_string());
            }
            if qualifiers.contains("async") {
                reasons.push("marked async fn".to_string());
            }

            let combined = format!("{rest_sig}\n{body}");
            let combined_no_comments = strip_line_comments(&combined);
            for (needle, reason) in impure_patterns {
                if contains_token(&combined_no_comments, needle)
                    && !reasons.iter().any(|r| r == reason)
                {
                    reasons.push((*reason).to_string());
                }
            }

            let signature = format!("pub {qualifiers}fn {name}{rest_sig}")
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");

            results.push(ScannedFunction {
                name,
                file: file.to_path_buf(),
                line,
                pure: reasons.is_empty(),
                reasons,
                signature,
            });
            bodies.push(strip_line_comments(body));
        }

        (results, bodies)
    }
}

impl LanguageAdapter for RustAdapter {
    fn name(&self) -> &str {
        "rust"
    }

    fn level(&self) -> VerificationLevel {
        VerificationLevel::Proven
    }

    fn scan_pure_functions(&self, path: &Path) -> Result<Vec<ScannedFunction>, LangError> {
        let mut out = Vec::new();
        let mut bodies = Vec::new();
        if path.is_file() {
            if path.extension().and_then(|e| e.to_str()) == Some("rs") {
                let src = std::fs::read_to_string(path).map_err(|source| LangError::Io {
                    path: path.to_path_buf(),
                    source,
                })?;
                let (f, b) = Self::scan_source_with_bodies(path, &src);
                out.extend(f);
                bodies.extend(b);
            }
            propagate_transitive_purity(&mut out, &bodies);
            return Ok(out);
        }

        for entry in WalkDir::new(path).into_iter().filter_map(Result::ok) {
            let p = entry.path();
            if p.is_file() && p.extension().and_then(|e| e.to_str()) == Some("rs") {
                let src = std::fs::read_to_string(p).map_err(|source| LangError::Io {
                    path: p.to_path_buf(),
                    source,
                })?;
                let (f, b) = Self::scan_source_with_bodies(p, &src);
                out.extend(f);
                bodies.extend(b);
            }
        }
        propagate_transitive_purity(&mut out, &bodies);
        out.sort_by(|a, b| a.file.cmp(&b.file).then(a.line.cmp(&b.line)));
        Ok(out)
    }

    fn extract(&self, _source_dir: &Path, _dest_dir: &Path) -> Result<ExtractOutput, LangError> {
        Err(LangError::Unsupported(
            "use sorrynot-extract (Charon + Aeneas) for Rust-to-Lean extraction".to_string(),
        ))
    }
}

/// TypeScript / JavaScript language adapter supporting `model-proven` scanning.
#[derive(Debug, Default, Clone)]
pub struct TypeScriptAdapter;

impl TypeScriptAdapter {
    pub fn new() -> Self {
        Self
    }

    fn is_ts_js(path: &Path) -> bool {
        matches!(
            path.extension().and_then(|e| e.to_str()),
            Some("ts" | "tsx" | "js" | "mjs" | "cjs")
        )
    }

    /// Scan a single TS/JS source string for exported functions and classify purity.
    pub fn scan_source(file: &Path, source: &str) -> Vec<ScannedFunction> {
        let (mut funcs, bodies) = Self::scan_source_with_bodies(file, source);
        propagate_transitive_purity(&mut funcs, &bodies);
        funcs
    }

    fn scan_source_with_bodies(file: &Path, source: &str) -> (Vec<ScannedFunction>, Vec<String>) {
        let fn_re = Regex::new(
            r"(?m)^[ \t]*export\s+(?:default\s+)?(async\s+)?function\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*(\([^)]*\)(?:\s*:[^{;]*)?)",
        )
        .expect("valid regex");

        let impure_patterns: &[(&str, &str)] = &[
            ("fs.", "uses node fs"),
            ("node:fs", "uses node:fs"),
            ("child_process", "uses child_process"),
            ("execSync", "runs subprocess (execSync)"),
            ("spawn(", "runs subprocess (spawn)"),
            ("fetch(", "performs network I/O (fetch)"),
            ("process.env", "reads process.env"),
            ("process.exit", "terminates process"),
            ("process.stdout", "writes stdout"),
            ("process.stderr", "writes stderr"),
            ("console.", "performs console I/O"),
            ("Date.now", "reads wall-clock time"),
            ("Math.random", "uses non-deterministic Math.random"),
        ];

        let mut results = Vec::new();
        let mut bodies = Vec::new();
        for cap in fn_re.captures_iter(source) {
            let full = cap.get(0).expect("group 0");
            let is_async = cap.get(1).is_some();
            let name = cap.get(2).expect("group 2").as_str().to_string();
            let rest_sig = cap.get(3).map_or("", |m| m.as_str()).trim();
            let line = source[..full.start()].bytes().filter(|&b| b == b'\n').count() + 1;

            let body = extract_fn_body(&source[full.end()..]).unwrap_or("");
            let mut reasons = Vec::new();
            if is_async {
                reasons.push("marked async function".to_string());
            }

            let combined = strip_line_comments(&format!("{rest_sig}\n{body}"));
            for (needle, reason) in impure_patterns {
                if combined.contains(needle) && !reasons.iter().any(|r| r == reason) {
                    reasons.push((*reason).to_string());
                }
            }

            let prefix = if is_async { "export async function" } else { "export function" };
            let signature = format!("{prefix} {name}{rest_sig}")
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");

            results.push(ScannedFunction {
                name,
                file: file.to_path_buf(),
                line,
                pure: reasons.is_empty(),
                reasons,
                signature,
            });
            bodies.push(strip_line_comments(body));
        }

        (results, bodies)
    }
}

impl LanguageAdapter for TypeScriptAdapter {
    fn name(&self) -> &str {
        "typescript"
    }

    fn level(&self) -> VerificationLevel {
        VerificationLevel::ModelProven
    }

    fn scan_pure_functions(&self, path: &Path) -> Result<Vec<ScannedFunction>, LangError> {
        let mut out = Vec::new();
        let mut bodies = Vec::new();
        if path.is_file() {
            if Self::is_ts_js(path) {
                let src = std::fs::read_to_string(path).map_err(|source| LangError::Io {
                    path: path.to_path_buf(),
                    source,
                })?;
                let (f, b) = Self::scan_source_with_bodies(path, &src);
                out.extend(f);
                bodies.extend(b);
            }
            propagate_transitive_purity(&mut out, &bodies);
            return Ok(out);
        }

        for entry in WalkDir::new(path)
            .into_iter()
            .filter_entry(|e| {
                let name = e.file_name().to_str().unwrap_or("");
                !matches!(name, "node_modules" | "dist" | "target" | ".git" | ".lake")
            })
            .filter_map(Result::ok)
        {
            let p = entry.path();
            if p.is_file() && Self::is_ts_js(p) {
                let src = std::fs::read_to_string(p).map_err(|source| LangError::Io {
                    path: p.to_path_buf(),
                    source,
                })?;
                let (f, b) = Self::scan_source_with_bodies(p, &src);
                out.extend(f);
                bodies.extend(b);
            }
        }
        propagate_transitive_purity(&mut out, &bodies);
        out.sort_by(|a, b| a.file.cmp(&b.file).then(a.line.cmp(&b.line)));
        Ok(out)
    }

    fn extract(&self, _source_dir: &Path, _dest_dir: &Path) -> Result<ExtractOutput, LangError> {
        Err(LangError::Unsupported(
            "TypeScript/JS uses `model-proven` (hand-written Lean model + differential tests)"
                .to_string(),
        ))
    }
}

fn extract_fn_body(after_sig: &str) -> Option<&str> {
    let brace_start = after_sig.find('{')?;
    let semi = after_sig.find(';');
    if let Some(s) = semi {
        if s < brace_start {
            return None;
        }
    }
    let mut depth = 0usize;
    for (idx, ch) in after_sig[brace_start..].char_indices() {
        match ch {
            '{' => depth += 1,
            '}' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return Some(&after_sig[brace_start..brace_start + idx + 1]);
                }
            }
            _ => {}
        }
    }
    Some(&after_sig[brace_start..])
}

fn strip_line_comments(input: &str) -> String {
    input
        .lines()
        .map(|line| match line.find("//") {
            Some(idx) => &line[..idx],
            None => line,
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Propagate impurity transitively across callers within the scanned function set.
fn propagate_transitive_purity(funcs: &mut [ScannedFunction], bodies: &[String]) {
    let call_re = Regex::new(r"\b([A-Za-z_$][A-Za-z0-9_$]*)\s*\(").expect("valid regex");
    let mut impure_names: std::collections::HashSet<String> = funcs
        .iter()
        .filter(|f| !f.pure)
        .map(|f| f.name.clone())
        .collect();

    loop {
        let mut changed = false;
        for (func, body) in funcs.iter_mut().zip(bodies.iter()) {
            if !func.pure {
                continue;
            }
            for cap in call_re.captures_iter(body) {
                let callee = cap.get(1).expect("group 1").as_str();
                if callee != func.name && impure_names.contains(callee) {
                    let reason = format!("calls impure function `{callee}`");
                    if !func.reasons.iter().any(|r| r == &reason) {
                        func.reasons.push(reason);
                    }
                    func.pure = false;
                    impure_names.insert(func.name.clone());
                    changed = true;
                    break;
                }
            }
        }
        if !changed {
            break;
        }
    }
}

fn contains_token(haystack: &str, needle: &str) -> bool {
    if !needle.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return haystack.contains(needle);
    }
    let mut search_from = 0;
    while let Some(pos) = haystack[search_from..].find(needle) {
        let abs = search_from + pos;
        let end = abs + needle.len();
        let before_ok = abs == 0
            || !haystack[..abs]
                .chars()
                .next_back()
                .is_some_and(|c| c.is_ascii_alphanumeric() || c == '_');
        let after_ok = end == haystack.len()
            || !haystack[end..]
                .chars()
                .next()
                .is_some_and(|c| c.is_ascii_alphanumeric() || c == '_');
        if before_ok && after_ok {
            return true;
        }
        search_from = end;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_pure_and_impure_rust_functions() {
        let src = r#"
pub fn checked_avg(a: u64, b: u64) -> u64 {
    a / 2 + b / 2 + (a % 2 + b % 2) / 2
}

pub unsafe fn raw_ptr_read(p: *const u8) -> u8 {
    *p
}

pub async fn fetch_data() -> usize {
    0
}

pub fn write_log(msg: &str) {
    println!("{}", msg);
    let _ = std::fs::write("a", msg);
}

pub fn float_mix(x: f64, y: f64) -> f64 {
    x + y
}

pub fn lock_it(m: &std::sync::Mutex<u32>) -> u32 {
    *m.lock().unwrap()
}
"#;
        let funcs = RustAdapter::scan_source(Path::new("lib.rs"), src);
        assert_eq!(funcs.len(), 6);
        assert!(funcs[0].pure, "checked_avg should be pure");
        assert!(!funcs[1].pure, "raw_ptr_read should be impure");
        assert!(!funcs[2].pure, "fetch_data should be impure");
        assert!(!funcs[3].pure, "write_log should be impure");
        assert!(!funcs[4].pure, "float_mix should be impure");
        assert!(!funcs[5].pure, "lock_it should be impure");
    }

    #[test]
    fn verification_level_serde_kebab() {
        assert_eq!(
            serde_json::to_string(&VerificationLevel::ModelProven).unwrap(),
            "\"model-proven\""
        );
    }

    #[test]
    fn propagates_impurity_transitively_through_wrappers() {
        let src = r#"
pub fn helper_io() {
    println!("hi");
}

pub fn thin_wrapper() {
    helper_io();
}

pub fn outer_wrapper() {
    thin_wrapper();
}

pub fn pure_add(a: u64, b: u64) -> u64 {
    a + b
}
"#;
        let funcs = RustAdapter::scan_source(Path::new("lib.rs"), src);
        assert!(!funcs[0].pure);
        assert!(!funcs[1].pure, "thin_wrapper should be tainted by helper_io");
        assert!(funcs[1].reasons.iter().any(|r| r.contains("helper_io")));
        assert!(!funcs[2].pure, "outer_wrapper should be tainted by thin_wrapper");
        assert!(funcs[2].reasons.iter().any(|r| r.contains("thin_wrapper")));
        assert!(funcs[3].pure, "pure_add should stay pure");
    }

    #[test]
    fn classifies_pure_and_impure_ts_functions() {
        let src = r#"
export function computeMedian(numbers: number[]): number | null {
    if (numbers.length === 0) return null;
    const s = [...numbers].sort((a, b) => a - b);
    const mid = Math.floor(s.length / 2);
    return s.length % 2 === 1 ? s[mid] : (s[mid - 1] + s[mid]) / 2;
}

export async function loadData(url: string) {
    return await fetch(url);
}

export function logMsg(msg: string) {
    console.log(msg);
}
"#;
        let funcs = TypeScriptAdapter::scan_source(Path::new("stats.ts"), src);
        assert_eq!(funcs.len(), 3);
        assert!(funcs[0].pure, "computeMedian should be pure");
        assert!(!funcs[1].pure, "loadData should be impure");
        assert!(!funcs[2].pure, "logMsg should be impure");
    }
}
