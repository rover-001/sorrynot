# Real-World Benchmarks & Honest Results

Measured on **2026-12-31** on Linux x86_64 with the pinned toolchain (`toolchain.lock`: Rust `nightly-2026-11-25`, Charon `nightly-2026.12.15`, Aeneas `nightly-2026.12.31-f06cd91`, Lean `v4.38.0-rc2`).

No synthetic pass rates. These are raw measurements from live repositories.

## 1. Pure Rust verification suite — **50 / 50 proven** (57 theorems)

Extracted via Charon + Aeneas and verified with `leanprover/lean4:v4.38.0-rc2` (`spike/lean-proofs/`): **0 `sorry`, 0 `admit`, 0 `axiom`, 0 `native_decide`**, standard axioms only (`[propext, Classical.choice, Quot.sound]`).

| Crate | Functions | Extraction time | Theorems proven | Check time | Axioms |
|---|---:|---:|---:|---:|---|
| `checked-average` | 1 | 0.36s | 1 | 0.96s | `[propext, Classical.choice, Quot.sound]` |
| `binary-search` | 1 | 0.66s | 2 | 1.80s | `[propext, Classical.choice, Quot.sound]` |
| `varint` | 2 | 0.68s | 3 | 1.20s | `[propext, Classical.choice, Quot.sound]` |
| `ring-buffer` | 1 (4 ops) | 0.41s | 4 | 1.30s | `[propext, Classical.choice, Quot.sound]` |
| `token-bucket` | 1 | 0.48s* | 1 | 0.95s | `[propext, Classical.choice, Quot.sound]` |
| `suite-45` (arithmetic, ranges, bitwise, rate limiting, slices/loops) | 45 | **0.94s** | **46** | **1.70s** | 0 forbidden tokens; standard axioms only |
| **Total** | **50+** | — | **57** | **2.81s warm `lake build`** (3,690 jobs) | **0 `sorry` / 0 custom axioms** |

\* Initial extraction of `token-bucket` emitted `axiom core.num.U64.saturating_mul`. Replaced with `checked_mul` + `match` to eliminate the axiom.
Note: Lean also caught a real spec bug in `quota_consume_spec` (`used > limit` with `cost == 0` returns `Some(used)` where `used ≤ limit` is false; tightened to `used' ≤ max limit used`).

- **`sorrynot extract spike/checked-average`:** **0.68s**
- **`sorrynot extract spike/suite-45`:** **0.94s** (519 lines of pure Lean 4, 0 axioms)
- **`sorrynot check --json` (with real `lake build`):** **1.10s–1.95s**

## 2. TypeScript / JavaScript live proof (`model-proven`)

| Target | Proof module | Lean kernel time | Differential tests | Level |
|---|---|---:|---|---|
| `checkmate/benchmarks/stats.mjs::computeMedian` | `benchmarks/real-projects/checkmate-stats/CheckmateMedian.lean` | **0.64s** (4 theorems, 0 `sorry`, standard axioms only) | **10,000 / 10,000** + 5 edge cases in **75.9 ms** (`diff-test.mjs`) | **`model-proven`** |

`model-proven` means Lean checked theorems about a hand-written model (`computeMedian2` over `Int`, exact `2 * median` without floats) and differential property tests confirmed agreement with the real JS function. It is strictly weaker than `proven` (no automated extraction from JS/TS).

## 3. Live project scan benchmarks (`sorrynot scan`)

`sorrynot scan` supports both Rust (`RustAdapter`) and TypeScript/JavaScript (`TypeScriptAdapter`). It is a fast syntactic per-function classifier (not yet transitive call-graph purity analysis).

| Project | Crate / path | Language | Functions | Pure-syntactic | Impure | Notes |
|---|---|---|---:|---:|---:|---|
| **anarc** | `crates/` (`anarc-agent-client`, `anarc-telemetry`) | Rust | 124 | 99 (79.8%) | 25 | Flags `std::process`, `std::env`, `std::thread`, `std::fs`, `std::io`, `f32`, `Mutex`, `println!`/`eprintln!`. |
| **anarc** | `cloudflare/` | TS/JS | 167 | 80 (47.9%) | 87 | Flags `async` route handlers, `Date.now`, `console.*`. |
| **threadloom** | `crates/distaff` | Rust | 22 | 10 (45.5%) | 12 | CLI/build tooling |
| **threadloom** | `crates/threadloom-core` | Rust | 57 | 51 (89.5%) | 6 | Depends on `serde`, `serde_json`, `wasm-bindgen`, `web-sys` |
| **threadloom** | `crates/threadloom-scheduler` | Rust | 7 | 5 (71.4%) | 2 | Depends on `threadloom-core`, `loom` |
| **threadloom** | `crates/threadloom-dom` | Rust | 20 | 20 (100.0%) | 0 | Depends on `wasm-bindgen`, `js-sys`, `reqwasm`, `web-sys` |
| **threadloom** | `crates/threadloom-server` | Rust | 12 | 8 (66.7%) | 4 | Server I/O |
| **threadloom** | `crates/threadloom-mcp` | Rust | 10 | 6 (60.0%) | 4 | MCP bridge |
| **threadloom** | `crates/threadloom-ui` | Rust | 96 | 95 (99.0%) | 1 | UI layer |
| **threadloom** | `crates/threadloom` | Rust | 6 | 6 (100.0%) | 0 | Top-level crate |
| **threadloom total** | 8 crates | Rust | **230** | **201 (87.4%)** | **29** | |
| **checkmate** | `rover-001/checkmate` (whole repo) | TS/JS | **169** | **146 (86.4%)** | **23** | `computeMedian` verified as `model-proven` above. |

**Total scanned across live repos: 690 functions** (354 Rust, 336 TS/JS).

## 4. Real-world Rust extraction attempts (raw failures included)

| Target | Result | Time | Exact failure / finding |
|---|---|---:|---|
| `anarc/crates/anarc-telemetry` (whole crate, w/ `reqwest` + `rustls` + `uuid` + `serde_json`) | **FAIL (OOM)** | 71.65s | Charon succeeded; `aeneas -backend lean` hit `SIGKILL` (signal 9). Whole crates with heavy I/O deps cannot be extracted as-is — pure logic must be isolated first. |
| `anarc` verbatim `png_dimensions` (8 lines, `benchmarks/real-projects/anarc-png-dimensions/`) | **FAIL (Aeneas)** | 0.58s | `[Error] Could not match the contexts` (`interp/Interp.ml:684`) on `bool::then_some`. Partial output also emitted 4 unmodeled stdlib axioms: `core.bool.Bool.then_some`, `core.option.Option.Insts.CoreOpsTry_traitTry.branch`, `core.result.Result.ok`, `core.slice.Slice.starts_with`. |

## 5. Known gaps exposed by testing on live repos

1. **`sorrynot scan` is syntactic, not transitive** — wrapper functions that call I/O helpers show up as `pure`.
2. **Whole-crate Aeneas extraction hits OOM / external-crate limits** — `anarc-telemetry` OOM'd Aeneas at 71.65s; `threadloom-*` crates pull in `wasm-bindgen`/`web-sys`/`serde_json`.
3. **Idiomatic stdlib sugar triggers Aeneas axioms or errors** — verbatim `anarc` `png_dimensions` hit `interp/Interp.ml:684` on `bool::then_some` and emitted 4 axioms.
4. **No `sorrynot lock` subcommand yet** — updating `sorrynot.lock` after human approval currently requires computing the normalized theorem hash manually.
5. **TS/JS is `model-proven`, not `proven`** — no automated extraction from JS/TS to Lean; proofs depend on hand-written models plus differential tests.
