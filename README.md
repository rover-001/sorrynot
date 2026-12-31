# sorrynot

**Your agent can't say sorry.**

Kernel-checked Lean 4 proofs for Rust written by AI coding agents, with an anti-cheat gate the agent cannot talk its way past.

![License](https://img.shields.io/badge/license-MIT-blue)
![Rust](https://img.shields.io/badge/rust-nightly--2026--11--25-orange)
![Lean 4](https://img.shields.io/badge/lean4-v4.38.0--rc2-purple)

## The problem

When an AI coding agent says *"done, proven"*, it usually means a test passed — or worse, it slipped in `sorry`, a custom `axiom`, `native_decide`, or a weakened theorem.

`sorrynot` runs your actual Rust through **Charon → Aeneas → Lean 4 kernel**, then enforces an **8-check anti-cheat gate** before any `proven` claim is allowed.

## Quick start

```sh
# Install from source
cargo install --path crates/sorrynot-cli

# Self-contained demo: passes a valid proof, catches a planted `sorry`
sorrynot demo

# Check installed verification tools (rustc, cargo, charon, aeneas, lean, lake)
sorrynot doctor

# Scan any Rust or TypeScript/JavaScript project for pure/provable functions
sorrynot scan path/to/project

# Extract a pure Rust crate to Lean 4
sorrynot extract path/to/crate --dest proofs/generated

# Run the 8-check anti-cheat gate (machine-readable JSON or text)
sorrynot check --json
```

Or via Docker:

```sh
docker run --rm ghcr.io/rover-001/sorrynot demo
```

## Real-world results (raw, failures included)

Measured on 2026-12-31 (Linux x86_64) against live repositories (`anarc`, `threadloom`, `checkmate`) and the 5 Phase 0 Rust spikes. Full breakdown and exact error logs live in [`docs/benchmarks.md`](./docs/benchmarks.md).

| Target | Language | `sorrynot scan` (pure-syntactic*) | Verification / Extraction result |
|---|---|---:|---|
| Phase 0 + `suite-45` (6 crates, **50+ functions**) | Rust | 58 / 58 | **57 theorems `proven`**, 0.36–0.94s extract, **2.81s** warm `lake build`, 0 `sorry`, 0 custom axioms |
| `checkmate` (whole repo) | TS/JS | 146 / 169 (86.4%) | `computeMedian`: **`model-proven`** (0.64s Lean + **10,000 / 10,000** diff tests in 75.9 ms) |
| `anarc` (`cloudflare/`) | TS/JS | 80 / 167 (47.9%) | Flags `async` handlers, `Date.now`, `console.*` |
| `anarc` (`crates/`) | Rust | 99 / 124 (79.8%) | `anarc-telemetry` whole crate: **OOM (`SIGKILL`) at 71.65s**; verbatim `png_dimensions`: **FAIL** (`interp/Interp.ml:684` + 4 axioms) |
| `threadloom` (8 crates) | Rust | 201 / 230 (87.4%) | `wasm-bindgen` / `web-sys` / `serde_json` deps require pure-core isolation |

**690 functions scanned across live repos** (354 Rust, 336 TS/JS).  
\* `sorrynot scan` is currently syntactic per-function, not transitive across callees.

### Phase 0 Rust proofs (`spike/lean-proofs/`)

| Spike | Theorems proven | Check time | Axioms |
|---|---:|---:|---|
| `checked-average` | 1 | 0.96s | `[propext, Classical.choice, Quot.sound]` |
| `binary-search` | 2 | 1.80s | `[propext, Classical.choice, Quot.sound]` |
| `varint` | 3 | 1.20s | `[propext, Classical.choice, Quot.sound]` |
| `ring-buffer` | 4 | 1.30s | `[propext, Classical.choice, Quot.sound]` |
| `token-bucket` | 1 | 0.95s | `[propext, Classical.choice, Quot.sound]` |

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
| `fresh_extraction` | Lean model does not match current Rust source |
| `build` | `lake build` fails |
| `axiom_audit` | Forbidden token (`sorry`, `admit`, `axiom`, `native_decide`, `unsafe`, `implemented_by`, `extern`) or disallowed axiom appears |
| `spec_lock` | Theorem statement or preconditions differ from the approved SHA-256 hash in `sorrynot.lock` |
| `vacuity` | Preconditions have no demonstrated witness input |
| `status_level` | Reported level exceeds what was actually verified |
| `coverage` | A listed target function in `sorrynot.toml` has no theorem |
| `mutation` | Proof still passes after the Rust code is deliberately broken (`--mutate`) |

The agent must not write `sorrynot.lock`.

## CLI commands

| Command | Purpose |
|---|---|
| `sorrynot init` | Generate default `sorrynot.toml` and `sorrynot.lock` |
| `sorrynot scan <path>` | Classify Rust (`pub fn`) and TS/JS (`export function`) functions as pure/provable vs impure |
| `sorrynot extract <crate>` | Run Charon + Aeneas to generate Lean 4 models |
| `sorrynot check` | Run all 8 gate checks (`--json`, `--changed`, `--skip-build`, `--mutate`) |
| `sorrynot report` | Emit a markdown gate report |
| `sorrynot doctor` | Verify installed toolchain versions and paths |
| `sorrynot demo` | Self-contained check: valid proof passes, planted `sorry` fails |
| `sorrynot guide` | Offline quick-start guide |
| `sorrynot bench` | Summarize benchmark results |
| `sorrynot build-dist` | Generate `dist/` agent bundles from `rules/sorrynot.md` and `skills/` |

## Repository layout

```text
sorrynot/
  Cargo.toml  rust-toolchain.toml  toolchain.lock
  Dockerfile  install.sh  llms.txt  LICENSE  CONTRIBUTING.md  CHANGELOG.md
  rules/sorrynot.md                 single source of truth agent rules (1,709 bytes, < 2 KB)
  skills/sorrynot/                  SKILL.md + references/
  skills/sorrynot-review/           adversarial proof & spec review skill
  commands/  hooks/  .claude-plugin/
  crates/                           lang, core, extract, lean, gate, bench, build, cli
  spike/                            5 Phase 0 Rust crates + spike/lean-proofs/
  examples/rust-binary-search/      working and planted-bug examples
  benchmarks/                       48-task manifest, targets, real-project proofs & diff tests
  docs/                             guides, spike log, and raw benchmark data
```

## Limits (honest v1 boundaries)

- **Rust subset:** safe, sequential Rust only. `unsafe`, concurrency, interior mutability, floats, and most external-crate calls are out of scope for v1.
- **Unmodeled stdlib calls:** Aeneas emits an `axiom` for calls it does not model yet (e.g. `u64::saturating_mul` in `token-bucket`, or `then_some`/`Option::branch`/`Result::ok`/`Slice::starts_with` in verbatim `anarc` `png_dimensions`). `axiom_audit` rejects them.
- **Whole-crate extraction:** crates with heavy I/O dependencies (e.g. `reqwest`/`rustls` in `anarc-telemetry`) OOM Aeneas — isolate pure logic into its own core module first.
- **Syntactic scanner:** `sorrynot scan` checks each function body individually and does not yet trace purity transitively across callees.
- **Locking UX:** no `sorrynot lock` convenience command yet; approved theorem hashes are written to `sorrynot.lock` directly.
- **TS/JS guarantee:** `model-proven` proves properties of a hand-written Lean model plus differential tests — it is not automated code extraction.

## Docs

- [`docs/benchmarks.md`](./docs/benchmarks.md) — raw live-repo benchmark data and failures
- [`docs/spike.md`](./docs/spike.md) — Phase 0 feasibility spike timings and Aeneas notes
- [`docs/verify-rust-with-lean.md`](./docs/verify-rust-with-lean.md) — verifying Rust with Charon + Aeneas + Lean 4
- [`docs/stop-agents-using-sorry.md`](./docs/stop-agents-using-sorry.md) — every cheat vector and how the gate blocks it
- [`docs/language-levels.md`](./docs/language-levels.md) — `proven` vs `model-proven` vs `tested`
- [`docs/real-projects.md`](./docs/real-projects.md) — Phase 4 real-project tracking template

## Pinned toolchain

All versions are pinned in [`toolchain.lock`](./toolchain.lock) and [`rust-toolchain.toml`](./rust-toolchain.toml).

## License

MIT © 2026 rover-001
