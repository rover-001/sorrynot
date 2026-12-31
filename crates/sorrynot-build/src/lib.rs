use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use thiserror::Error;
use walkdir::WalkDir;

pub const MAX_RULES_BYTES: usize = 2048;

#[derive(Debug, Error)]
pub enum BuildError {
    #[error("rules file {path} exceeds {max} bytes (got {actual} bytes)")]
    RulesTooLarge {
        path: String,
        max: usize,
        actual: usize,
    },
    #[error("required source missing: {0}")]
    MissingSource(String),
    #[error("I/O error at {path}: {source}")]
    Io {
        path: String,
        #[source]
        source: std::io::Error,
    },
}

/// Output summary produced by `build_dist`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DistBuildReport {
    pub rules_bytes: usize,
    pub written_files: Vec<PathBuf>,
}

/// Generate `dist/` artifacts for Claude Code, Codex, and generic agents
/// from `rules/sorrynot.md` and `skills/sorrynot/`.
pub fn build_dist(repo_root: &Path, out_dir: &Path) -> Result<DistBuildReport, BuildError> {
    let rules_path = repo_root.join("rules").join("sorrynot.md");
    if !rules_path.is_file() {
        return Err(BuildError::MissingSource(rules_path.display().to_string()));
    }

    let rules = std::fs::read_to_string(&rules_path).map_err(|source| BuildError::Io {
        path: rules_path.display().to_string(),
        source,
    })?;

    if rules.len() > MAX_RULES_BYTES {
        return Err(BuildError::RulesTooLarge {
            path: rules_path.display().to_string(),
            max: MAX_RULES_BYTES,
            actual: rules.len(),
        });
    }

    let skills_dir = repo_root.join("skills").join("sorrynot");
    if !skills_dir.is_dir() {
        return Err(BuildError::MissingSource(skills_dir.display().to_string()));
    }

    let mut written_files = Vec::new();

    // Claude Code rules + skill
    let claude_rules = out_dir.join("claude").join("rules").join("sorrynot.md");
    write_file(&claude_rules, &rules)?;
    written_files.push(claude_rules);

    // Codex AGENTS.md snippet
    let codex_agents = out_dir.join("codex").join("AGENTS.md");
    let codex_content = format!("<!-- Generated from rules/sorrynot.md -->\n{rules}");
    write_file(&codex_agents, &codex_content)?;
    written_files.push(codex_agents);

    // Generic agent rules
    let generic_rules = out_dir.join("generic").join("sorrynot.md");
    write_file(&generic_rules, &rules)?;
    written_files.push(generic_rules);

    // Copy skills/sorrynot/** into each target directory
    for entry in WalkDir::new(&skills_dir).into_iter().filter_map(Result::ok) {
        if !entry.path().is_file() {
            continue;
        }
        let rel = entry
            .path()
            .strip_prefix(&skills_dir)
            .expect("entry is under skills_dir");
        let content = std::fs::read_to_string(entry.path()).map_err(|source| BuildError::Io {
            path: entry.path().display().to_string(),
            source,
        })?;
        for target in ["claude", "codex", "generic"] {
            let dest = out_dir.join(target).join("skills").join("sorrynot").join(rel);
            write_file(&dest, &content)?;
            written_files.push(dest);
        }
    }

    written_files.sort();
    Ok(DistBuildReport {
        rules_bytes: rules.len(),
        written_files,
    })
}

fn write_file(path: &Path, content: &str) -> Result<(), BuildError> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|source| BuildError::Io {
            path: parent.display().to_string(),
            source,
        })?;
    }
    std::fs::write(path, content).map_err(|source| BuildError::Io {
        path: path.display().to_string(),
        source,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_oversized_rules_file() {
        let tmp = std::env::temp_dir().join(format!(
            "sorrynot-build-test-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(tmp.join("rules")).unwrap();
        std::fs::create_dir_all(tmp.join("skills/sorrynot")).unwrap();
        std::fs::write(tmp.join("rules/sorrynot.md"), "a".repeat(MAX_RULES_BYTES + 1)).unwrap();
        std::fs::write(tmp.join("skills/sorrynot/SKILL.md"), "# skill").unwrap();

        let err = build_dist(&tmp, &tmp.join("dist")).unwrap_err();
        assert!(matches!(err, BuildError::RulesTooLarge { .. }));
        let _ = std::fs::remove_dir_all(&tmp);
    }
}
