use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sorrynot_lang::VerificationLevel;
use thiserror::Error;

pub const DEFAULT_ALLOWED_AXIOMS: &[&str] = &["propext", "Classical.choice", "Quot.sound"];

#[derive(Debug, Error)]
pub enum CoreError {
    #[error("I/O error at {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("TOML parse error: {0}")]
    TomlDe(#[from] toml::de::Error),
    #[error("TOML serialize error: {0}")]
    TomlSer(#[from] toml::ser::Error),
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
}

pub fn default_allowed_axioms() -> Vec<String> {
    DEFAULT_ALLOWED_AXIOMS
        .iter()
        .map(|s| (*s).to_string())
        .collect()
}

pub fn default_toolchain_lock() -> PathBuf {
    PathBuf::from("toolchain.lock")
}

/// Target function configured in `sorrynot.toml`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TargetConfig {
    pub function: String,
    pub source_file: PathBuf,
    pub lean_model: PathBuf,
    pub lean_proof: PathBuf,
    pub theorem_name: String,
    pub level: VerificationLevel,
    #[serde(default)]
    pub precondition: Option<String>,
}

/// Project configuration loaded from `sorrynot.toml`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Config {
    pub project: String,
    #[serde(default = "default_toolchain_lock")]
    pub toolchain_lock: PathBuf,
    #[serde(default = "default_allowed_axioms")]
    pub allowed_axioms: Vec<String>,
    #[serde(default)]
    pub targets: Vec<TargetConfig>,
}

impl Config {
    pub fn load(path: &Path) -> Result<Self, CoreError> {
        let content = std::fs::read_to_string(path).map_err(|source| CoreError::Io {
            path: path.to_path_buf(),
            source,
        })?;
        Ok(toml::from_str(&content)?)
    }

    pub fn save(&self, path: &Path) -> Result<(), CoreError> {
        let content = toml::to_string_pretty(self)?;
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent).map_err(|source| CoreError::Io {
                    path: parent.to_path_buf(),
                    source,
                })?;
            }
        }
        std::fs::write(path, content).map_err(|source| CoreError::Io {
            path: path.to_path_buf(),
            source,
        })
    }

    pub fn default_template(project: impl Into<String>) -> Self {
        Self {
            project: project.into(),
            toolchain_lock: default_toolchain_lock(),
            allowed_axioms: default_allowed_axioms(),
            targets: vec![],
        }
    }
}

/// Locked hashes for a single verified target in `sorrynot.lock`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LockedTarget {
    pub theorem_hash: String,
    #[serde(default)]
    pub precondition_hash: Option<String>,
    pub source_hash: String,
    #[serde(default)]
    pub model_hash: Option<String>,
}

/// Spec lockfile (`sorrynot.lock`) pinning approved theorem statements and source files.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpecLock {
    #[serde(default = "default_lock_version")]
    pub version: u32,
    #[serde(default)]
    pub targets: BTreeMap<String, LockedTarget>,
}

fn default_lock_version() -> u32 {
    1
}

impl SpecLock {
    pub fn new() -> Self {
        Self {
            version: 1,
            targets: BTreeMap::new(),
        }
    }

    pub fn load(path: &Path) -> Result<Self, CoreError> {
        let content = std::fs::read_to_string(path).map_err(|source| CoreError::Io {
            path: path.to_path_buf(),
            source,
        })?;
        Ok(toml::from_str(&content)?)
    }

    pub fn save(&self, path: &Path) -> Result<(), CoreError> {
        let content = toml::to_string_pretty(self)?;
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent).map_err(|source| CoreError::Io {
                    path: parent.to_path_buf(),
                    source,
                })?;
            }
        }
        std::fs::write(path, content).map_err(|source| CoreError::Io {
            path: path.to_path_buf(),
            source,
        })
    }
}

/// Dependency-hash cache (`cache.json`) supporting `sorrynot check --changed`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct HashCache {
    #[serde(default)]
    pub entries: BTreeMap<String, String>,
}

impl HashCache {
    pub fn load(path: &Path) -> Result<Self, CoreError> {
        if !path.exists() {
            return Ok(Self::default());
        }
        let content = std::fs::read_to_string(path).map_err(|source| CoreError::Io {
            path: path.to_path_buf(),
            source,
        })?;
        Ok(serde_json::from_str(&content)?)
    }

    pub fn save(&self, path: &Path) -> Result<(), CoreError> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent).map_err(|source| CoreError::Io {
                    path: parent.to_path_buf(),
                    source,
                })?;
            }
        }
        let content = serde_json::to_string_pretty(self)?;
        std::fs::write(path, content).map_err(|source| CoreError::Io {
            path: path.to_path_buf(),
            source,
        })
    }

    pub fn is_unchanged(&self, target: &str, hash: &str) -> bool {
        self.entries.get(target).is_some_and(|h| h == hash)
    }

    pub fn record(&mut self, target: impl Into<String>, hash: impl Into<String>) {
        self.entries.insert(target.into(), hash.into());
    }
}

/// Canonical proof status matching `plan.md`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status", content = "reason", rename_all = "kebab-case")]
pub enum ProofStatus {
    Proven,
    ModelProven,
    TestedNotProven(String),
    BugFound(String),
    NotDone(String),
}

impl std::fmt::Display for ProofStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Proven => write!(f, "proven"),
            Self::ModelProven => write!(f, "model-proven"),
            Self::TestedNotProven(reason) => write!(f, "tested, not proven ({reason})"),
            Self::BugFound(reason) => write!(f, "bug found ({reason})"),
            Self::NotDone(reason) => write!(f, "not done ({reason})"),
        }
    }
}

/// Outcome of a single gate check.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CheckResult {
    Passed,
    Failed,
    Skipped,
}

impl std::fmt::Display for CheckResult {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Passed => write!(f, "passed"),
            Self::Failed => write!(f, "failed"),
            Self::Skipped => write!(f, "skipped"),
        }
    }
}

/// Individual check entry within a target gate report.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GateCheck {
    pub name: String,
    pub result: CheckResult,
    pub detail: String,
}

impl GateCheck {
    pub fn passed(name: impl Into<String>, detail: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            result: CheckResult::Passed,
            detail: detail.into(),
        }
    }

    pub fn failed(name: impl Into<String>, detail: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            result: CheckResult::Failed,
            detail: detail.into(),
        }
    }

    pub fn skipped(name: impl Into<String>, detail: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            result: CheckResult::Skipped,
            detail: detail.into(),
        }
    }
}

/// Full gate report for a single target function.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GateReport {
    pub target: String,
    pub theorem: String,
    pub status: ProofStatus,
    pub passed: bool,
    pub checks: Vec<GateCheck>,
    pub timestamp: String,
}

impl GateReport {
    pub fn new(
        target: impl Into<String>,
        theorem: impl Into<String>,
        status: ProofStatus,
        checks: Vec<GateCheck>,
    ) -> Self {
        let passed = checks.iter().all(|c| c.result != CheckResult::Failed);
        Self {
            target: target.into(),
            theorem: theorem.into(),
            status,
            passed,
            checks,
            timestamp: chrono::Utc::now().to_rfc3339(),
        }
    }
}

/// Compute lowercase hex SHA-256 hash of a UTF-8 string.
pub fn sha256_str(input: &str) -> String {
    let digest = Sha256::digest(input.as_bytes());
    hex_encode(&digest)
}

/// Compute lowercase hex SHA-256 hash of a file's contents.
pub fn sha256_file(path: &Path) -> Result<String, CoreError> {
    let bytes = std::fs::read(path).map_err(|source| CoreError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    let digest = Sha256::digest(&bytes);
    Ok(hex_encode(&digest))
}

/// Compute a composite SHA-256 hash for a target from source, model, and proof contents.
pub fn compute_target_hash(source: &str, model: &str, proof: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(b"source:");
    hasher.update(source.as_bytes());
    hasher.update(b"\nmodel:");
    hasher.update(model.as_bytes());
    hasher.update(b"\nproof:");
    hasher.update(proof.as_bytes());
    hex_encode(&hasher.finalize())
}

/// Normalize whitespace in a Lean theorem statement signature for stable spec hashing.
pub fn normalize_lean_theorem(signature: &str) -> String {
    signature.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn hex_encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        let _ = write!(out, "{b:02x}");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn proof_status_display_matches_canonical_strings() {
        assert_eq!(ProofStatus::Proven.to_string(), "proven");
        assert_eq!(ProofStatus::ModelProven.to_string(), "model-proven");
        assert_eq!(
            ProofStatus::TestedNotProven("timeout".into()).to_string(),
            "tested, not proven (timeout)"
        );
        assert_eq!(
            ProofStatus::BugFound("overflow".into()).to_string(),
            "bug found (overflow)"
        );
        assert_eq!(
            ProofStatus::NotDone("missing".into()).to_string(),
            "not done (missing)"
        );
    }

    #[test]
    fn sha256_and_normalize_helpers_work() {
        let h1 = sha256_str("hello");
        assert_eq!(
            h1,
            "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824"
        );
        assert_eq!(
            normalize_lean_theorem("theorem   foo  (x : Nat) :\n  x = x"),
            "theorem foo (x : Nat) : x = x"
        );
    }

    #[test]
    fn config_roundtrip_toml() {
        let cfg = Config::default_template("demo");
        let s = toml::to_string_pretty(&cfg).unwrap();
        let parsed: Config = toml::from_str(&s).unwrap();
        assert_eq!(parsed.project, "demo");
        assert_eq!(parsed.allowed_axioms.len(), 3);
    }
}
