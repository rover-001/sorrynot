# Phase 0: Feasibility Spike

Testing the pinned Charon + Aeneas + Lean 4 toolchain (`toolchain.lock`) on five realistic pure Rust functions before scaling up.

## Pinned toolchain

| Component | Version / Pin |
|---|---|
| Rust nightly | `nightly-2026-11-25` |
| Charon | `nightly-2026.12.15` (pin `bea3fcc27f625ee05ffe2a1acd1d761e8d2f32b9`) |
| Aeneas | `nightly-2026.12.31-f06cd91` (commit `f06cd91e15348b9f52dd41a932ba96f5c3cfbb95`) |
| Lean 4 | `leanprover/lean4:v4.38.0-rc2` |
| Mathlib | `v4.38.0-rc2` |

## Extraction results

All 5 crates extracted cleanly via `charon cargo --preset=aeneas` and `aeneas -backend lean`:

| Spike | Rust crate | Extraction time (Aeneas) | LLBC size | Generated axioms | Status |
|---|---|---:|---:|---:|---|
| 1. Checked average | `spike/checked-average` | 0.36s | 150 KB | 0 | Extracted cleanly |
| 2. Binary search | `spike/binary-search` | 0.66s | 181 KB | 0 | Extracted cleanly (`@[rust_loop]`) |
| 3. Varint encode/decode | `spike/varint` | 0.68s | 221 KB | 0 | Extracted cleanly (`@[rust_loop]`) |
| 4. Ring buffer push/pop | `spike/ring-buffer` | 0.41s | 199 KB | 0 | Extracted cleanly (`Array Std.U64 8#usize`) |
| 5. Token-bucket refill | `spike/token-bucket` | 0.48s (after fix) | 179 KB | 1 → 0 | Initial run emitted `axiom core.num.U64.saturating_mul`; replaced with `checked_mul` + `match` |

## Key findings

### 1. `u64::saturating_mul` is unmodeled in Aeneas stdlib

In the first extraction of `spike/token-bucket`:

```rust
let added = elapsed.saturating_mul(self.rate_per_sec);
```

Aeneas emitted:

```lean
@[rust_fun "core::num::{u64}::saturating_mul"]
axiom core.num.U64.saturating_mul : Std.U64 → Std.U64 → Result Std.U64
```

Checking `.tools/aeneas/backends/lean/Aeneas/Std/Scalar/SaturatingOps.lean` confirmed only `saturating_add` and `saturating_sub` are modeled; `saturating_mul` is missing. However, `checked_mul` IS modeled in `Std/Scalar/CheckedOps/Mul.lean` with `U64.checked_mul_bv_spec`. Replacing `saturating_mul` with:

```rust
let added = match elapsed.checked_mul(self.rate_per_sec) {
    Some(v) => v,
    None => u64::MAX,
};
```

eliminated the axiom completely and produced pure, computable Lean 4.

**Why this matters:** this is the exact failure mode `sorrynot check`'s `axiom_audit` catches. Even without an agent trying to cheat, an unmodeled stdlib call can silently introduce an `axiom` into generated Lean.

### 2. `aeneas-linux-x86_64.tar.gz` bundles Charon and `backends/lean`

The prebuilt Aeneas release archive already includes `aeneas`, `charon`, `charon-driver`, `rust-toolchain`, and `backends/lean/`. Only Lean 4 `v4.38.0-rc2` via `elan` needs to be installed separately (plus the prebuilt `lean-build-aeneas-x86_64-unknown-linux-gnu.tar.gz` to avoid compiling Mathlib/Aeneas from source).

### 3. `charon --version` is not supported

Charon uses subcommand-based CLI (`charon cargo ...`), so `sorrynot doctor` probes tool presence directly instead of assuming `--version` succeeds.

## Proof results

**Result: 5 / 5 proven — PASS** (target was 4 / 5). All 10 theorems across the 5 spike modules compile cleanly under `leanprover/lean4:v4.38.0-rc2` with zero warnings, zero `sorry`, zero `native_decide`, and only the standard axioms `[propext, Classical.choice, Quot.sound]`.

| Spike | Proof module | Theorems proven | Check time | Axioms |
|---|---|---|---:|---|
| 1. Checked average | `Spike/CheckedAverage.lean` | `checked_average_spec` | 0.96s | `[propext, Classical.choice, Quot.sound]` |
| 2. Binary search | `Spike/BinarySearch.lean` | `binary_search_sound` (plus `binary_search_loop_sound`) | 1.80s | `[propext, Classical.choice, Quot.sound]` |
| 3. Varint encode/decode | `Spike/Varint.lean` | `encode_varint_empty`, `decode_varint_empty`, `encode_varint_single_byte` | 1.20s | `[propext, Classical.choice, Quot.sound]` |
| 4. Ring buffer push/pop | `Spike/RingBuffer.lean` | `new_valid`, `push_spec`, `push_full_spec`, `pop_spec` | 1.30s | `[propext, Classical.choice, Quot.sound]` |
| 5. Token-bucket refill | `Spike/TokenBucket.lean` | `refill_spec` | 0.95s | `[propext, Classical.choice, Quot.sound]` |

Full warm `lake build` (`spike/lean-proofs/`): **2.93s** (3,684 jobs).

### Lean 4 / Aeneas v4.38 notes discovered during proofs

1. Aeneas v4.38 represents specs as Hoare triples `f x ⦃ r => P r ⦄` rather than raw `∃ r, f x = ok r ∧ P r`; `step as ⟨v, hv⟩` works natively on `⦃ ... ⦄`.
2. `loop` uses `partial_fixpoint`, so `rw [loop]; dsimp only; rw [my_loop.body]` unfolds a single iteration cleanly for strong induction proofs (e.g. `binary_search_loop_sound`).
3. `u64::saturating_mul` is unmodeled and emits an `axiom`, whereas `checked_mul` + `match` and `saturating_add` are modeled cleanly.
