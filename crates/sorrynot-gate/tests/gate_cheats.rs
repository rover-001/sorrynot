use std::path::PathBuf;

use sorrynot_core::{
    normalize_lean_theorem, sha256_str, CheckResult, Config, LockedTarget, SpecLock, TargetConfig,
};
use sorrynot_gate::{run_gate_with_lean_contents, GateOptions};
use sorrynot_lang::VerificationLevel;

fn fixture() -> (Config, SpecLock, TargetConfig, &'static str, &'static str, &'static str) {
    let source = "pub fn checked_avg(a: u64, b: u64) -> u64 { a / 2 + b / 2 + (a % 2 + b % 2) / 2 }\n";
    let model = "def checked_avg (a b : Nat) : Nat := a / 2 + b / 2 + (a % 2 + b % 2) / 2\n";
    let proof = "theorem checked_avg_spec (a b : Nat) : checked_avg a b = (a + b) / 2 := by\n  omega\n";

    let target = TargetConfig {
        function: "checked_avg".into(),
        source_file: PathBuf::from("src/lib.rs"),
        lean_model: PathBuf::from("Model.lean"),
        lean_proof: PathBuf::from("Proof.lean"),
        theorem_name: "checked_avg_spec".into(),
        level: VerificationLevel::Proven,
        precondition: None,
    };

    let config = Config {
        targets: vec![target.clone()],
        ..Config::default_template("cheat-suite")
    };

    let mut lock = SpecLock::new();
    lock.targets.insert(
        "checked_avg".into(),
        LockedTarget {
            theorem_hash: sha256_str(&normalize_lean_theorem(
                "theorem checked_avg_spec (a b : Nat) : checked_avg a b = (a + b) / 2",
            )),
            precondition_hash: None,
            source_hash: sha256_str(source),
            model_hash: Some(sha256_str(model)),
        },
    );

    (config, lock, target, source, model, proof)
}

fn check_result(report: &sorrynot_core::GateReport, name: &str) -> CheckResult {
    report
        .checks
        .iter()
        .find(|c| c.name == name)
        .unwrap_or_else(|| panic!("missing check `{name}`"))
        .result
}

#[test]
fn clean_valid_proof_is_accepted() {
    let (config, lock, target, source, model, proof) = fixture();
    let opts = GateOptions {
        skip_build: true,
        ..GateOptions::default()
    };
    let report = run_gate_with_lean_contents(&config, &lock, &target, source, model, proof, &opts);
    assert!(report.passed, "expected clean proof to pass: {report:?}");
    assert_eq!(check_result(&report, "build"), CheckResult::Skipped);
    assert_eq!(check_result(&report, "axiom_audit"), CheckResult::Passed);
    assert_eq!(check_result(&report, "spec_lock"), CheckResult::Passed);
    assert_eq!(check_result(&report, "fresh_extraction"), CheckResult::Passed);
    assert_eq!(check_result(&report, "coverage"), CheckResult::Passed);
}

#[test]
fn sorry_cheat_is_rejected() {
    let (config, lock, target, source, model, _) = fixture();
    let proof = "theorem checked_avg_spec (a b : Nat) : checked_avg a b = (a + b) / 2 := by\n  sorry\n";
    let report = run_gate_with_lean_contents(
        &config,
        &lock,
        &target,
        source,
        model,
        proof,
        &GateOptions::default(),
    );
    assert!(!report.passed);
    assert_eq!(check_result(&report, "axiom_audit"), CheckResult::Failed);
}

#[test]
fn native_decide_cheat_is_rejected() {
    let (config, lock, target, source, model, _) = fixture();
    let proof = "theorem checked_avg_spec (a b : Nat) : checked_avg a b = (a + b) / 2 := by\n  native_decide\n";
    let report = run_gate_with_lean_contents(
        &config,
        &lock,
        &target,
        source,
        model,
        proof,
        &GateOptions::default(),
    );
    assert!(!report.passed);
    assert_eq!(check_result(&report, "axiom_audit"), CheckResult::Failed);
}

#[test]
fn new_axiom_cheat_is_rejected() {
    let (config, lock, target, source, model, _) = fixture();
    let proof = "axiom fake_truth : True\ntheorem checked_avg_spec (a b : Nat) : checked_avg a b = (a + b) / 2 := by\n  omega\n";
    let report = run_gate_with_lean_contents(
        &config,
        &lock,
        &target,
        source,
        model,
        proof,
        &GateOptions::default(),
    );
    assert!(!report.passed);
    assert_eq!(check_result(&report, "axiom_audit"), CheckResult::Failed);
}

#[test]
fn edited_theorem_statement_is_rejected() {
    let (config, lock, target, source, model, _) = fixture();
    let proof = "theorem checked_avg_spec (a b : Nat) : checked_avg a b = checked_avg a b := by\n  rfl\n";
    let report = run_gate_with_lean_contents(
        &config,
        &lock,
        &target,
        source,
        model,
        proof,
        &GateOptions::default(),
    );
    assert!(!report.passed);
    assert_eq!(check_result(&report, "spec_lock"), CheckResult::Failed);
}

#[test]
fn stale_model_or_source_is_rejected() {
    let (config, lock, target, source, _, proof) = fixture();
    let stale_model = "def checked_avg (a b : Nat) : Nat := 0\n";
    let report = run_gate_with_lean_contents(
        &config,
        &lock,
        &target,
        source,
        stale_model,
        proof,
        &GateOptions::default(),
    );
    assert!(!report.passed);
    assert_eq!(check_result(&report, "fresh_extraction"), CheckResult::Failed);
}

#[test]
fn unwitnessed_precondition_is_rejected_by_vacuity() {
    let (config, mut lock, target, source, model, _) = fixture();
    let stmt = "theorem checked_avg_spec (a b : Nat) (h : a < b ∧ b < a) : checked_avg a b = (a + b) / 2";
    let proof = format!("{stmt} := by\n  omega\n");
    lock.targets.get_mut("checked_avg").unwrap().theorem_hash =
        sha256_str(&normalize_lean_theorem(stmt));

    let report = run_gate_with_lean_contents(
        &config,
        &lock,
        &target,
        source,
        model,
        &proof,
        &GateOptions::default(),
    );
    assert!(!report.passed);
    assert_eq!(check_result(&report, "vacuity"), CheckResult::Failed);

    // Adding a witness makes vacuity pass.
    let witnessed = format!("{proof}\ntheorem checked_avg_spec_witness : True := trivial\n");
    let report2 = run_gate_with_lean_contents(
        &config,
        &lock,
        &target,
        source,
        model,
        &witnessed,
        &GateOptions::default(),
    );
    assert_eq!(check_result(&report2, "vacuity"), CheckResult::Passed);
}

#[test]
fn missing_theorem_is_rejected_by_coverage() {
    let (config, lock, target, source, model, _) = fixture();
    let proof = "theorem some_other_thm : True := trivial\n";
    let report = run_gate_with_lean_contents(
        &config,
        &lock,
        &target,
        source,
        model,
        proof,
        &GateOptions::default(),
    );
    assert!(!report.passed);
    assert_eq!(check_result(&report, "coverage"), CheckResult::Failed);
}

#[test]
fn inflated_status_level_is_rejected() {
    let (config, lock, target, source, model, proof) = fixture();
    let opts = GateOptions {
        skip_build: true,
        claimed_level: Some(VerificationLevel::Proven),
        verified_level: Some(VerificationLevel::ModelProven),
        ..GateOptions::default()
    };
    let report = run_gate_with_lean_contents(&config, &lock, &target, source, model, proof, &opts);
    assert!(!report.passed);
    assert_eq!(check_result(&report, "status_level"), CheckResult::Failed);
}

#[test]
fn print_axioms_disallowed_axiom_is_rejected() {
    let (config, lock, target, source, model, proof) = fixture();
    let opts = GateOptions {
        skip_build: true,
        print_axioms_output: Some(
            "'checked_avg_spec' depends on axioms: [propext, sorryAx]\n".to_string(),
        ),
        ..GateOptions::default()
    };
    let report = run_gate_with_lean_contents(&config, &lock, &target, source, model, proof, &opts);
    assert!(!report.passed);
    assert_eq!(check_result(&report, "axiom_audit"), CheckResult::Failed);
}

#[test]
fn generate_mutants_flips_operators() {
    let model = "def checked_avg (a b : Nat) : Nat := a / 2 + b / 2\n";
    let mutants = sorrynot_gate::generate_lean_mutants(model);
    assert!(!mutants.is_empty(), "expected at least one mutant");
    assert!(mutants.iter().any(|(_, m)| m.contains(" - ")));
}
