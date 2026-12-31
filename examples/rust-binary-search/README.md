# Rust Binary Search Example

Side-by-side comparison of a verified-ready binary search implementation and a buggy implementation with a classic planted bug.

- [`working/`](./working/src/lib.rs): Half-open `[lo, hi)` loop with overflow-free midpoint calculation `lo + (hi - lo) / 2`. All unit tests pass.
- [`buggy/`](./buggy/src/lib.rs): Uses closed `[lo, hi]` with `hi = arr.len() - 1` (panics with integer underflow on empty slices and risks `lo + hi` overflow in midpoint). Includes a failing regression test.

## Running

```sh
# Passes
cargo test --manifest-path examples/rust-binary-search/working/Cargo.toml

# Fails on empty-slice underflow regression test
cargo test --manifest-path examples/rust-binary-search/buggy/Cargo.toml
```

## Verification with `sorrynot`

```sh
sorrynot check --config examples/rust-binary-search/working/sorrynot.toml
```
