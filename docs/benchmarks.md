# Real-World Benchmarks & Honest Results

Measured on **2026-12-31** on Linux x86_64 with the pinned toolchain (`toolchain.lock`: Rust `nightly-2026-11-25`, Charon `nightly-2026.12.15`, Aeneas `nightly-2026.12.31-f06cd91`, Lean `v4.38.0-rc2`).

No synthetic pass rates. These are raw measurements from live repositories.

## 1. Phase 0 pure Rust spikes (verified end to end)

| Spike | Extraction time (Aeneas) | Theorems proven | Proof check time | Axioms |
|---|---:|---:|---:|---|
| `checked-average` | 0.36s | 1 | 0.96s | `[propext, Classical.choice, Quot.sound]` |
| `binary-search` | 0.66s | 2 | 1.80s | `[propext, Classical.choice, Quot.sound]` |
| `varint` | 0.68s | 3 | 1.20s | `[propext, Classical.choice, Quot.sound]` |
| `ring-buffer` | 0.41s | 4 | 1.30s | `[propext, Classical.choice, Quot.sound]` |
| `token-bucket` | 0.48s* | 1 | 0.95s | `[propext, Classical.choice, Quot.sound]` |

\* Initial extraction of `token-bucket` emitted `axiom core.num.U64.saturating_mul`. Replaced with `checked_mul` + `match` to eliminate the axiom.

- **Full warm `lake build` (`spike/lean-proofs/`):** **2.93s** (3,684 jobs)
- **`sorrynot extract spike/checked-average`:** **0.68s**
- **`sorrynot check --json` (with real `lake build`):** **1.10s–1.95s**

## 2. Live project scan benchmarks

`sorrynot scan` is a fast syntactic per-function classifier (not yet transitive call-graph purity analysis).

| Project | Crate / path | Language | `pub fn`s | Pure-syntactic | Impure | Notes |
|---|---|---|---:|---:|---:|---|
| **anarc** | `crates/` (`anarc-agent-client`, `anarc-telemetry`) | Rust | 124 | 99 (79.8%) | 25 | Flags `std::process`, `std::env`, `std::thread`, `std::fs`, `std::io`, `f32`, `Mutex`, `println!`/`eprintln!`. Thin wrappers like `run_mcp_loop` are false positives until transitive call-graph analysis is added. |
| **threadloom** | `crates/distaff` | Rust | 22 | 10 (45.5%) | 12 | CLI/build tooling |
| **threadloom** | `crates/threadloom-core` | Rust | 57 | 51 (89.5%) | 6 | Depends on `serde`, `serde_json`, `wasm-bindgen`, `web-sys` |
| **threadloom** | `crates/threadloom-scheduler` | Rust | 7 | 5 (71.4%) | 2 | Depends on `threadloom-core`, `loom` |
| **threadloom** | `crates/threadloom-dom` | Rust | 20 | 20 (100.0%) | 0 | Depends on `wasm-bindgen`, `js-sys`, `reqwasm`, `web-sys` |
| **threadloom** | `crates/threadloom-server` | Rust | 12 | 8 (66.7%) | 4 | Server I/O |
| **threadloom** | `crates/threadloom-mcp` | Rust | 10 | 6 (60.0%) | 4 | MCP bridge |
| **threadloom** | `crates/threadloom-ui` | Rust | 96 | 95 (99.0%) | 1 | UI layer |
| **threadloom** | `crates/threadloom` | Rust | 6 | 6 (100.0%) | 0 | Top-level crate |
| **threadloom total** | 8 crates | Rust | **230** | **201 (87.4%)** | **29** | |
| **checkmate** | `rover-001/checkmate` | JS/Node | 0 Rust | — | — | Not Rust: `sorrynot` honestly reports `tested` level only (out of Rust v1 scope). |

## 3. Real-world extraction attempts (raw failures included)

| Target | Result | Time | Exact failure / finding |
|---|---|---:|---|
| `anarc/crates/anarc-telemetry` (whole crate, w/ `reqwest` + `rustls` + `uuid` + `serde_json`) | **FAIL (OOM)** | 71.65s | Charon succeeded; `aeneas -backend lean` hit `SIGKILL` (signal 9). Whole crates with heavy I/O deps cannot be extracted as-is — pure logic must be isolated first. |
| `anarc` verbatim `png_dimensions` (8 lines, `benchmarks/real-projects/anarc-png-dimensions/`) | **FAIL (Aeneas)** | 0.58s | `[Error] Could not match the contexts` (`interp/Interp.ml:684`) on `bool::then_some`. Partial output also emitted 4 unmodeled stdlib axioms: `core.bool.Bool.then_some`, `core.option.Option.Insts.CoreOpsTry_traitTry.branch`, `core.result.Result.ok`, `core.slice.Slice.starts_with`. |

## 4. What actually works vs. what still needs work

**Works right now:**
- Full `Rust → Charon → Aeneas → Lean 4 → kernel` pipeline on isolated, pure, safe Rust (5/5 spikes proven, 0 `sorry`, 0 extra axioms).
- `sorrynot extract` (0.68s on `checked-average`).
- `sorrynot check --json` with real `lake build` (1.1s–1.95s warm), axiom audit, spec lock hash check, vacuity check, coverage check, status-level check.
- `sorrynot scan` across large real Rust workspaces (`anarc`, `threadloom`).

**Known gaps exposed by testing on live repos:**
1. **`sorrynot scan` is syntactic, not transitive** — wrapper functions that call I/O helpers show up as `pure`.
2. **Whole-crate Aeneas extraction hits OOM / external-crate limits** — `anarc-telemetry` OOM'd Aeneas at 71.65s; `threadloom-*` crates pull in `wasm-bindgen`/`web-sys`/`serde_json`.
3. **Idiomatic stdlib sugar triggers Aeneas axioms or errors** — verbatim `anarc` `png_dimensions` hit `interp/Interp.ml:684` on `bool::then_some` and emitted 4 axioms.
4. **No `sorrynot lock` subcommand yet** — updating `sorrynot.lock` after human approval currently requires computing the normalized theorem hash manually.
5. **Non-Rust repos (`checkmate`)** — JS/Node is `tested` level only in v1.
