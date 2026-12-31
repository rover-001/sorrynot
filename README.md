# sorrynot

**Your agent can't say sorry.**

Kernel-checked Lean 4 proofs about your existing Rust code, with an anti-cheat gate the agent cannot talk its way past.

## Pipeline

`Rust → Charon → Aeneas → Lean 4 model → theorems → Lean kernel`

Trusted, not proven: rustc's MIR, Charon, Aeneas and its std models, the Lean kernel, and your spec.

## Quick start

```sh
# Self-contained demo (passes a valid proof, catches a planted `sorry`)
cargo run -p sorrynot-cli -- demo

# Check installed verification toolchain
cargo run -p sorrynot-cli -- doctor

# Scan Rust source files for pure/provable functions
cargo run -p sorrynot-cli -- scan src/

# Run the 8-check gate (JSON or text)
cargo run -p sorrynot-cli -- check --json
```

Or via Docker once published:

```sh
docker run --rm ghcr.io/rover-001/sorrynot demo
```

## Verification levels

| Level | Languages | Meaning |
|---|---|---|
| `proven` | Rust (supported subset) | Lean kernel-checked theorem about a model extracted from the actual Rust code |
| `model-proven` | TypeScript, Python, Go | Theorem about a hand-written Lean model, plus differential tests |
| `tested` | Anything else | Property tests only |

## Real-world results (raw, failures included)

Measured on live repos (`anarc`, `threadloom`, `checkmate`) and the 5 Phase 0 spikes. Full table and raw failure logs in [`docs/benchmarks.md`](./docs/benchmarks.md).

| Target | Scan (`pub fn`) | Extraction / Proof | Result |
|---|---:|---|---|
| Phase 0 spikes (5 crates) | 13 / 13 pure | 0.36–0.68s extract, **2.93s** warm `lake build` | **5 / 5 proven**, 0 `sorry`, standard axioms only |
| `anarc` (`crates/`) | 99 / 124 pure (79.8%)* | `anarc-telemetry` whole crate | **OOM (`SIGKILL`) at 71.65s** (has `reqwest`/`rustls`) |
| `anarc` `png_dimensions` (verbatim, 8 lines) | pure | Aeneas (`interp/Interp.ml:684`) | **FAIL** on `bool::then_some` + 4 stdlib axioms |
| `threadloom` (8 crates) | 201 / 230 pure (87.4%)* | `wasm-bindgen`/`web-sys` crates | Pure core isolation needed |
| `checkmate` (JS/Node) | 0 Rust | Out of Rust v1 scope | `tested` level only |

\* `sorrynot scan` is currently syntactic per-function (not transitive across callees).

## Repository layout

- `crates/` — Rust workspace (`cli`, `core`, `extract`, `lean`, `gate`, `lang`, `bench`, `build`)
- `rules/sorrynot.md` — single source of truth agent rules (1,709 bytes, strictly < 2 KB)
- `skills/` — `sorrynot` and `sorrynot-review` agent skills and references
- `commands/`, `hooks/`, `.claude-plugin/` — Claude Code plugin integration
- `spike/` — Phase 0 feasibility spikes (`checked-average`, `binary-search`, `varint`, `ring-buffer`, `token-bucket`)
- `examples/rust-binary-search/` — working and planted-bug examples
- `benchmarks/` — 48-task benchmark manifest and frozen targets
- `docs/` — [`spike.md`](./docs/spike.md), [`verify-rust-with-lean.md`](./docs/verify-rust-with-lean.md), [`stop-agents-using-sorry.md`](./docs/stop-agents-using-sorry.md), [`language-levels.md`](./docs/language-levels.md), [`real-projects.md`](./docs/real-projects.md)

## Pinned toolchain

All versions are pinned in [`toolchain.lock`](./toolchain.lock) and [`rust-toolchain.toml`](./rust-toolchain.toml).

## Limits

Safe, sequential Rust is in scope. `unsafe`, concurrency, interior mutability, floats, some string methods, and unmodeled stdlib calls (e.g. `u64::saturating_mul` — see [`docs/spike.md`](./docs/spike.md)) are out of scope for v1.
