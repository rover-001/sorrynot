# Aeneas Supported Subset (Rust)

`sorrynot` uses Charon + Aeneas to translate safe, sequential Rust MIR into pure Lean 4 models. Versions are pinned in `toolchain.lock`.

## Supported (in scope for `proven`)

- Safe, sequential Rust functions and pure structs/enums.
- Fixed-width integer arithmetic (`u8`..`u128`, `i8`..`i128`, `usize`, `isize`) via `Aeneas.Std` (`UScalar`/`IScalar`).
- Checked/overflow-safe operations modeled in Aeneas std, e.g. `checked_mul`, `saturating_add`.
- Slices and fixed-size arrays (`Slice α`, `Array α n`), indexing via `Slice.index_usize` / `Array.index_usize`.
- Simple `while` / `loop` loops (extracted via `Aeneas.Std.loop` and `@[rust_loop_body]`).
- `Option`, `Result`, tuples, structs, enums, and pattern matching.
- Pure helper methods on structs (e.g., `TokenBucket::refill`).

## Partial (test before relying on)

- Closures and higher-order functions.
- Iterators and iterator adapters.
- Nested loops (proofs get harder quickly; prefer extracting inner loops into helpers).
- Complex generics and trait bounds.
- String manipulation methods.

## Out of scope for v1

- `unsafe` code and raw pointers.
- Concurrency, threads, atomics, and `async`/`await`.
- Interior mutability (`RefCell`, `Mutex`, `Cell`).
- Floating-point arithmetic (`f32`, `f64`).
- Most external-crate calls and OS/filesystem/network I/O.

For code using out-of-scope features, move the core logic into a pure module and verify that module instead. Otherwise, report `tested, not proven: <why>`.

## Phase 0 Extraction Notes (Real Findings)

- **`u64::saturating_mul` emits an unmodeled axiom!**
  In the Phase 0 `token-bucket` spike, calling `u64::saturating_mul` caused Aeneas to emit an unmodeled function/axiom outside the allowed axiom list, which fails the axiom audit gate.
  **Workaround:** Use `checked_mul` with explicit `match` fallback to `u64::MAX`, which extracts cleanly into modeled `U64.checked_mul` (no extra axioms):
  ```rust
  let added = match elapsed.checked_mul(self.rate_per_sec) {
      Some(v) => v,
      None => u64::MAX,
  };
  let next = self.tokens.saturating_add(added);
  ```
- **`core.num.U64.saturating_add` is modeled.** It extracts cleanly via `lift (core.num.U64.saturating_add ...)`.
- **Arithmetic is panic-checked.** `+`, `-`, `/`, and indexing return `Result` in Lean; your theorem must prove they evaluate to `ok ...`, never `fail ...`.
- **Keep pure functions small.** Large functions with many branches produce large Lean `do`-blocks and slow proof elaboration.
