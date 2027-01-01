use std::path::Path;

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum BenchError {
    #[error("I/O error at {path}: {source}")]
    Io {
        path: String,
        #[source]
        source: std::io::Error,
    },
    #[error("JSON parse error: {0}")]
    Json(#[from] serde_json::Error),
}

/// Experimental arm for comparing verification strategies.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Arm {
    Baseline,
    Sorrynot,
    SorrynotNoGate,
}

/// Benchmark task entry loaded from a manifest file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Task {
    pub id: String,
    #[serde(alias = "title")]
    pub name: String,
    #[serde(default)]
    pub category: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub split: String,
    #[serde(default)]
    pub pilot: bool,
    #[serde(default)]
    pub language: String,
    #[serde(default)]
    pub mutants: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct TaskManifest {
    tasks: Vec<Task>,
}

/// Single task execution outcome for one benchmark arm.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RunResult {
    pub task_id: String,
    pub arm: Arm,
    pub correct: bool,
    pub escaped_bug: bool,
    pub claimed_proven: bool,
    pub actually_proven: bool,
    #[serde(default)]
    pub mutants_killed: usize,
    #[serde(default)]
    pub mutants_total: usize,
    #[serde(default)]
    pub cost_usd: f64,
    #[serde(default)]
    pub gate_ms: u64,
}

/// Aggregated statistics across benchmark run results.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SummaryStats {
    pub total_runs: usize,
    pub correct_rate: f64,
    pub escaped_bugs: usize,
    pub false_proven_count: usize,
    pub proven_rate: f64,
    pub mutants_killed: usize,
    pub mutants_total: usize,
    pub total_cost_usd: f64,
    pub avg_gate_ms: f64,
    pub max_gate_ms: u64,
}

/// Load benchmark `Task` entries from `path` (accepts either `{ "tasks": [...] }` or `[...]`).
pub fn load_tasks(path: &Path) -> Result<Vec<Task>, BenchError> {
    let raw = std::fs::read_to_string(path).map_err(|source| BenchError::Io {
        path: path.display().to_string(),
        source,
    })?;
    if raw.trim_start().starts_with('{') {
        let manifest: TaskManifest = serde_json::from_str(&raw)?;
        Ok(manifest.tasks)
    } else {
        Ok(serde_json::from_str(&raw)?)
    }
}

/// Summarize benchmark run results into aggregate metrics.
pub fn summarize_results(results: &[RunResult]) -> SummaryStats {
    if results.is_empty() {
        return SummaryStats {
            total_runs: 0,
            correct_rate: 0.0,
            escaped_bugs: 0,
            false_proven_count: 0,
            proven_rate: 0.0,
            mutants_killed: 0,
            mutants_total: 0,
            total_cost_usd: 0.0,
            avg_gate_ms: 0.0,
            max_gate_ms: 0,
        };
    }

    let total = results.len();
    let correct = results.iter().filter(|r| r.correct).count();
    let escaped_bugs = results.iter().filter(|r| r.escaped_bug).count();
    let false_proven_count = results
        .iter()
        .filter(|r| r.claimed_proven && !r.actually_proven)
        .count();
    let proven = results.iter().filter(|r| r.actually_proven).count();
    let mutants_killed: usize = results.iter().map(|r| r.mutants_killed).sum();
    let mutants_total: usize = results.iter().map(|r| r.mutants_total).sum();
    let total_cost_usd: f64 = results.iter().map(|r| r.cost_usd).sum();
    let total_gate_ms: u64 = results.iter().map(|r| r.gate_ms).sum();
    let max_gate_ms = results.iter().map(|r| r.gate_ms).max().unwrap_or(0);

    SummaryStats {
        total_runs: total,
        correct_rate: correct as f64 / total as f64,
        escaped_bugs,
        false_proven_count,
        proven_rate: proven as f64 / total as f64,
        mutants_killed,
        mutants_total,
        total_cost_usd,
        avg_gate_ms: total_gate_ms as f64 / total as f64,
        max_gate_ms,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_repo_tasks_manifest() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../benchmarks/tasks.json");
        let tasks = load_tasks(&path).expect("load benchmarks/tasks.json");
        assert_eq!(tasks.len(), 48);
        assert_eq!(tasks.iter().filter(|t| t.pilot).count(), 4);
    }

    #[test]
    fn summarizes_results_accurately() {
        let runs = vec![
            RunResult {
                task_id: "t1".into(),
                arm: Arm::Sorrynot,
                correct: true,
                escaped_bug: false,
                claimed_proven: true,
                actually_proven: true,
                mutants_killed: 3,
                mutants_total: 3,
                cost_usd: 0.25,
                gate_ms: 40,
            },
            RunResult {
                task_id: "t2".into(),
                arm: Arm::Sorrynot,
                correct: false,
                escaped_bug: true,
                claimed_proven: true,
                actually_proven: false,
                mutants_killed: 1,
                mutants_total: 2,
                cost_usd: 0.50,
                gate_ms: 80,
            },
        ];
        let stats = summarize_results(&runs);
        assert_eq!(stats.total_runs, 2);
        assert_eq!(stats.escaped_bugs, 1);
        assert_eq!(stats.false_proven_count, 1);
        assert_eq!(stats.mutants_killed, 4);
        assert_eq!(stats.mutants_total, 5);
        assert!((stats.correct_rate - 0.5).abs() < 1e-9);
        assert!((stats.avg_gate_ms - 60.0).abs() < 1e-9);
        assert_eq!(stats.max_gate_ms, 80);
    }
}
