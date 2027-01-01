use std::path::{Path, PathBuf};
use std::process::Command;

use serde::{Deserialize, Serialize};
use thiserror::Error;
use walkdir::WalkDir;

#[derive(Debug, Error)]
pub enum ExtractError {
    #[error("required tool '{0}' not found in .tools/aeneas or PATH")]
    ToolNotFound(String),
    #[error("command '{cmd}' failed with status {status}: {stderr}")]
    CommandFailed {
        cmd: String,
        status: String,
        stderr: String,
    },
    #[error("I/O error at {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
}

/// Options controlling Charon + Aeneas extraction.
#[derive(Debug, Clone, Default)]
pub struct ExtractOptions {
    pub workspace_root: Option<PathBuf>,
    pub crate_name: Option<String>,
    pub extra_charon_args: Vec<String>,
    pub extra_aeneas_args: Vec<String>,
}

/// Result of running Charon + Aeneas on a Rust crate.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtractionResult {
    pub llbc_path: PathBuf,
    pub lean_files: Vec<PathBuf>,
    pub charon_path: PathBuf,
    pub aeneas_path: PathBuf,
}

/// Tool availability entry reported by `toolchain_info`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolStatus {
    pub name: String,
    pub found: bool,
    pub path: Option<PathBuf>,
    pub version: Option<String>,
}

/// Toolchain report for `sorrynot doctor`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolchainInfo {
    pub charon: ToolStatus,
    pub aeneas: ToolStatus,
}

/// Locate a tool binary in `<root>/.tools/aeneas/<name>` or `PATH`.
/// Returns an absolute/canonical path so it stays valid when invoked with a different `current_dir`.
pub fn find_tool(name: &str, workspace_root: Option<&Path>) -> Option<PathBuf> {
    if let Some(root) = workspace_root {
        let local = root.join(".tools").join("aeneas").join(name);
        if local.is_file() {
            return std::fs::canonicalize(&local).ok().or(Some(local));
        }
    }
    let cwd_local = PathBuf::from(".tools").join("aeneas").join(name);
    if cwd_local.is_file() {
        return std::fs::canonicalize(&cwd_local).ok().or(Some(cwd_local));
    }
    which_in_path(name)
}

fn which_in_path(name: &str) -> Option<PathBuf> {
    let path_var = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path_var) {
        let candidate = dir.join(name);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

fn probe_tool(name: &str, workspace_root: Option<&Path>) -> ToolStatus {
    let path = find_tool(name, workspace_root);
    let version = path.as_ref().and_then(|p| {
        Command::new(p)
            .arg("--version")
            .output()
            .ok()
            .and_then(|out| {
                if out.status.success() {
                    let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
                    if s.is_empty() {
                        Some(String::from_utf8_lossy(&out.stderr).trim().to_string())
                    } else {
                        Some(s)
                    }
                } else {
                    None
                }
            })
            .filter(|s| !s.is_empty())
    });

    ToolStatus {
        name: name.to_string(),
        found: path.is_some(),
        path,
        version,
    }
}

/// Inspect Charon and Aeneas availability for `sorrynot doctor`.
pub fn toolchain_info(workspace_root: Option<&Path>) -> ToolchainInfo {
    ToolchainInfo {
        charon: probe_tool("charon", workspace_root),
        aeneas: probe_tool("aeneas", workspace_root),
    }
}

/// Run `charon cargo --preset=aeneas` followed by `aeneas -backend lean`.
pub fn extract_crate(
    crate_dir: &Path,
    dest_dir: &Path,
    opts: &ExtractOptions,
) -> Result<ExtractionResult, ExtractError> {
    let root = opts.workspace_root.as_deref();
    let charon =
        find_tool("charon", root).ok_or_else(|| ExtractError::ToolNotFound("charon".into()))?;
    let aeneas =
        find_tool("aeneas", root).ok_or_else(|| ExtractError::ToolNotFound("aeneas".into()))?;

    std::fs::create_dir_all(dest_dir).map_err(|source| ExtractError::Io {
        path: dest_dir.to_path_buf(),
        source,
    })?;
    let dest_dir = std::fs::canonicalize(dest_dir).unwrap_or_else(|_| dest_dir.to_path_buf());
    let dest_dir = dest_dir.as_path();

    let name = opts
        .crate_name
        .clone()
        .or_else(|| {
            crate_dir
                .file_name()
                .and_then(|n| n.to_str())
                .map(str::to_string)
        })
        .unwrap_or_else(|| "crate".to_string());
    let llbc_path = dest_dir.join(format!("{name}.llbc"));

    let mut charon_cmd = Command::new(&charon);
    charon_cmd
        .current_dir(crate_dir)
        .args(["cargo", "--preset=aeneas", "--dest-file"])
        .arg(&llbc_path)
        .args(&opts.extra_charon_args);

    let charon_out = charon_cmd.output().map_err(|source| ExtractError::Io {
        path: charon.clone(),
        source,
    })?;
    if !charon_out.status.success() {
        return Err(ExtractError::CommandFailed {
            cmd: format!("{} cargo --preset=aeneas", charon.display()),
            status: charon_out.status.to_string(),
            stderr: String::from_utf8_lossy(&charon_out.stderr).trim().to_string(),
        });
    }

    let mut aeneas_cmd = Command::new(&aeneas);
    aeneas_cmd
        .args(["-backend", "lean"])
        .arg(&llbc_path)
        .arg("-dest")
        .arg(dest_dir)
        .args(&opts.extra_aeneas_args);

    let aeneas_out = aeneas_cmd.output().map_err(|source| ExtractError::Io {
        path: aeneas.clone(),
        source,
    })?;
    if !aeneas_out.status.success() {
        let stderr = String::from_utf8_lossy(&aeneas_out.stderr).trim().to_string();
        let stdout = String::from_utf8_lossy(&aeneas_out.stdout).trim().to_string();
        let detail = if stderr.is_empty() {
            stdout
        } else if stdout.is_empty() {
            stderr
        } else {
            format!("{stderr}\n{stdout}")
        };
        return Err(ExtractError::CommandFailed {
            cmd: format!("{} -backend lean", aeneas.display()),
            status: aeneas_out.status.to_string(),
            stderr: detail,
        });
    }

    let mut lean_files: Vec<PathBuf> = WalkDir::new(dest_dir)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|e| e.path().is_file() && e.path().extension().and_then(|x| x.to_str()) == Some("lean"))
        .map(|e| e.into_path())
        .collect();
    lean_files.sort();

    Ok(ExtractionResult {
        llbc_path,
        lean_files,
        charon_path: charon,
        aeneas_path: aeneas,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toolchain_info_runs_without_panic() {
        let info = toolchain_info(None);
        assert_eq!(info.charon.name, "charon");
        assert_eq!(info.aeneas.name, "aeneas");
    }
}
