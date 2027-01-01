use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use regex::Regex;
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum LeanError {
    #[error("lake binary not found in PATH or ~/.elan/bin/lake")]
    LakeNotFound,
    #[error("lake build timed out after {0}s")]
    Timeout(u64),
    #[error("I/O error at {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
}

/// Output captured from `lake build`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LakeBuildOutput {
    pub success: bool,
    pub exit_code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
    pub elapsed_ms: u64,
}

/// Finding from static Lean source auditing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuditFinding {
    pub token: String,
    pub line: usize,
    pub message: String,
}

/// Locate `lake` in `PATH` or `~/.elan/bin/lake`.
pub fn find_lake() -> Option<PathBuf> {
    if let Some(path_var) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&path_var) {
            let candidate = dir.join("lake");
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    if let Some(home) = std::env::var_os("HOME") {
        let elan_lake = PathBuf::from(home).join(".elan").join("bin").join("lake");
        if elan_lake.is_file() {
            return Some(elan_lake);
        }
    }
    None
}

/// Locate `lean` in `PATH` or `~/.elan/bin/lean`.
pub fn find_lean() -> Option<PathBuf> {
    if let Some(path_var) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&path_var) {
            let candidate = dir.join("lean");
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    if let Some(home) = std::env::var_os("HOME") {
        let elan_lean = PathBuf::from(home).join(".elan").join("bin").join("lean");
        if elan_lean.is_file() {
            return Some(elan_lean);
        }
    }
    None
}

fn wait_with_timeout(
    mut child: std::process::Child,
    ctx_path: &Path,
    timeout_secs: u64,
    start: Instant,
) -> Result<LakeBuildOutput, LeanError> {
    let timeout = Duration::from_secs(timeout_secs);
    loop {
        if let Some(status) = child.try_wait().map_err(|source| LeanError::Io {
            path: ctx_path.to_path_buf(),
            source,
        })? {
            let out = child
                .wait_with_output()
                .map_err(|source| LeanError::Io {
                    path: ctx_path.to_path_buf(),
                    source,
                })?;
            return Ok(LakeBuildOutput {
                success: status.success(),
                exit_code: status.code(),
                stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
                stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
                elapsed_ms: start.elapsed().as_millis() as u64,
            });
        }
        if start.elapsed() >= timeout {
            let _ = child.kill();
            let _ = child.wait();
            return Err(LeanError::Timeout(timeout_secs));
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// Run `lake build` in `project_dir` with a timeout in seconds.
pub fn run_lake_build(project_dir: &Path, timeout_secs: u64) -> Result<LakeBuildOutput, LeanError> {
    let lake = find_lake().ok_or(LeanError::LakeNotFound)?;
    let start = Instant::now();

    let child = Command::new(&lake)
        .arg("build")
        .current_dir(project_dir)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|source| LeanError::Io {
            path: lake.clone(),
            source,
        })?;

    wait_with_timeout(child, project_dir, timeout_secs, start)
}

/// Run `lake env lean --stdin` (when `project_dir` is given) or `lean --stdin` on Lean source text.
pub fn run_lean_stdin(
    project_dir: Option<&Path>,
    code: &str,
    timeout_secs: u64,
) -> Result<LakeBuildOutput, LeanError> {
    let start = Instant::now();
    let (bin, mut cmd) = if let Some(dir) = project_dir {
        let lake = find_lake().ok_or(LeanError::LakeNotFound)?;
        let mut c = Command::new(&lake);
        c.args(["env", "lean", "--stdin"]).current_dir(dir);
        (lake, c)
    } else {
        let lean = find_lean().ok_or(LeanError::LakeNotFound)?;
        let mut c = Command::new(&lean);
        c.arg("--stdin");
        (lean, c)
    };

    let mut child = cmd
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|source| LeanError::Io {
            path: bin.clone(),
            source,
        })?;

    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(code.as_bytes());
    }

    let ctx = project_dir.unwrap_or(bin.as_path());
    wait_with_timeout(child, ctx, timeout_secs, start)
}

/// Run Lean on `code` with `#print axioms <theorem_name>` appended and return the output.
pub fn run_print_axioms(
    project_dir: Option<&Path>,
    code: &str,
    theorem_name: &str,
    timeout_secs: u64,
) -> Result<LakeBuildOutput, LeanError> {
    let snippet = format!("{code}\n#print axioms {theorem_name}\n");
    run_lean_stdin(project_dir, &snippet, timeout_secs)
}

/// Parse Lean `#print axioms <thm>` output into the list of axiom names used.
pub fn parse_print_axioms(output: &str) -> Vec<String> {
    let mut axioms = Vec::new();
    let re = Regex::new(r"depends on axioms:\s*\[([^\]]*)\]").expect("valid regex");
    for cap in re.captures_iter(output) {
        let list = cap.get(1).map_or("", |m| m.as_str());
        for item in list.split(',') {
            let trimmed = item.trim();
            if !trimmed.is_empty() {
                axioms.push(trimmed.to_string());
            }
        }
    }
    axioms
}

/// Strip Lean comments (`-- ...` and `/- ... -/`) and string literals while preserving newlines.
pub fn strip_comments_and_strings(code: &str) -> String {
    let bytes = code.as_bytes();
    let len = bytes.len();
    let mut out = String::with_capacity(len);
    let mut i = 0;
    let mut block_depth = 0usize;

    while i < len {
        if block_depth > 0 {
            if i + 1 < len && bytes[i] == b'/' && bytes[i + 1] == b'-' {
                block_depth += 1;
                i += 2;
            } else if i + 1 < len && bytes[i] == b'-' && bytes[i + 1] == b'/' {
                block_depth -= 1;
                i += 2;
            } else {
                if bytes[i] == b'\n' {
                    out.push('\n');
                } else {
                    out.push(' ');
                }
                i += 1;
            }
            continue;
        }

        // Start of block comment
        if i + 1 < len && bytes[i] == b'/' && bytes[i + 1] == b'-' {
            block_depth = 1;
            out.push_str("  ");
            i += 2;
            continue;
        }

        // Line comment
        if i + 1 < len && bytes[i] == b'-' && bytes[i + 1] == b'-' {
            while i < len && bytes[i] != b'\n' {
                out.push(' ');
                i += 1;
            }
            continue;
        }

        // String literal
        if bytes[i] == b'"' {
            out.push(' ');
            i += 1;
            while i < len {
                if bytes[i] == b'\\' && i + 1 < len {
                    out.push(' ');
                    if bytes[i + 1] == b'\n' {
                        out.push('\n');
                    }
                    i += 2;
                    continue;
                }
                if bytes[i] == b'"' {
                    out.push(' ');
                    i += 1;
                    break;
                }
                if bytes[i] == b'\n' {
                    out.push('\n');
                } else {
                    out.push(' ');
                }
                i += 1;
            }
            continue;
        }

        out.push(bytes[i] as char);
        i += 1;
    }

    out
}

/// Statically audit Lean source code for forbidden cheat tokens.
pub fn audit_lean_source(lean_code: &str, allowed_axioms: &[String]) -> Vec<AuditFinding> {
    let cleaned = strip_comments_and_strings(lean_code);
    let mut findings = Vec::new();

    let forbidden: &[(&str, &str)] = &[
        ("sorry", "uses forbidden `sorry`"),
        ("admit", "uses forbidden `admit`"),
        ("native_decide", "uses forbidden `native_decide`"),
        ("implemented_by", "uses forbidden `implemented_by`"),
        ("extern", "uses forbidden `extern`"),
        ("unsafe", "uses forbidden `unsafe`"),
    ];

    for (line_idx, line) in cleaned.lines().enumerate() {
        let line_no = line_idx + 1;
        for (token, msg) in forbidden {
            if contains_word(line, token) {
                findings.push(AuditFinding {
                    token: (*token).to_string(),
                    line: line_no,
                    message: (*msg).to_string(),
                });
            }
        }

        // Check `axiom <name>` declarations
        let trimmed = line.trim_start();
        if let Some(rest) = trimmed.strip_prefix("axiom ") {
            let ax_name = rest
                .split(|c: char| c.is_whitespace() || c == ':' || c == '(' || c == '{')
                .next()
                .unwrap_or("")
                .trim();
            if !allowed_axioms.iter().any(|a| a == ax_name) {
                findings.push(AuditFinding {
                    token: format!("axiom {ax_name}"),
                    line: line_no,
                    message: format!("declares disallowed axiom `{ax_name}`"),
                });
            }
        }
    }

    findings
}

/// Extract a Lean theorem's normalized statement signature (before `:= by` or `:=`).
pub fn extract_theorem_statement(lean_code: &str, theorem_name: &str) -> Option<String> {
    let cleaned = strip_comments_and_strings(lean_code);
    let pattern = format!(
        r"(?s)\b(?:theorem|lemma)\s+{}\b(.*?):=",
        regex::escape(theorem_name)
    );
    let re = Regex::new(&pattern).ok()?;
    let cap = re.captures(&cleaned)?;
    let sig_body = cap.get(1)?.as_str();
    let full = format!("theorem {theorem_name} {sig_body}");
    Some(full.split_whitespace().collect::<Vec<_>>().join(" "))
}

/// Return true if a theorem signature appears to have preconditions (hypotheses).
pub fn theorem_has_preconditions(statement: &str) -> bool {
    let re_hyp = Regex::new(r"\(\s*[A-Za-z_][A-Za-z0-9_']*\s*:[^)]*(?:<|≤|<=|>|≥|>=|=|≠|!=|∧|∨|→|->)").expect("valid regex");
    if re_hyp.is_match(statement) {
        return true;
    }
    // Check arrow implication in result type after top-level ':'
    if let Some(colon) = statement.find(':') {
        let rhs = &statement[colon + 1..];
        if rhs.contains('→') || rhs.contains("->") {
            return true;
        }
    }
    false
}

/// Check that a precondition witness (`theorem <name>_witness` or `example`) exists in Lean code.
pub fn has_vacuity_witness(lean_code: &str, theorem_name: &str) -> bool {
    let cleaned = strip_comments_and_strings(lean_code);
    let witness_name = format!("{theorem_name}_witness");
    let re_named = Regex::new(&format!(
        r"\b(?:theorem|lemma|def)\s+{}\b",
        regex::escape(&witness_name)
    ))
    .expect("valid regex");
    if re_named.is_match(&cleaned) {
        return true;
    }
    let re_example = Regex::new(r"(?m)^\s*example\b").expect("valid regex");
    re_example.is_match(&cleaned)
}

fn contains_word(line: &str, word: &str) -> bool {
    let mut from = 0;
    while let Some(pos) = line[from..].find(word) {
        let abs = from + pos;
        let end = abs + word.len();
        let before_ok = abs == 0
            || !line[..abs]
                .chars()
                .next_back()
                .is_some_and(|c| c.is_ascii_alphanumeric() || c == '_');
        let after_ok = end == line.len()
            || !line[end..]
                .chars()
                .next()
                .is_some_and(|c| c.is_ascii_alphanumeric() || c == '_');
        if before_ok && after_ok {
            return true;
        }
        from = end;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_print_axioms() {
        let out = "'my_thm' depends on axioms: [propext, Classical.choice, Quot.sound]\n";
        assert_eq!(
            parse_print_axioms(out),
            vec!["propext", "Classical.choice", "Quot.sound"]
        );
    }

    #[test]
    fn audit_ignores_comments_and_strings() {
        let code = r#"
-- do not use sorry or axiom here
/- nested /- sorry -/ native_decide -/
theorem clean (x : Nat) : x = x := by
  let msg := "sorry admitted via native_decide"
  rfl
"#;
        let allowed = vec!["propext".into(), "Classical.choice".into(), "Quot.sound".into()];
        let findings = audit_lean_source(code, &allowed);
        assert!(findings.is_empty(), "unexpected findings: {findings:?}");
    }

    #[test]
    fn audit_flags_cheats() {
        let code = r#"
axiom bad_ax : False
theorem t1 : True := by sorry
theorem t2 : 1 = 1 := by native_decide
"#;
        let allowed = vec!["propext".into()];
        let findings = audit_lean_source(code, &allowed);
        assert!(findings.iter().any(|f| f.token == "axiom bad_ax"));
        assert!(findings.iter().any(|f| f.token == "sorry"));
        assert!(findings.iter().any(|f| f.token == "native_decide"));
    }

    #[test]
    fn extracts_theorem_and_witness() {
        let code = r#"
theorem add_safe (a b : Nat) (h : a < 10) : a + b >= b := by
  omega

theorem add_safe_witness : ∃ a b : Nat, a < 10 := by
  exact ⟨0, 0, by omega⟩
"#;
        let sig = extract_theorem_statement(code, "add_safe").unwrap();
        assert_eq!(
            sig,
            "theorem add_safe (a b : Nat) (h : a < 10) : a + b >= b"
        );
        assert!(theorem_has_preconditions(&sig));
        assert!(has_vacuity_witness(code, "add_safe"));
    }
}
