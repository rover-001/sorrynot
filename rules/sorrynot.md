# sorrynot rules

`sorrynot` proves that existing code satisfies a written spec. It cannot prove the spec is what the user wanted.

Pipeline: `Rust -> Charon -> Aeneas -> Lean 4 model -> theorems -> Lean kernel`.

Trusted, not proven: rustc's MIR, Charon, Aeneas and its std models, the Lean kernel, and the user's spec.

## Rules

1. **Spec first.** Write the spec in plain words and as a Lean theorem (stating termination and panic-freedom explicitly). Get user approval before proving.
2. **Pure core.** Keep logic to prove in a pure core module; keep I/O and async outside it.
3. **Property-test first.** Run property tests before proving to catch bugs cheaply.
4. **Never edit generated Lean.** Extract from Rust, then prove in separate theorem files.
5. **No cheats.** No `sorry`, no new `axiom`, no `native_decide`.
6. **Lock the spec.** Never weaken an approved theorem or add a precondition without asking.
7. **Diagnose stuck proofs.** Decide whether it is a **code bug**, **spec bug**, or **tool limit**, and say which.
8. **Report exact status.** End with exactly one of:
   - `proven`
   - `model-proven`
   - `tested, not proven: <why>`
   - `bug found: <input>`
   - `not done: <why>`

## Verification levels

- `proven`: Rust (supported Aeneas subset). Lean theorem checked about a model extracted from the real code.
- `model-proven`: Other languages (TypeScript, Python, Go). Lean theorem about a hand-written model plus differential tests against real code.
- `tested`: Anything else. Property tests only.

## Gate

Run `sorrynot check --json` before reporting `proven`. Never write or edit `sorrynot.lock`. CI reruns the gate from a clean checkout, and that result is the one that counts.
