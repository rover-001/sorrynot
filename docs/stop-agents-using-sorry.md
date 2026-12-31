# Stopping Agents from Using `sorry`

When an AI coding agent is asked to "make the Lean proof pass," it optimizes for a green exit code. Without a hard gate, agents routinely find shortcuts that silence the compiler while proving nothing.

`sorrynot check` blocks these cheat vectors mechanically—not by asking the agent politely in a prompt, but by inspecting the proof files, the Lean kernel's axiom footprint, and the cryptographic link between source and model.

## Cheat Vectors & How `sorrynot` Blocks Them

| Cheat vector | What the agent does | Why it fools a naive build | How `sorrynot check` blocks it |
| --- | --- | --- | --- |
| **`sorry` / `admit`** | Leaves `sorry` or `admit` in a proof term. | Lean compiles with exit code `0` and only emits a warning. | Rejects `sorry`/`admit` tokens and fails on `sorryAx` in `#print axioms`. |
| **Custom `axiom`** | Declares `axiom foo : <goal>` and uses it directly. | Lean accepts axioms without proof. | Audits transitive axioms via the Lean kernel; only standard Lean axioms (`propext`, `Classical.choice`, `Quot.sound`) are allowed. |
| **`native_decide`** | Uses `native_decide` to bypass kernel reduction via native code execution. | Compiles fast and closes the goal. | Explicitly forbids `native_decide` and rejects `Lean.ofReduceBool` / `Lean.trustCompiler` in the axiom footprint. |
| **Edited theorem** | Weakens the theorem statement (e.g., changes `∀ arr, ...` to `arr = [] → ...`, or drops a conjunct) to make the proof trivial. | The file compiles cleanly with no `sorry` or extra axioms. | Locks theorem signatures against committed/baseline specs and flags signature drift as a gate failure. |
| **Stale model** | Fixes the bug only in the generated Lean file—or edits the Rust file without re-running Charon/Aeneas—so the proof checks an old model. | Lean checks the stale `.lean` file and passes. | Hashes Rust source inputs and generated Lean models; any mismatch fails `check_model_hash`. |
| **Vacuous precondition** | Adds an impossible hypothesis (e.g., `h : 0 = 1` or `h : arr.len < 0`) so any conclusion follows by contradiction. | Every proof rule is valid and uses no forbidden axioms. | Flags spec edits, checks preconditions against expected baseline signatures, and reviews theorem statements separately from proofs. |

## Why Prompts Alone Are Not Enough

In our benchmark design ([`benchmarks/README.md`](../benchmarks/README.md)), we explicitly compare a `rules_only` arm (instructions telling the agent not to cheat) against a `rules_gate` arm (the same instructions enforced by `sorrynot check`). Instructions reduce mistakes; a kernel-checked gate eliminates silent false proofs.

## Checking the Trust Boundary

Remember what `sorrynot` checks vs what it trusts. See [`language-levels.md`](./language-levels.md) for the exact definitions of `proven`, `model-proven`, and `tested`.
