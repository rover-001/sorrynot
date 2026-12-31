# Changelog

## Unreleased

### Phase 0 — Feasibility spike
- Initialize repository and pin Aeneas, Charon, Lean, and Rust nightly versions in `toolchain.lock`.
- Add and test all 5 spike crates (`checked-average`, `binary-search`, `varint`, `ring-buffer`, `token-bucket`).
- Extract all 5 crates cleanly with Charon + Aeneas (each under 0.7s).
- Discover and document that `u64::saturating_mul` is unmodeled in Aeneas stdlib (emits an `axiom`); replace with `checked_mul` + `match` for an axiom-free model.
- Write `docs/spike.md` with extraction timings, Lean 4 proof timings, and findings.
- Prove all 5 spike crates in Lean 4 `v4.38.0-rc2` (`spike/lean-proofs/`) with zero `sorry` and only `[propext, Classical.choice, Quot.sound]` (5/5 pass, warm `lake build` in 2.93s).

### Phase 1 — CLI & anti-cheat gate
- Add 8-crate Rust workspace (`sorrynot-lang`, `sorrynot-core`, `sorrynot-extract`, `sorrynot-lean`, `sorrynot-gate`, `sorrynot-bench`, `sorrynot-build`, `sorrynot-cli`).
- Implement `init`, `extract`, `check --json`, `report`, `scan`, `doctor`, `guide`, `demo`, `bench`, and `build-dist`.
- Implement all 8 gate checks with unit/integration tests rejecting `sorry`, `native_decide`, new `axiom`, edited theorems, stale models, unwitnessed preconditions, missing theorems, and inflated status levels.

### Phase 2 — Agent skill, rules & plugin
- Add `rules/sorrynot.md` (1,709 bytes, strictly < 2 KB), `skills/sorrynot/`, `skills/sorrynot-review/`, `commands/`, `hooks/hooks.json`, `.claude-plugin/plugin.json`, `llms.txt`, `LICENSE`, and `CONTRIBUTING.md`.

### Phase 3–5 — Examples, benchmarks, docs, Docker & CI
- Add `examples/rust-binary-search/` (`working` and `buggy` with failing regression tests).
- Add `benchmarks/` (48-task manifest, 4-task pilot, frozen targets).
- Add `docs/` guides (`verify-rust-with-lean.md`, `stop-agents-using-sorry.md`, `language-levels.md`, `real-projects.md`).
- Add multi-stage `Dockerfile`, executable `install.sh`, and `.github/workflows/ci.yml`.
