# Verification Levels & Trust Boundary

Not every function or language has the same extraction support. `sorrynot` assigns every verified item an explicit level so teams never mistake a test suite or a hand-written model for a proof about compiled source code.

## Levels

### `proven`

A Lean 4 proof checked by the Lean kernel over a model **automatically extracted** from the actual source code (for Rust: `Rust → Charon → Aeneas → Lean 4`).

- Model freshness is enforced by hash comparison against the source.
- Proof hygiene is enforced by `sorrynot check` (no `sorry`, no custom axioms, no `native_decide`, no unapproved theorem edits).
- Strongest guarantee supported by `sorrynot`.

### `model-proven`

A Lean 4 proof checked by the Lean kernel over a **separate or hand-written model** (for example, a spec/model extracted manually from another language or a Rust module that cannot yet pass through Aeneas).

- The mathematical logic of the model is kernel-verified.
- **Equivalence between the model and the production source code is NOT mechanically proven.** It must be backed by differential tests, property tests, or code review.
- `sorrynot` reports this level distinctly so it is never conflated with `proven`.

### `tested`

No Lean kernel proof covers the implementation. Correctness relies on unit tests, property-based tests, fuzzing, or runtime assertions.

- Useful for I/O layers, thin wrappers, concurrency harnesses, and third-party bindings.
- Zero false sense of formal assurance.

## Summary Comparison

| Level | Proof checked by Lean kernel? | Automatically extracted from source? | Anti-cheat gate applies? |
| --- | --- | --- | --- |
| `proven` | Yes | Yes | Yes (including model hash) |
| `model-proven` | Yes | No (hand-written / separate model) | Yes (proof axioms & spec lock) |
| `tested` | No | N/A | N/A (runs test suite) |

## Explicit Trust Boundary

Even at the `proven` level, formal verification has a trusted computing base (TCB). For the Rust pipeline, the following components are **trusted, not proven**:

1. **`rustc` and its MIR lowering** — we assume MIR accurately reflects Rust source semantics.
2. **Charon** — we assume Charon faithfully exports MIR to LLBC.
3. **Aeneas and its standard library models** — we assume the Lean translation and `core`/`alloc`/`std` models accurately reflect Rust's semantics (including integer widths and panics).
4. **The Lean 4 kernel** — we assume the kernel faithfully type-checks proof terms (with only standard axioms allowed).
5. **Your specification** — a valid proof of the wrong theorem still allows the wrong behavior. Specs should be small, readable, and reviewed separately from proofs.
