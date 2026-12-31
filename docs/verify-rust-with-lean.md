# Verify Existing Rust with Lean 4

A practical guide to extracting pure Rust functions into Lean 4 using **Charon** and **Aeneas**, proving properties about them, and locking down the result with `sorrynot`.

## How the Pipeline Works

```text
Rust source
  └─> Charon (MIR/LLBC extraction)
        └─> Aeneas (functional translation to Lean 4)
              └─> Lean 4 model (generated, hash-pinned)
                    └─> Theorems & proofs (written by you or your agent)
                          └─> Lean 4 kernel + sorrynot gate
```

No special Rust annotations or custom DSL are required for supported pure subsets.

## Pinned Toolchain

Versions are pinned in `toolchain.lock` and `rust-toolchain.toml` so extraction and proofs are reproducible across machines and CI:

| Component | Pinned version |
| --- | --- |
| Rust nightly | `nightly-2026-11-25` |
| Charon | `nightly-2026.12.15` (`bea3fcc27f625ee05ffe2a1acd1d761e8d2f32b9`) |
| Aeneas | `nightly-2026.12.31-f06cd91` (`f06cd91e15348b9f52dd41a932ba96f5c3cfbb95`) |
| Lean 4 | `leanprover/lean4:v4.38.0-rc2` |

## Step-by-Step Workflow

### 1. Keep the target function extractable

Aeneas works best on pure, ownership-friendly Rust without:
- `unsafe` blocks or raw pointers
- trait objects (`dyn Trait`) or complex async runtimes
- FFI, global mutable state, or direct I/O

If your function lives inside a larger module with I/O or locks, extract the core decision logic into a small pure helper (see [`examples/rust-binary-search/working/src/lib.rs`](../examples/rust-binary-search/working/src/lib.rs)).

### 2. Configure `sorrynot.toml`

Add a `sorrynot.toml` next to your crate:

```toml
[project]
name = "my-crate"
language = "rust"
crate_root = "."

[verify]
entry_points = ["binary_search"]
level = "proven"

[gate]
forbid_sorry = true
forbid_axiom = true
forbid_native_decide = true
check_model_hash = true
```

### 3. Extract to Lean 4

Run Charon to produce LLBC and Aeneas to translate LLBC into Lean 4 definitions:

```sh
charon cargo --preset=aeneas -- --lib
aeneas -backend lean <crate>.llbc -dest lean/
```

Treat the generated Lean model as **read-only**. `sorrynot` hashes the generated model against the current Rust source so stale models cannot pass the gate.

### 4. Write the specification and proof

State the theorem in a separate spec/proof file importing the generated model. Prefer theorems that rule out:
- panics / arithmetic overflow / out-of-bounds indexing (total `ok` results in Aeneas's `Result` monad),
- postcondition violations (e.g., `Some i => arr[i] = target`),
- missing-element errors (e.g., `None => ∀ i < arr.len, arr[i] ≠ target`).

### 5. Run the gate

```sh
sorrynot check
```

The gate rebuilds/checks with the Lean kernel, rejects forbidden axioms and cheat vectors, and verifies model freshness.

## Common Pitfalls

- **Arithmetic overflow**: Aeneas models checked Rust arithmetic (`+`, `-`, `*`) explicitly. Use `lo + (hi - lo) / 2` instead of `(lo + hi) / 2`, and guard `hi = mid - 1` against `mid == 0`.
- **Loop termination**: Complex loops may require explicit well-founded recursion or loop invariants in the generated Lean file.
- **Unpinned toolchains**: Mixing an arbitrary Charon commit with a different Aeneas commit frequently causes LLBC schema mismatches. Always use `toolchain.lock`.
