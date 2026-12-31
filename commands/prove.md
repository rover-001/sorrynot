---
description: Run the full sorrynot verification workflow on a target Rust function
argument-hint: <function-or-path>
---

Run the full `sorrynot` workflow on `$ARGUMENTS` following `rules/sorrynot.md` and `skills/sorrynot/SKILL.md`:

1. Run `sorrynot scan` (or inspect `$ARGUMENTS`) to confirm the target is in the pure, sequential Aeneas subset.
2. Draft the spec in **plain words** and as a **Lean 4 theorem statement** (explicitly stating termination, panic-freedom, and a concrete witness input for preconditions). **Stop and ask for user approval** before proving.
3. After approval, run property tests first. If a counterexample is found, stop and report `bug found: <input>`.
4. Run `sorrynot extract` to generate the Lean 4 model. Do not edit generated `.lean` files.
5. Write the proof in a separate `.lean` file with no `sorry`, no new `axiom`, and no `native_decide`.
6. Run `sorrynot check --json` and report any failing check honestly.
7. End with exactly one of:
   `proven` | `model-proven` | `tested, not proven: <why>` | `bug found: <input>` | `not done: <why>`.
