---
name: sorrynot
description: Prove properties about existing Rust code with Aeneas and Lean 4, backed by the sorrynot anti-cheat gate. Use when asked to formally verify, prove, check, or audit a function with Lean 4 / sorrynot.
---

# sorrynot Workflow

Prove that existing code satisfies a user-approved specification, verified by the Lean 4 kernel and gated by `sorrynot check --json`.

Follow [`rules/sorrynot.md`](../../rules/sorrynot.md) as the single source of truth.

## Pipeline

`Rust -> Charon -> Aeneas -> Lean 4 model -> theorems -> Lean kernel`

Trusted, not proven: rustc's MIR, Charon, Aeneas and its std models, the Lean kernel, and the user's spec.

## Steps

1. **Scan (`sorrynot scan`)**
   - Identify pure, sequential functions in the supported Aeneas subset.
   - If the target mixes I/O, async, or unsupported features with core logic, refactor so the logic to prove lives in a pure core module.
   - See [references/aeneas-subset.md](references/aeneas-subset.md).

2. **Spec first (requires user approval)**
   - Write the specification in plain words **and** as a Lean 4 theorem signature.
   - Explicitly state **termination** and **panic-freedom** (e.g. `∃ out, fn args = ok out ∧ P args out`).
   - Provide at least one concrete **witness input** showing preconditions are satisfiable (prevents vacuous proofs).
   - **Stop and get user approval** before writing proofs or locking the spec.
   - Once approved, the human/CI updates `sorrynot.lock`. Never write or edit `sorrynot.lock` yourself.

3. **Property-test first**
   - Run property tests (or fuzzing) before attempting a Lean proof. It is the cheapest way to find bugs.
   - If a counterexample appears, report `bug found: <input>` with the replay command. Do not start proving buggy code.

4. **Extract**
   - Run `sorrynot extract` to invoke Charon + Aeneas and generate Lean 4 models.
   - **Never edit generated Lean files.** Treat them as read-only build artifacts.
   - One Lean module per Rust module. Verify one function at a time; callers use callee theorems, not bodies.

5. **Prove**
   - Write theorems and proofs in a separate Lean proof file importing the generated model.
   - Use no `sorry`, no new `axiom`, and no `native_decide`.
   - Never weaken an approved theorem statement or add a precondition without asking the user.
   - See [references/proof-patterns.md](references/proof-patterns.md) for Aeneas Lean 4 tactics.
   - If stuck, diagnose explicitly: **code bug**, **spec bug**, or **tool limit**. Say which.

6. **Run the anti-cheat gate**
   - Run `sorrynot check --json` and inspect every check result.
   - See [references/anti-cheat-gate.md](references/anti-cheat-gate.md) for all 8 checks and how to fix failures.
   - Never claim `proven` if any check fails or times out. A timeout is reported, never passed.

7. **Report final status**
   - End with **exactly one** of:
     - `proven`
     - `model-proven`
     - `tested, not proven: <why>`
     - `bug found: <input>`
     - `not done: <why>`

## Language Levels

- `proven`: Rust (supported Aeneas subset) — theorem checked against a model extracted from real code.
- `model-proven`: TypeScript, Python, Go (hand-written Lean model + differential tests against real code).
- `tested`: Anything else — property tests only.

Never report a higher verification level than was actually reached.
