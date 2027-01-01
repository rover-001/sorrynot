# Real-World Benchmarks & Honest Results

Measured on **2026-12-31 – 2027-01-01** on Linux x86_64 with the pinned toolchain (`toolchain.lock`: Rust `nightly-2026-11-25`, Charon `nightly-2026.12.15`, Aeneas `nightly-2026.12.31-f06cd91`, Lean `v4.38.0-rc2`).

No synthetic pass rates. These are raw measurements from live repositories.

## 1. Pure Rust verification suite — **51+ functions, 59 theorems `proven`**

Extracted via Charon + Aeneas and verified with `leanprover/lean4:v4.38.0-rc2` (`spike/lean-proofs/`): **0 `sorry`, 0 `admit`, 0 `axiom`, 0 `native_decide`**, standard axioms only (`[propext, Classical.choice, Quot.sound]`).

| Crate | Functions | Extraction time | Theorems proven | Check time | Axioms |
|---|---:|---:|---:|---:|---|
| `checked-average` | 1 | 0.36s | 1 | 0.96s | `[propext, Classical.choice, Quot.sound]` |
| `binary-search` | 1 | 0.66s | 2 | 1.80s | `[propext, Classical.choice, Quot.sound]` |
| `varint` | 2 | 0.68s | 3 | 1.20s | `[propext, Classical.choice, Quot.sound]` |
| `ring-buffer` | 1 (4 ops) | 0.41s | 4 | 1.30s | `[propext, Classical.choice, Quot.sound]` |
| `token-bucket` | 1 | 0.48s* | 1 | 0.95s | `[propext, Classical.choice, Quot.sound]` |
| `suite-45` (arithmetic, ranges, bitwise, rate limiting, slices/loops) | 45 | **0.94s** | **46** | **1.70s** | 0 forbidden tokens; standard axioms only |
| `anarc-png-dimensions-pure` (isolated real-world parser) | 1 | <1.0s | **2** | **1.15s** warm `lake build` | `[propext, Classical.choice, Quot.sound]` |
| **Total** | **51+** | — | **59** | **1.15s–2.81s warm `lake build`** (3,658–3,690 jobs) | **0 `sorry` / 0 custom axioms** |

\* Initial extraction of `token-bucket` emitted `axiom core.num.U64.saturating_mul`. Replaced with `checked_mul` + `match` to eliminate the axiom.
Note: Lean also caught a real spec bug in `quota_consume_spec` (`used > limit` with `cost == 0` returns `Some(used)` where `used ≤ limit` is false; tightened to `used' ≤ max limit used`).

- **`sorrynot lock` + `sorrynot check --lean-dir spike/lean-proofs` on `anarc-png-dimensions-pure`:** `[PASS] proven`, warm `lake build` in **1.15s**, live `#print axioms` verified `[propext, Classical.choice, Quot.sound]`.
- **`sorrynot demo`:** invokes the real Lean 4 kernel (`exit=0, axioms=[]` on valid proof; `axioms=["sorryAx"]` and `[FAIL]` on planted `sorry`).

## 2. TypeScript / JavaScript live proof (`model-proven`)

| Target | Proof module | Lean kernel time | Differential tests | Level |
|---|---|---:|---|---|
| `checkmate/benchmarks/stats.mjs::computeMedian` | `benchmarks/real-projects/checkmate-stats/CheckmateMedian.lean` | **0.64s** (4 theorems, 0 `sorry`, standard axioms only) | **10,000 / 10,000** + 5 edge cases in **75.9 ms** (`diff-test.mjs`) | **`model-proven`** |

`model-proven` means Lean checked theorems about a hand-written model (`computeMedian2` over `Int`, exact `2 * median` without floats) and differential property tests confirmed agreement with the real JS function. It is strictly weaker than `proven` (no automated extraction from JS/TS).

## 3. Live project scan benchmarks (`sorrynot scan`) — transitive purity

`sorrynot scan` now performs **fixed-point transitive call-graph purity propagation** across both `RustAdapter` and `TypeScriptAdapter`, eliminating false positives on thin wrappers that call impure helpers (e.g., `anarc` `resolve` → `resolve_socket` → `std::env`).

### Before vs After (syntactic → transitive)

| Project | Language | Functions | Old syntactic pure | **New transitive pure** | Hidden impure wrappers caught |
|---|---|---:|---:|---:|---:|
| `anarc/crates` | Rust | 124 | 99 (79.8%) | **66 (53.2%)** | **33** |
| `threadloom/crates` | Rust | 246 (was 230) | 201 (87.4%) | **81 (32.9%)** | **~120+** |
| `anarc/cloudflare` | TS/JS | 167 | 80 (47.9%) | **80 (47.9%)** | 0 (`async` already flagged) |
| `checkmate` | TS/JS | 169 | 146 (86.4%) | **146 (86.4%)** | 0 |

### Full live sweep across 9 repositories (**1,774 functions**)

| Project | Language | Total | Pure (transitive) | Impure | Pure % |
|---|---|---:|---:|---:|---:|
| `anarc/crates` | Rust | 124 | 66 | 58 | 53.2% |
| `anarc/cloudflare` | TS/JS | 167 | 80 | 87 | 47.9% |
| `threadloom/crates` | Rust | 246 | 81 | 165 | 32.9% |
| `checkmate` | TS/JS | 169 | 146 | 23 | 86.4% |
| `stella` | Rust | 499 | 268 | 231 | 53.7% |
| `heald` | Rust | 196 | 82 | 114 | 41.8% |
| `mapple` | Rust | 249 | 89 | 160 | 35.7% |
| `slopes` | Rust | 62 | 28 | 34 | 45.2% |
| `watcher` | TS/JS | 8 | 3 | 5 | 37.5% |
| `sorrynot/crates` (dogfood) | Rust | 54 | 27 | 27 | 50.0% |
| **Total** | **10 targets / 9 repos** | **1,774** | **870** | **904** | **49.0%** |

- **Rust total:** 1,430 functions, **641 pure (44.8%)**
- **TS/JS total:** 344 functions, **229 pure (66.6%)**

*Caveat:* transitive propagation is name-based rather than type-resolved, so common method names (`new`, `len`, `path`) can occasionally over-taint unrelated pure methods in large multi-crate workspaces.

## 4. Real-world Rust extraction attempts (raw failures + isolated success)

| Target | Result | Time | Exact finding |
|---|---|---:|---|
| `anarc/crates/anarc-telemetry` (whole crate, w/ `reqwest` + `rustls` + `uuid` + `serde_json`) | **FAIL (OOM)** | 71.65s | Charon succeeded; `aeneas -backend lean` hit `SIGKILL` (signal 9). |
| `anarc/crates/anarc-agent-client` (whole crate) | **TIMEOUT** | >20s | Exceeded 20s extraction budget due to external dependency graph. |
| `slopes` (whole crate) | **TIMEOUT** | >20s | Exceeded 20s extraction budget. |
| `sorrynot/crates/sorrynot-core` (whole crate) | **TIMEOUT** | >20s | Exceeded 20s extraction budget (`serde`, `toml`, `sha2`). |
| `anarc` verbatim `png_dimensions` (8 lines, `benchmarks/real-projects/anarc-png-dimensions/`) | **FAIL (Aeneas)** | 0.58s | `[Error] Could not match the contexts` (`interp/Interp.ml:684`) on `bool::then_some`. Partial output also emitted 4 unmodeled stdlib axioms: `core.bool.Bool.then_some`, `core.option.Option.Insts.CoreOpsTry_traitTry.branch`, `core.result.Result.ok`, `core.slice.Slice.starts_with`. |
| `anarc-png-dimensions-pure` (isolated rewrite, `benchmarks/real-projects/anarc-png-dimensions-pure/`) | **PASS (`proven`)** | **1.15s** warm build | Rewrote `starts_with` / `?` / `then_some` into explicit indexing & branches. **0 axioms, 2 theorems proven** (`png_dimensions_short_none`, `png_dimensions_spec`). |

## 5. Key takeaways

1. **Transitive scanning matters:** syntactic per-function scanning overestimated purity on `threadloom` (87.4% → 32.9%) and `anarc/crates` (79.8% → 53.2%).
2. **Isolate pure cores before extraction:** every whole crate with external dependencies timed out (>20s) or OOM'd (71.65s), while isolated pure modules extract in **<1s**.
3. **Idiomatic stdlib sugar can trigger Aeneas limits:** rewriting `png_dimensions` without `bool::then_some` / `?` turned a hard Aeneas failure into a kernel-checked **`proven`** theorem with zero custom axioms.
4. **TS/JS is `model-proven`, not `proven`:** no automated extraction from JS/TS to Lean; proofs depend on hand-written models plus differential tests.
