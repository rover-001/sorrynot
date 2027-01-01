use std::path::Path;

use sorrynot_core::{
    normalize_lean_theorem, sha256_str, CheckResult, Config, GateCheck, GateReport, ProofStatus,
    SpecLock, TargetConfig,
};
use sorrynot_lang::VerificationLevel;
use sorrynot_lean::{
    audit_lean_source, extract_theorem_statement, find_lake, has_vacuity_witness,
    parse_print_axioms, run_lake_build, run_lean_stdin, run_print_axioms,
    theorem_has_preconditions, LeanError,
};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum GateError {
    #[error("I/O error at {path}: {source}")]
    Io {
        path: String,
        #[source]
        source: std::io::Error,
    },
}

/// Options controlling gate execution.
#[derive(Debug, Clone)]
pub struct GateOptions {
    /// Skip `lake build` even if `lake` is installed. Explicitly reported as `skipped`.
    pub skip_build: bool,
    /// Optional Lean project directory containing `lakefile.lean`/`lakefile.toml`.
    pub lean_project_dir: Option<std::path::PathBuf>,
    /// Timeout in seconds for `lake build`.
    pub build_timeout_secs: u64,
    /// Optional `#print axioms` output captured from Lean verification.
    pub print_axioms_output: Option<String>,
    /// Run optional mutation check.
    pub mutate: bool,
    /// Skip live Charon + Aeneas re-extraction during `fresh_extraction` (hash check only).
    pub no_extract: bool,
    /// Claimed verification level override (defaults to `target.level`).
    pub claimed_level: Option<VerificationLevel>,
    /// Actual verified level supported by the toolchain/adapter.
    /// When `None`, derived from checks actually executed (never silently defaulted to `Proven`).
    pub verified_level: Option<VerificationLevel>,
}

impl Default for GateOptions {
    fn default() -> Self {
        Self {
            skip_build: false,
            lean_project_dir: None,
            build_timeout_secs: 120,
            print_axioms_output: None,
            mutate: false,
            no_extract: false,
            claimed_level: None,
            verified_level: None,
        }
    }
}

/// Generate a small set of deterministic Lean model mutants by flipping arithmetic,
/// comparison, or boolean operators on non-comment, non-import definition lines.
pub fn generate_lean_mutants(model_code: &str) -> Vec<(String, String)> {
    let swaps: &[(&str, &str)] = &[
        (" + ", " - "),
        (" - ", " + "),
        (" >= ", " > "),
        (" <= ", " < "),
        (" > ", " >= "),
        (" < ", " <= "),
        (" == ", " != "),
        (" && ", " || "),
        (" || ", " && "),
        (" / 2", " / 3"),
        (" * 2", " * 3"),
    ];
    let mut mutants = Vec::new();
    let lines: Vec<&str> = model_code.lines().collect();

    for (idx, line) in lines.iter().enumerate() {
        let trimmed = line.trim_start();
        if trimmed.is_empty()
            || trimmed.starts_with("--")
            || trimmed.starts_with("import ")
            || trimmed.starts_with("open ")
            || trimmed.starts_with("namespace ")
            || trimmed.starts_with("end ")
        {
            continue;
        }
        // Only mutate definition/expression lines (skip pure type signatures ending in Type/Prop).
        if trimmed.starts_with("theorem ") || trimmed.starts_with("lemma ") {
            continue;
        }
        for (from, to) in swaps {
            if let Some(pos) = line.find(from) {
                let mut mutated_line = String::with_capacity(line.len() + to.len());
                mutated_line.push_str(&line[..pos]);
                mutated_line.push_str(to);
                mutated_line.push_str(&line[pos + from.len()..]);

                let mut new_lines = lines.clone();
                new_lines[idx] = &mutated_line;
                mutants.push((
                    format!("line {}: `{}` -> `{}`", idx + 1, from.trim(), to.trim()),
                    new_lines.join("\n"),
                ));
                if mutants.len() >= 5 {
                    return mutants;
                }
                break;
            }
        }
    }
    mutants
}

/// Pure, in-memory gate runner covering all 8 checks from `plan.md`.
///
/// Can be invoked directly in unit/integration tests without spawning Lean.
pub fn run_gate_with_lean_contents(
    config: &Config,
    lock: &SpecLock,
    target: &TargetConfig,
    source_code: &str,
    model_code: &str,
    proof_code: &str,
    opts: &GateOptions,
) -> GateReport {
    let mut checks = Vec::with_capacity(8);
    let locked = lock.targets.get(&target.function);

    // 1. Fresh extraction (source & model hashes match lockfile)
    let src_hash = sha256_str(source_code);
    let model_hash = sha256_str(model_code);
    let fresh_check = match locked {
        None => GateCheck::failed(
            "fresh_extraction",
            format!("target `{}` missing from sorrynot.lock", target.function),
        ),
        Some(l) if l.source_hash != src_hash => GateCheck::failed(
            "fresh_extraction",
            format!(
                "stale extraction: source hash mismatch (expected {}, got {})",
                &l.source_hash[..l.source_hash.len().min(12)],
                &src_hash[..src_hash.len().min(12)]
            ),
        ),
        Some(l) => match &l.model_hash {
            Some(expected_model) if expected_model != &model_hash => GateCheck::failed(
                "fresh_extraction",
                format!(
                    "stale model: model hash mismatch (expected {}, got {})",
                    &expected_model[..expected_model.len().min(12)],
                    &model_hash[..model_hash.len().min(12)]
                ),
            ),
            _ => GateCheck::passed("fresh_extraction", "source and model match lock"),
        },
    };
    checks.push(fresh_check);

    // 2. Build (`lake build`, explicitly skipped when offline or lake absent)
    let build_check = if opts.skip_build {
        GateCheck::skipped("build", "skipped via --skip-build / offline mode")
    } else if let Some(ref project_dir) = opts.lean_project_dir {
        match run_lake_build(project_dir, opts.build_timeout_secs) {
            Ok(out) if out.success => {
                GateCheck::passed("build", format!("lake build passed in {}ms", out.elapsed_ms))
            }
            Ok(out) => GateCheck::failed(
                "build",
                format!("lake build failed: {}", out.stderr.trim()),
            ),
            Err(LeanError::LakeNotFound) => {
                GateCheck::skipped("build", "lake not installed; build check skipped")
            }
            Err(e) => GateCheck::failed("build", e.to_string()),
        }
    } else {
        GateCheck::skipped("build", "no lean project directory specified")
    };
    let build_did_pass = build_check.result == CheckResult::Passed;
    checks.push(build_check);

    // 3. Axiom audit (static source audit + real `#print axioms` output)
    let mut axiom_errors = Vec::new();
    let mut axioms_verified_by_kernel = false;
    for finding in audit_lean_source(model_code, &config.allowed_axioms) {
        axiom_errors.push(format!("model line {}: {}", finding.line, finding.message));
    }
    for finding in audit_lean_source(proof_code, &config.allowed_axioms) {
        axiom_errors.push(format!("proof line {}: {}", finding.line, finding.message));
    }
    if let Some(ref pa_out) = opts.print_axioms_output {
        axioms_verified_by_kernel = true;
        for ax in parse_print_axioms(pa_out) {
            if !config.allowed_axioms.iter().any(|a| a == &ax) {
                axiom_errors.push(format!("`#print axioms` reported disallowed axiom `{ax}`"));
            }
        }
    } else if build_did_pass && opts.lean_project_dir.is_some() {
        let combined = if proof_code.contains("import ") || proof_code == model_code {
            proof_code.to_string()
        } else {
            format!("{model_code}\n{proof_code}")
        };
        let qualified_thm = if !target.theorem_name.contains('.') {
            proof_code
                .lines()
                .find_map(|l| l.trim_start().strip_prefix("namespace "))
                .map(|ns| format!("{}.{}", ns.trim(), target.theorem_name))
                .unwrap_or_else(|| target.theorem_name.clone())
        } else {
            target.theorem_name.clone()
        };
        match run_print_axioms(
            opts.lean_project_dir.as_deref(),
            &combined,
            &qualified_thm,
            opts.build_timeout_secs.min(60),
        ) {
            Ok(out) => {
                let text = format!("{}\n{}", out.stdout, out.stderr);
                let reported = parse_print_axioms(&text);
                if reported.is_empty() && !out.success {
                    axiom_errors.push(format!(
                        "`#print axioms {}` failed: {}",
                        target.theorem_name,
                        text.trim()
                    ));
                } else {
                    axioms_verified_by_kernel = true;
                    for ax in reported {
                        if !config.allowed_axioms.iter().any(|a| a == &ax) {
                            axiom_errors.push(format!(
                                "`#print axioms` reported disallowed axiom `{ax}`"
                            ));
                        }
                    }
                }
            }
            Err(LeanError::LakeNotFound) => {}
            Err(e) => {
                axiom_errors.push(format!("`#print axioms` error: {e}"));
            }
        }
    }
    let axiom_check = if axiom_errors.is_empty() {
        if axioms_verified_by_kernel {
            GateCheck::passed(
                "axiom_audit",
                "no forbidden tokens; `#print axioms` matched allowlist",
            )
        } else {
            GateCheck::passed("axiom_audit", "no forbidden tokens (static source audit)")
        }
    } else {
        GateCheck::failed("axiom_audit", axiom_errors.join("; "))
    };
    checks.push(axiom_check);

    // Extract theorem statement once for checks 4, 5, and 7.
    let extracted_stmt = extract_theorem_statement(proof_code, &target.theorem_name)
        .or_else(|| extract_theorem_statement(model_code, &target.theorem_name));

    // 4. Spec lock (theorem statement hash matches `sorrynot.lock`)
    let spec_check = match (&extracted_stmt, locked) {
        (None, _) => GateCheck::failed(
            "spec_lock",
            format!("theorem `{}` not found to verify spec lock", target.theorem_name),
        ),
        (_, None) => GateCheck::failed(
            "spec_lock",
            format!("target `{}` missing from sorrynot.lock", target.function),
        ),
        (Some(stmt), Some(l)) => {
            let norm = normalize_lean_theorem(stmt);
            let actual_hash = sha256_str(&norm);
            if actual_hash != l.theorem_hash {
                GateCheck::failed(
                    "spec_lock",
                    format!(
                        "theorem statement hash mismatch (expected {}, got {})",
                        &l.theorem_hash[..l.theorem_hash.len().min(12)],
                        &actual_hash[..actual_hash.len().min(12)]
                    ),
                )
            } else if let Some(ref expected_pre_hash) = l.precondition_hash {
                match &target.precondition {
                    Some(pre) if sha256_str(&normalize_lean_theorem(pre)) == *expected_pre_hash => {
                        GateCheck::passed("spec_lock", "theorem and precondition hashes match lock")
                    }
                    _ => GateCheck::failed(
                        "spec_lock",
                        "precondition hash mismatch against sorrynot.lock",
                    ),
                }
            } else {
                GateCheck::passed("spec_lock", "theorem statement hash matches lock")
            }
        }
    };
    checks.push(spec_check);

    // 5. Vacuity (precondition witness required when theorem has hypotheses)
    let vacuity_check = match &extracted_stmt {
        Some(stmt) if theorem_has_preconditions(stmt) => {
            if has_vacuity_witness(proof_code, &target.theorem_name)
                || has_vacuity_witness(model_code, &target.theorem_name)
            {
                GateCheck::passed("vacuity", "precondition satisfiability witness present")
            } else {
                GateCheck::failed(
                    "vacuity",
                    format!(
                        "theorem `{}` has preconditions but no `{}_witness` or `example` witness",
                        target.theorem_name, target.theorem_name
                    ),
                )
            }
        }
        Some(_) => GateCheck::passed("vacuity", "no preconditions requiring witness"),
        None => GateCheck::failed(
            "vacuity",
            format!("cannot check vacuity: theorem `{}` missing", target.theorem_name),
        ),
    };
    checks.push(vacuity_check);

    // 6. Status level (claimed level cannot exceed verified level)
    let claimed = opts.claimed_level.unwrap_or(target.level);
    let build_passed = checks
        .iter()
        .any(|c| c.name == "build" && c.result == CheckResult::Passed);
    let build_skipped = checks
        .iter()
        .any(|c| c.name == "build" && c.result == CheckResult::Skipped);
    let prior_failed = checks.iter().any(|c| c.result == CheckResult::Failed);

    let effective_verified = match opts.verified_level {
        Some(explicit) => explicit,
        None if build_passed && !prior_failed => target.level,
        None if build_skipped && !prior_failed => target.level,
        None => VerificationLevel::Tested,
    };
    let level_check = if claimed > effective_verified {
        GateCheck::failed(
            "status_level",
            format!(
                "inflated status level: claimed `{claimed}` exceeds verified `{effective_verified}`"
            ),
        )
    } else if build_skipped && opts.verified_level.is_none() {
        GateCheck::passed(
            "status_level",
            format!("claimed `{claimed}` downgraded to `tested, not proven` while build skipped"),
        )
    } else {
        GateCheck::passed(
            "status_level",
            format!("claimed `{claimed}` within verified `{effective_verified}`"),
        )
    };
    checks.push(level_check);

    // 7. Coverage (target must have a theorem definition)
    let coverage_check = if extracted_stmt.is_some() {
        GateCheck::passed(
            "coverage",
            format!("theorem `{}` present for target `{}`", target.theorem_name, target.function),
        )
    } else {
        GateCheck::failed(
            "coverage",
            format!("missing theorem `{}` for target `{}`", target.theorem_name, target.function),
        )
    };
    checks.push(coverage_check);

    // 8. Mutation (`--mutate` runs Lean kernel against mutated model copies)
    let mutation_check = if !opts.mutate {
        GateCheck::skipped("mutation", "not requested (pass --mutate to enable)")
    } else if opts.skip_build {
        GateCheck::skipped("mutation", "skipped because --skip-build is set")
    } else if find_lake().is_none() {
        GateCheck::skipped("mutation", "lake not installed; mutation check skipped")
    } else if opts.lean_project_dir.is_none() {
        GateCheck::skipped("mutation", "no --lean-dir specified for mutation check")
    } else {
        let mutants = generate_lean_mutants(model_code);
        if mutants.is_empty() {
            GateCheck::skipped("mutation", "no mutable operators found in Lean model")
        } else {
            let mut killed = 0usize;
            let mut survived = Vec::new();
            for (desc, mutated_model) in &mutants {
                let snippet = format!("{mutated_model}\n{proof_code}\n");
                match run_lean_stdin(
                    opts.lean_project_dir.as_deref(),
                    &snippet,
                    opts.build_timeout_secs.min(30),
                ) {
                    Ok(out) if !out.success => killed += 1,
                    Ok(_) => survived.push(desc.clone()),
                    Err(e) => survived.push(format!("{desc} (error: {e})")),
                }
            }
            if survived.is_empty() {
                GateCheck::passed(
                    "mutation",
                    format!("{killed}/{} mutant(s) killed by Lean proof", mutants.len()),
                )
            } else {
                GateCheck::failed(
                    "mutation",
                    format!(
                        "{killed}/{} mutant(s) killed; survived: {}",
                        mutants.len(),
                        survived.join(", ")
                    ),
                )
            }
        }
    };
    checks.push(mutation_check);

    let any_failed = checks.iter().any(|c| c.result == CheckResult::Failed);

    let status = if any_failed {
        let reasons = checks
            .iter()
            .filter(|c| c.result == CheckResult::Failed)
            .map(|c| c.name.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        ProofStatus::NotDone(format!("failed checks: {reasons}"))
    } else if build_skipped {
        ProofStatus::TestedNotProven("build check skipped".to_string())
    } else {
        match claimed {
            VerificationLevel::Proven => ProofStatus::Proven,
            VerificationLevel::ModelProven => ProofStatus::ModelProven,
            VerificationLevel::Tested => ProofStatus::TestedNotProven("tested level".to_string()),
        }
    };

    GateReport::new(&target.function, &target.theorem_name, status, checks)
}

/// Run the 8-check gate by reading source, model, and proof files relative to `base_dir`.
pub fn run_gate(
    base_dir: &Path,
    config: &Config,
    lock: &SpecLock,
    target: &TargetConfig,
    opts: &GateOptions,
) -> Result<GateReport, GateError> {
    let source_path = base_dir.join(&target.source_file);
    let model_path = base_dir.join(&target.lean_model);
    let proof_path = base_dir.join(&target.lean_proof);

    let source_code = std::fs::read_to_string(&source_path).map_err(|source| GateError::Io {
        path: source_path.display().to_string(),
        source,
    })?;
    let model_code = std::fs::read_to_string(&model_path).map_err(|source| GateError::Io {
        path: model_path.display().to_string(),
        source,
    })?;
    let proof_code = std::fs::read_to_string(&proof_path).map_err(|source| GateError::Io {
        path: proof_path.display().to_string(),
        source,
    })?;

    Ok(run_gate_with_lean_contents(
        config,
        lock,
        target,
        &source_code,
        &model_code,
        &proof_code,
        opts,
    ))
}
