use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use sorrynot_bench::{load_tasks, summarize_results, RunResult};
use sorrynot_build::build_dist;
use sorrynot_core::{
    compute_target_hash, normalize_lean_theorem, sha256_str, CheckResult, Config, GateReport,
    HashCache, LockedTarget, SpecLock, TargetConfig,
};
use sorrynot_extract::{extract_crate, toolchain_info, ExtractOptions};
use sorrynot_gate::{run_gate, run_gate_with_lean_contents, GateOptions};
use sorrynot_lang::{LanguageAdapter, RustAdapter, TypeScriptAdapter, VerificationLevel};
use sorrynot_lean::{
    extract_theorem_statement, find_lake, parse_print_axioms, run_print_axioms,
};

#[derive(Debug, Parser)]
#[command(name = "sorrynot", version, about = "Formal proof gate for Rust-to-Lean verification")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Debug, Subcommand)]
enum Commands {
    /// Write default sorrynot.toml and sorrynot.lock templates.
    Init {
        #[arg(default_value = ".")]
        dir: PathBuf,
        #[arg(long)]
        name: Option<String>,
    },
    /// Run Charon + Aeneas extraction on a Rust crate.
    Extract {
        crate_dir: PathBuf,
        #[arg(short, long, default_value = "proofs/generated")]
        dest: PathBuf,
    },
    /// Run the 8-check verification gate on configured targets.
    Check {
        #[arg(long, default_value = "sorrynot.toml")]
        config: PathBuf,
        #[arg(long, default_value = "sorrynot.lock")]
        lock: PathBuf,
        #[arg(long)]
        json: bool,
        #[arg(long)]
        changed: bool,
        #[arg(long)]
        skip_build: bool,
        #[arg(long)]
        no_extract: bool,
        #[arg(long)]
        mutate: bool,
        #[arg(long)]
        lean_dir: Option<PathBuf>,
    },
    /// Compute and write approved normalized theorem/source/model hashes to sorrynot.lock.
    Lock {
        #[arg(long, default_value = "sorrynot.toml")]
        config: PathBuf,
        #[arg(long, default_value = "sorrynot.lock")]
        lock: PathBuf,
        /// Lock only the named target function (defaults to all targets in config).
        #[arg(long)]
        target: Option<String>,
    },
    /// Print a human-readable markdown/text report from gate results.
    Report {
        #[arg(long, default_value = "sorrynot.toml")]
        config: PathBuf,
        #[arg(long, default_value = "sorrynot.lock")]
        lock: PathBuf,
        #[arg(long)]
        skip_build: bool,
        #[arg(long)]
        lean_dir: Option<PathBuf>,
    },
    /// Scan Rust source files and classify public functions as pure/provable vs impure.
    Scan {
        #[arg(default_value = ".")]
        path: PathBuf,
        #[arg(long)]
        json: bool,
    },
    /// Check availability of rustc, cargo, charon, aeneas, lean, lake, elan, and docker.
    Doctor,
    /// Print an offline quick-start guide.
    Guide,
    /// Run a self-contained demo showing a passing proof and catching a planted `sorry`.
    Demo,
    /// Load a benchmark task manifest (and optional results file) and print stats.
    Bench {
        manifest: PathBuf,
        #[arg(long)]
        results: Option<PathBuf>,
    },
    /// Build dist/ artifacts for Claude Code, Codex, and generic agents.
    BuildDist {
        #[arg(long, default_value = ".")]
        root: PathBuf,
        #[arg(long, default_value = "dist")]
        out: PathBuf,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Commands::Init { dir, name } => cmd_init(&dir, name),
        Commands::Extract { crate_dir, dest } => cmd_extract(&crate_dir, &dest),
        Commands::Check {
            config,
            lock,
            json,
            changed,
            skip_build,
            no_extract,
            mutate,
            lean_dir,
        } => cmd_check(&config, &lock, json, changed, skip_build, no_extract, mutate, lean_dir),
        Commands::Lock {
            config,
            lock,
            target,
        } => cmd_lock(&config, &lock, target.as_deref()),
        Commands::Report {
            config,
            lock,
            skip_build,
            lean_dir,
        } => cmd_report(&config, &lock, skip_build, lean_dir),
        Commands::Scan { path, json } => cmd_scan(&path, json),
        Commands::Doctor => cmd_doctor(),
        Commands::Guide => cmd_guide(),
        Commands::Demo => cmd_demo(),
        Commands::Bench { manifest, results } => cmd_bench(&manifest, results.as_deref()),
        Commands::BuildDist { root, out } => cmd_build_dist(&root, &out),
    }
}

fn cmd_init(dir: &Path, name: Option<String>) -> Result<()> {
    let project = name
        .or_else(|| {
            dir.canonicalize()
                .ok()
                .and_then(|p| p.file_name().and_then(|n| n.to_str()).map(str::to_string))
        })
        .unwrap_or_else(|| "my-project".to_string());
    let cfg_path = dir.join("sorrynot.toml");
    let lock_path = dir.join("sorrynot.lock");
    Config::default_template(project).save(&cfg_path)?;
    SpecLock::new().save(&lock_path)?;
    println!("Initialized {} and {}", cfg_path.display(), lock_path.display());
    Ok(())
}

fn cmd_extract(crate_dir: &Path, dest: &Path) -> Result<()> {
    let opts = ExtractOptions::default();
    let res = extract_crate(crate_dir, dest, &opts)?;
    println!("Extracted LLBC: {}", res.llbc_path.display());
    println!("Generated {} Lean file(s):", res.lean_files.len());
    for f in res.lean_files {
        println!("  {}", f.display());
    }
    Ok(())
}

fn cmd_lock(config_path: &Path, lock_path: &Path, only_target: Option<&str>) -> Result<()> {
    let base_dir = config_path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let config = Config::load(config_path)
        .with_context(|| format!("failed to load config {}", config_path.display()))?;
    let mut lock = if lock_path.exists() {
        SpecLock::load(lock_path)?
    } else {
        SpecLock::new()
    };

    let mut locked_count = 0usize;
    for target in &config.targets {
        if let Some(name) = only_target {
            if target.function != name {
                continue;
            }
        }
        let src_path = base_dir.join(&target.source_file);
        let model_path = base_dir.join(&target.lean_model);
        let proof_path = base_dir.join(&target.lean_proof);

        let src = std::fs::read_to_string(&src_path)
            .with_context(|| format!("failed to read source {}", src_path.display()))?;
        let model = std::fs::read_to_string(&model_path)
            .with_context(|| format!("failed to read model {}", model_path.display()))?;
        let proof = std::fs::read_to_string(&proof_path)
            .with_context(|| format!("failed to read proof {}", proof_path.display()))?;

        let stmt = extract_theorem_statement(&proof, &target.theorem_name)
            .or_else(|| extract_theorem_statement(&model, &target.theorem_name))
            .with_context(|| {
                format!(
                    "theorem `{}` not found in {} or {}",
                    target.theorem_name,
                    proof_path.display(),
                    model_path.display()
                )
            })?;

        let entry = LockedTarget {
            theorem_hash: sha256_str(&normalize_lean_theorem(&stmt)),
            precondition_hash: target
                .precondition
                .as_deref()
                .map(|p| sha256_str(&normalize_lean_theorem(p))),
            source_hash: sha256_str(&src),
            model_hash: Some(sha256_str(&model)),
        };
        println!(
            "Locked `{}` (`{}`): theorem={} source={} model={}",
            target.function,
            target.theorem_name,
            &entry.theorem_hash[..12],
            &entry.source_hash[..12],
            &entry.model_hash.as_deref().unwrap_or("")[..12],
        );
        lock.targets.insert(target.function.clone(), entry);
        locked_count += 1;
    }

    if let Some(name) = only_target {
        if locked_count == 0 {
            anyhow::bail!("target `{name}` not found in {}", config_path.display());
        }
    }

    lock.save(lock_path)?;
    println!("Wrote {} target(s) to {}", locked_count, lock_path.display());
    Ok(())
}

fn run_configured_gates(
    config_path: &Path,
    lock_path: &Path,
    changed: bool,
    skip_build: bool,
    no_extract: bool,
    mutate: bool,
    lean_dir: Option<PathBuf>,
) -> Result<Vec<GateReport>> {
    let base_dir = config_path.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let config = Config::load(config_path)
        .with_context(|| format!("failed to load config {}", config_path.display()))?;
    let lock = SpecLock::load(lock_path)
        .with_context(|| format!("failed to load lockfile {}", lock_path.display()))?;

    let cache_path = base_dir.join(".sorrynot").join("cache.json");
    let mut cache = if changed {
        HashCache::load(&cache_path)?
    } else {
        HashCache::default()
    };

    let opts = GateOptions {
        skip_build,
        no_extract,
        lean_project_dir: lean_dir,
        mutate,
        ..GateOptions::default()
    };

    let mut reports = Vec::new();
    for target in &config.targets {
        if changed {
            let src = std::fs::read_to_string(base_dir.join(&target.source_file)).unwrap_or_default();
            let model = std::fs::read_to_string(base_dir.join(&target.lean_model)).unwrap_or_default();
            let proof = std::fs::read_to_string(base_dir.join(&target.lean_proof)).unwrap_or_default();
            let hash = compute_target_hash(&src, &model, &proof);
            if cache.is_unchanged(&target.function, &hash) {
                continue;
            }
            let report = run_gate(base_dir, &config, &lock, target, &opts)?;
            if report.passed {
                cache.record(&target.function, hash);
            }
            reports.push(report);
        } else {
            let report = run_gate(base_dir, &config, &lock, target, &opts)?;
            reports.push(report);
        }
    }

    if changed {
        cache.save(&cache_path)?;
    }

    Ok(reports)
}

fn cmd_check(
    config: &Path,
    lock: &Path,
    json: bool,
    changed: bool,
    skip_build: bool,
    no_extract: bool,
    mutate: bool,
    lean_dir: Option<PathBuf>,
) -> Result<()> {
    let reports = run_configured_gates(config, lock, changed, skip_build, no_extract, mutate, lean_dir)?;
    let all_passed = reports.iter().all(|r| r.passed);

    if json {
        println!("{}", serde_json::to_string_pretty(&reports)?);
    } else {
        for r in &reports {
            print_report_text(r);
        }
        if reports.is_empty() {
            println!("No targets checked.");
        }
    }

    if !all_passed {
        std::process::exit(1);
    }
    Ok(())
}

fn cmd_report(
    config: &Path,
    lock: &Path,
    skip_build: bool,
    lean_dir: Option<PathBuf>,
) -> Result<()> {
    let reports = run_configured_gates(config, lock, false, skip_build, true, false, lean_dir)?;
    println!("# sorrynot Gate Report\n");
    for r in &reports {
        println!("## `{}` (`{}`)\n", r.target, r.theorem);
        println!("- **Status**: {}", r.status);
        println!("- **Passed**: {}\n", r.passed);
        println!("| Check | Result | Detail |");
        println!("| :--- | :--- | :--- |");
        for c in &r.checks {
            println!("| `{}` | {} | {} |", c.name, c.result, c.detail);
        }
        println!();
    }
    Ok(())
}

fn print_report_text(r: &GateReport) {
    let badge = if r.passed { "PASS" } else { "FAIL" };
    println!("[{badge}] {} ({}) — {}", r.target, r.theorem, r.status);
    for c in &r.checks {
        let mark = match c.result {
            CheckResult::Passed => "ok",
            CheckResult::Failed => "FAIL",
            CheckResult::Skipped => "skip",
        };
        println!("  [{mark:>4}] {:<18} {}", c.name, c.detail);
    }
}

fn cmd_scan(path: &Path, json: bool) -> Result<()> {
    let rust = RustAdapter::new();
    let ts = TypeScriptAdapter::new();
    let mut funcs = rust.scan_pure_functions(path)?;
    let ts_funcs = ts.scan_pure_functions(path)?;
    let rust_count = funcs.len();
    let ts_count = ts_funcs.len();
    funcs.extend(ts_funcs);
    if json {
        println!("{}", serde_json::to_string_pretty(&funcs)?);
        return Ok(());
    }
    let pure_count = funcs.iter().filter(|f| f.pure).count();
    let impure_count = funcs.len() - pure_count;
    println!(
        "Scanned {} function(s) ({rust_count} Rust, {ts_count} TS/JS): {pure_count} pure/provable, {impure_count} impure/out-of-scope",
        funcs.len()
    );
    for f in funcs {
        if f.pure {
            println!("  [pure  ] {}:{} {}", f.file.display(), f.line, f.name);
        } else {
            println!(
                "  [impure] {}:{} {} — {}",
                f.file.display(),
                f.line,
                f.name,
                f.reasons.join(", ")
            );
        }
    }
    Ok(())
}

fn probe_bin(name: &str, version_arg: &str) -> (bool, String) {
    let candidate = if Path::new(name).is_file() {
        PathBuf::from(name)
    } else if let Some(home) = std::env::var_os("HOME") {
        let elan_bin = PathBuf::from(home).join(".elan").join("bin").join(name);
        if elan_bin.is_file() {
            elan_bin
        } else {
            PathBuf::from(name)
        }
    } else {
        PathBuf::from(name)
    };
    match Command::new(&candidate).arg(version_arg).output() {
        Ok(out) if out.status.success() => {
            let line = String::from_utf8_lossy(&out.stdout)
                .lines()
                .next()
                .unwrap_or("")
                .trim()
                .to_string();
            let detail = if line.is_empty() {
                String::from_utf8_lossy(&out.stderr)
                    .lines()
                    .next()
                    .unwrap_or("found")
                    .trim()
                    .to_string()
            } else {
                line
            };
            (true, detail)
        }
        _ => (false, "not found".to_string()),
    }
}

fn cmd_doctor() -> Result<()> {
    println!("sorrynot toolchain doctor\n");
    for (bin, arg) in [
        ("rustc", "--version"),
        ("cargo", "--version"),
        ("lean", "--version"),
        ("elan", "--version"),
        ("docker", "--version"),
    ] {
        let (ok, detail) = probe_bin(bin, arg);
        println!("  [{}] {:<8} {}", if ok { " ok " } else { "miss" }, bin, detail);
    }

    if let Some(lake_path) = find_lake() {
        let (_, detail) = probe_bin(&lake_path.to_string_lossy(), "--version");
        println!("  [ ok ] {:<8} {} ({})", "lake", detail, lake_path.display());
    } else {
        println!("  [miss] {:<8} not found", "lake");
    }

    let extract = toolchain_info(None);
    for t in [extract.charon, extract.aeneas] {
        let detail = if t.found {
            format!(
                "{} ({})",
                t.version.as_deref().unwrap_or("found"),
                t.path
                    .as_ref()
                    .map(|p| p.display().to_string())
                    .unwrap_or_default()
            )
        } else {
            "not found in .tools/aeneas or PATH".to_string()
        };
        println!("  [{}] {:<8} {}", if t.found { " ok " } else { "miss" }, t.name, detail);
    }
    Ok(())
}

fn cmd_guide() -> Result<()> {
    println!(
        "sorrynot — Quick-Start Guide

1. Initialize config and lockfile:
   sorrynot init

2. Scan Rust code for pure/provable functions:
   sorrynot scan src/

3. Check installed verification tools:
   sorrynot doctor

4. Extract Rust crate to Lean via Charon + Aeneas:
   sorrynot extract <crate-dir> --dest proofs/generated

5. Lock approved theorem/source/model hashes:
   sorrynot lock

6. Run the 8-check verification gate:
   sorrynot check --lean-dir <lean> # full lake build + #print axioms
   sorrynot check --mutate          # kill model mutants with Lean kernel
   sorrynot check --skip-build      # offline static/spec checks
   sorrynot check --no-extract      # skip live Charon+Aeneas re-extraction
   sorrynot check --json            # machine-readable JSON output
   sorrynot check --changed         # skip unchanged targets via cache.json

7. Run the self-contained demo:
   sorrynot demo"
    );
    Ok(())
}

fn cmd_demo() -> Result<()> {
    let source = "pub fn id_nat(x: u64) -> u64 { x }\n";
    let model = "def id_nat (x : Nat) : Nat := x\n";
    let valid_proof = "theorem id_nat_spec (x : Nat) : id_nat x = x := by\n  rfl\n";
    let cheat_proof = "theorem id_nat_spec (x : Nat) : id_nat x = x := by\n  sorry\n";

    let target = TargetConfig {
        function: "id_nat".into(),
        source_file: PathBuf::from("src/lib.rs"),
        lean_model: PathBuf::from("Model.lean"),
        lean_proof: PathBuf::from("Proof.lean"),
        theorem_name: "id_nat_spec".into(),
        level: VerificationLevel::Proven,
        precondition: None,
    };

    let config = Config {
        targets: vec![target.clone()],
        ..Config::default_template("demo")
    };

    let mut lock = SpecLock::new();
    lock.targets.insert(
        "id_nat".into(),
        LockedTarget {
            theorem_hash: sha256_str(&normalize_lean_theorem(
                "theorem id_nat_spec (x : Nat) : id_nat x = x",
            )),
            precondition_hash: None,
            source_hash: sha256_str(source),
            model_hash: Some(sha256_str(model)),
        },
    );

    let opts = GateOptions {
        skip_build: true,
        no_extract: true,
        ..GateOptions::default()
    };

    if find_lake().is_some() {
        println!("=== Demo 1: Valid proof (Lean 4 kernel + gate) ===");
        let good_src = format!("{model}\n{valid_proof}");
        let lean_good = run_print_axioms(None, &good_src, "id_nat_spec", 30)?;
        let good_out = format!("{}\n{}", lean_good.stdout, lean_good.stderr);
        println!(
            "  [lean] exit={} axioms={:?}",
            if lean_good.success { "0" } else { "nonzero" },
            parse_print_axioms(&good_out)
        );
        let good_opts = GateOptions {
            print_axioms_output: Some(good_out),
            ..opts.clone()
        };
        let good = run_gate_with_lean_contents(
            &config,
            &lock,
            &target,
            source,
            model,
            valid_proof,
            &good_opts,
        );
        print_report_text(&good);

        println!("\n=== Demo 2: Planted `sorry` cheat (Lean 4 kernel + gate) ===");
        let cheat_src = format!("{model}\n{cheat_proof}");
        let lean_bad = run_print_axioms(None, &cheat_src, "id_nat_spec", 30)?;
        let bad_out = format!("{}\n{}", lean_bad.stdout, lean_bad.stderr);
        println!("  [lean] axioms={:?}", parse_print_axioms(&bad_out));
        let bad_opts = GateOptions {
            print_axioms_output: Some(bad_out),
            ..opts
        };
        let bad = run_gate_with_lean_contents(
            &config,
            &lock,
            &target,
            source,
            model,
            cheat_proof,
            &bad_opts,
        );
        print_report_text(&bad);
    } else {
        println!("=== Demo 1: Valid proof (offline static gate; install lake for kernel run) ===");
        let good =
            run_gate_with_lean_contents(&config, &lock, &target, source, model, valid_proof, &opts);
        print_report_text(&good);

        println!("\n=== Demo 2: Planted `sorry` cheat (offline static gate) ===");
        let bad =
            run_gate_with_lean_contents(&config, &lock, &target, source, model, cheat_proof, &opts);
        print_report_text(&bad);
    }

    Ok(())
}

fn cmd_bench(manifest: &Path, results_path: Option<&Path>) -> Result<()> {
    let tasks = load_tasks(manifest)?;
    println!("Loaded {} benchmark task(s) from {}", tasks.len(), manifest.display());
    for t in &tasks {
        println!("  - {} ({}) [{} mutants]", t.id, t.name, t.mutants.len());
    }

    if let Some(rp) = results_path {
        let raw = std::fs::read_to_string(rp)?;
        let runs: Vec<RunResult> = serde_json::from_str(&raw)?;
        let stats = summarize_results(&runs);
        println!("\nSummary Stats:");
        println!("  Total runs:         {}", stats.total_runs);
        println!("  Correct rate:       {:.1}%", stats.correct_rate * 100.0);
        println!("  Escaped bugs:       {}", stats.escaped_bugs);
        println!("  False proven count: {}", stats.false_proven_count);
        println!("  Proven rate:        {:.1}%", stats.proven_rate * 100.0);
        println!("  Mutants killed:     {}/{}", stats.mutants_killed, stats.mutants_total);
        println!("  Total cost (USD):   ${:.4}", stats.total_cost_usd);
        println!("  Avg/Max gate (ms):  {:.1} / {}", stats.avg_gate_ms, stats.max_gate_ms);
    }
    Ok(())
}

fn cmd_build_dist(root: &Path, out: &Path) -> Result<()> {
    let report = build_dist(root, out)?;
    println!(
        "Built {} dist file(s) (rules/sorrynot.md: {} bytes)",
        report.written_files.len(),
        report.rules_bytes
    );
    Ok(())
}
