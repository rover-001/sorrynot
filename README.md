<p align="center">
  <img src="docs/assets/banner.svg" alt="sorrynot — Your agent can't say sorry." width="100%" />
</p>

<p align="center">
  <strong>Kernel-checked Lean 4 proofs for Rust written by AI coding agents, with an anti-cheat gate the agent cannot talk its way past.</strong>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/license-MIT-blue" alt="License" />
  <img src="https://img.shields.io/badge/rust-nightly--2026--11--25-orange" alt="Rust" />
  <img src="https://img.shields.io/badge/lean4-v4.38.0--rc2-purple" alt="Lean 4" />
  <img src="https://img.shields.io/badge/theorems_proven-59-10b981" alt="Theorems proven" />
  <a href="https://github.com/rover-001/sorrynot/actions/workflows/ci.yml"><img src="https://github.com/rover-001/sorrynot/actions/workflows/ci.yml/badge.svg" alt="CI" /></a>
  <a href="https://github.com/rover-001/sorrynot/releases"><img src="https://img.shields.io/github/v/tag/rover-001/sorrynot?label=release" alt="Release" /></a>
</p>

## The problem

When an AI coding agent says *"done, proven"*, it usually means a test passed — or worse, it slipped in `sorry`, a custom `axiom`, `native_decide`, or a weakened theorem.

`sorrynot` runs your actual Rust through **Charon → Aeneas → Lean 4 kernel**, then enforces an **8-check anti-cheat gate** (including live `#print axioms` verification and model mutation testing) before any `proven` claim is allowed.

## Quick start

```sh
# Install from source
cargo install --path crates/sorrynot-cli

# Self-contained demo: runs Lean 4 kernel on a valid proof, catches a planted `sorry`
sorrynot demo

# Check installed verification tools (rustc, cargo, charon, aeneas, lean, lake)
sorrynot doctor

# Scan any Rust or TypeScript/JavaScript project for pure/provable functions (transitive)
sorrynot scan path/to/project

# Extract a pure Rust crate to Lean 4 (supports relative --dest)
sorrynot extract path/to/crate --dest proofs/generated

# Lock approved theorem, source, and model SHA-256 hashes in sorrynot.lock
sorrynot lock

# Run the 8-check anti-cheat gate (live lake build + #print axioms + optional --mutate)
sorrynot check --lean-dir path/to/lean --mutate
sorrynot check --skip-build --no-extract --json
```

Or via Docker:

```sh
docker run --rm ghcr.io/rover-001/sorrynot demo
```

## Real-world results (raw, failures included)

Measured on 2026-12-31 – 2027-01-01 (Linux x86_64) against **9 live repositories** (`anarc`, `threadloom`, `checkmate`, `stella`, `heald`, `mapple`, `slopes`, `watcher`, and `sorrynot/crates` itself). Full breakdown and exact error logs live in [`docs/benchmarks.md`](./docs/benchmarks.md).

### Verified proofs (59 theorems, 0 `sorry`, 0 custom axioms)

| Target | Language | Functions | Verification result |
|---|---|---:|---|
| Phase 0 + `suite-45` (6 crates) | Rust | 50+ | **57 theorems `proven`**, 0.36–0.94s extract, **2.81s** warm `lake build`, 0 custom axioms |
| `anarc-png-dimensions-pure` (isolated rewrite) | Rust | 1 | **2 theorems `proven`**, <1.0s extract, **1.15s** warm `lake build`, live `#print axioms` clean |
| `checkmate/benchmarks/stats.mjs::computeMedian` | TS/JS | 1 | **`model-proven`** (0.64s Lean + **10,000 / 10,000** diff tests in 75.9 ms) |

### Live repository scan (transitive call-graph purity)

| Project | Language | Functions | Pure (transitive) | Notes |
|---|---|---:|---:|---|
| `anarc` (`crates/`) | Rust | 124 | 66 (53.2%) | Down from 79.8% syntactic — caught **33 hidden impure wrappers** |
| `anarc` (`cloudflare/`) | TS/JS | 167 | 80 (47.9%) | Flags `async` handlers, `Date.now`, `console.*` |
| `threadloom` (`crates/`) | Rust | 246 | 81 (32.9%) | Down from 87.4% syntactic — caught wrappers over I/O/deps |
| `checkmate` (whole repo) | TS/JS | 169 | 146 (86.4%) | `computeMedian` verified as **`model-proven`** |
| `stella` | Rust | 499 | 268 (53.7%) | RL/domain crates; flags `f32`/`f64` and I/O |
| `heald` | Rust | 196 | 82 (41.8%) | Tooling crates with fs/process wrappers |
| `mapple` | Rust | 249 | 89 (35.7%) | App crates |
| `slopes` | Rust | 62 | 28 (45.2%) | Whole-crate extract >20s timeout |
| `watcher` | TS/JS | 8 | 3 (37.5%) | Small JS/TS utility |
| `sorrynot/crates` (dogfood) | Rust | 54 | 27 (50.0%) | Dogfooded on itself |
| **Total (9 repos)** | **Rust + TS/JS** | **1,774** | **870 (49.0%)** | **641 / 1,430 Rust (44.8%) · 229 / 344 TS/JS (66.6%)** |

### Raw extraction failures (kept visible)

| Target | Result | Finding |
|---|---|---|
| `anarc/crates/anarc-telemetry` (whole crate) | **FAIL (OOM)** | `SIGKILL` at 71.65s (`reqwest`/`rustls`/`serde_json`) |
| `anarc` verbatim `png_dimensions` | **FAIL (Aeneas)** | `interp/Interp.ml:684` on `bool::then_some` + 4 unmodeled axioms |
| Isolated `anarc-png-dimensions-pure` | **PASS (`proven`)** | Rewriting `starts_with`/`?`/`then_some` → 0 axioms, 2 theorems proven in 1.15s |

## What "proven" means

`sorrynot` proves that a function satisfies a written spec. It cannot prove the spec is what you wanted.

**Pipeline:** `Rust → Charon → Aeneas → Lean 4 model → theorems → Lean kernel`

**Trusted, not proven:** rustc's MIR, Charon, Aeneas and its std models, the Lean kernel, and your spec.

| Level | Languages | Meaning |
|---|---|---|
| `proven` | Rust (supported subset) | Lean kernel-checked theorem about a model extracted from the actual Rust code |
| `model-proven` | TypeScript / JS (Go, Python planned) | Lean kernel-checked theorem about a hand-written model, plus differential property tests against real code |
| `tested` | Anything else | Property tests only |

## The 8-check gate (`sorrynot check`)

| Check | Fails when |
|---|---|
| `fresh_extraction` | Source or Lean model hash does not match `sorrynot.lock` |
| `build` | `lake build` fails |
| `axiom_audit` | Forbidden token (`sorry`, `admit`, `axiom`, `native_decide`, `unsafe`, `implemented_by`, `extern`) or live `#print axioms` reports anything outside allowlist |
| `spec_lock` | Theorem statement or preconditions differ from the approved SHA-256 hash in `sorrynot.lock` |
| `vacuity` | Preconditions have no demonstrated witness input |
| `status_level` | Reported level exceeds what was actually verified (never defaults to `proven` when build fails/skips) |
| `coverage` | A listed target function in `sorrynot.toml` has no theorem |
| `mutation` | Proof still passes after mutating operators in the Lean model (`--mutate`) |

The agent must not write `sorrynot.lock`.

## CLI commands

| Command | Purpose |
|---|---|
| `sorrynot init` | Generate default `sorrynot.toml` and `sorrynot.lock` |
| `sorrynot scan <path>` | Classify Rust (`pub fn`) and TS/JS (`export function`) functions with transitive purity propagation |
| `sorrynot extract <crate>` | Run Charon + Aeneas to generate Lean 4 models (canonicalizes relative `--dest`) |
| `sorrynot lock` | Compute and write normalized theorem, source, and model SHA-256 hashes to `sorrynot.lock` |
| `sorrynot check` | Run all 8 gate checks (`--lean-dir`, `--mutate`, `--no-extract`, `--skip-build`, `--changed`, `--json`) |
| `sorrynot report` | Emit a markdown gate report |
| `sorrynot doctor` | Verify installed toolchain versions and paths |
| `sorrynot demo` | Self-contained check: runs Lean 4 kernel on a valid proof, catches a planted `sorry` |
| `sorrynot guide` | Offline quick-start guide |
| `sorrynot bench` | Summarize benchmark results |
| `sorrynot build-dist` | Generate `dist/` agent bundles from `rules/sorrynot.md` and `skills/` |

## Limits (honest v1 boundaries)

- **Rust subset:** safe, sequential Rust only. `unsafe`, concurrency, interior mutability, floats, and most external-crate calls are out of scope for v1.
- **Unmodeled stdlib calls:** Aeneas emits an `axiom` for calls it does not model yet (e.g. `u64::saturating_mul` in `token-bucket`, or `then_some`/`Option::branch`/`Result::ok`/`Slice::starts_with` in verbatim `anarc` `png_dimensions`). `axiom_audit` rejects them; rewriting without that sugar (`anarc-png-dimensions-pure`) passes with 0 axioms.
- **Whole-crate extraction:** crates with heavy I/O dependencies (e.g. `reqwest`/`rustls` in `anarc-telemetry`) OOM or time out — isolate pure logic into its own core module first.
- **Name-based transitive scan:** `sorrynot scan` propagates impurity by function name rather than type-resolved call graph, so common method names (`new`, `len`, `path`) can over-taint unrelated pure methods in large workspaces.
- **TS/JS guarantee:** `model-proven` proves properties of a hand-written Lean model plus differential tests — it is not automated code extraction.

## Docs

- [`docs/benchmarks.md`](./docs/benchmarks.md) — raw 9-repo benchmark data and failures
- [`docs/spike.md`](./docs/spike.md) — Phase 0 feasibility spike timings and Aeneas notes
- [`docs/verify-rust-with-lean.md`](./docs/verify-rust-with-lean.md) — verifying Rust with Charon + Aeneas + Lean 4
- [`docs/stop-agents-using-sorry.md`](./docs/stop-agents-using-sorry.md) — every cheat vector and how the gate blocks it
- [`docs/language-levels.md`](./docs/language-levels.md) — `proven` vs `model-proven` vs `tested`
- [`docs/real-projects.md`](./docs/real-projects.md) — Phase 4 real-project tracking template

## Pinned toolchain

All versions are pinned in [`toolchain.lock`](./toolchain.lock) and [`rust-toolchain.toml`](./rust-toolchain.toml).

## License

MIT © 2026 rover-001
