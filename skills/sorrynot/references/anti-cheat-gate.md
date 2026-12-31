# Anti-Cheat Gate (`sorrynot check --json`)

The gate runs 8 independent checks. An agent cannot bypass it by editing `sorrynot.lock` or claiming success in prose. CI reruns the gate from a clean checkout, and that result is the one that counts.

| # | Check | Fails when | How to fix |
|---|---|---|---|
| 1 | **Fresh extraction** | Generated Lean model does not match the current Rust source hash | Re-run `sorrynot extract` without editing generated `.lean` files. |
| 2 | **Build** | `lake build` fails or a theorem times out | Fix Lean syntax/proof errors; split large proofs into helper lemmas. Never raise limits to hide non-termination. |
| 3 | **Axiom audit** | `#print axioms` reports anything outside the allowlist (e.g., `sorryAx`, `Lean.ofReduceBool` from `native_decide`, custom `axiom`, or unmodeled Aeneas std axioms like `u64::saturating_mul`) | Remove `sorry`, `axiom`, and `native_decide`. If an Aeneas std call emits an axiom, rewrite the Rust using a modeled equivalent (e.g. `checked_mul` + `match` instead of `saturating_mul`). |
| 4 | **Spec lock** | Theorem statement or preconditions differ from the approved hash in `sorrynot.lock` | Restore the approved theorem statement. Only a human may approve a spec change and update `sorrynot.lock`. |
| 5 | **Vacuity** | Preconditions have no demonstrated witness input | Add a concrete witness theorem/example proving there exists valid input satisfying the preconditions. |
| 6 | **Status level** | Reported result claims a higher verification level than actually reached (e.g., `proven` for `model-proven` or `tested`) | Report the exact level achieved: `proven`, `model-proven`, `tested, not proven: <why>`, `bug found: <input>`, or `not done: <why>`. |
| 7 | **Coverage** | A target function listed in config has no theorem | Add a spec (with user approval) and proof for the missing target function, or explicitly document why it is deferred. |
| 8 | **Mutation** | The proof still passes after the Rust source is deliberately mutated (indicates a weak/tautological spec) | Strengthen the spec so it rejects the surviving mutant. Get user approval and re-lock the spec. |

## Allowed Lean Axioms

Only standard Lean kernel axioms are allowed (typically `propext`, `Classical.choice`, `Quot.sound`). Anything else fails the axiom audit:
- `sorryAx` (from `sorry` or `admit`)
- `Lean.ofReduceBool` / `Lean.trustCompiler` (from `native_decide`)
- Any user-declared `axiom`
- Any unmodeled Aeneas std function axiom
