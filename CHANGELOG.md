# Changelog

## v0.2.0 — 2027-01-01

### Added
- **SVG logo & hero banner** (`docs/assets/logo.svg`, `docs/assets/banner.svg`) embedded in `README.md`.
- **`sorrynot lock`** subcommand to compute and write normalized theorem, precondition, source, and model SHA-256 hashes to `sorrynot.lock`.
- **Live `#print axioms` verification** inside `sorrynot-lean` (`run_lean_stdin`, `run_print_axioms`) and `sorrynot-gate`, with automatic enclosing `namespace` qualification.
- **Model mutation testing (`sorrynot check --mutate`)** via `generate_lean_mutants`, flipping arithmetic/comparison/boolean operators and verifying the Lean 4 kernel rejects every mutant.
- **Truthful `status_level` check** that derives verified level from actual executed checks instead of defaulting to `Proven`.
- **Explicit `--no-extract` flag** on `sorrynot check`.
- **Live Lean 4 kernel `sorrynot demo`** when `lake` is installed (reports `axioms=[]` on valid proof and catches `sorryAx` on planted `sorry`).
- **Transitive call-graph purity analysis** in `sorrynot scan` for both `RustAdapter` and `TypeScriptAdapter`.
- **Isolated real-world proof (`anarc-png-dimensions-pure`)**: rewrote `anarc`'s `png_dimensions` without `then_some`/`?`/`starts_with`, extracted with 0 unmodeled axioms, and proved `png_dimensions_short_none` + `png_dimensions_spec` in Lean 4 (warm `lake build` 1.15s, standard axioms only).
- **GitHub Actions CI & GHCR Docker workflows** (`.github/workflows/ci.yml`, `.github/workflows/docker.yml`).

### Fixed
- Canonicalized `--dest` in `sorrynot extract` so relative output paths work when Charon runs inside `crate_dir`.

### Benchmarks
- Expanded live `sorrynot scan` sweep to **9 repositories / 1,774 functions** (`anarc`, `threadloom`, `checkmate`, `stella`, `heald`, `mapple`, `slopes`, `watcher`, `sorrynot/crates`): **870 pure (49.0%)**.
- Total verified Rust theorems: **59 across 51+ functions**, 0 `sorry`, 0 custom axioms.

## v0.1.0 — 2026-12-31

### Phase 0 — Feasibility spike & `suite-45`
- Pinned Aeneas, Charon, Lean (`v4.38.0-rc2`), and Rust nightly (`nightly-2026-11-25`) in `toolchain.lock`.
- Proved all 5 Phase 0 spike crates (`checked-average`, `binary-search`, `varint`, `ring-buffer`, `token-bucket`) plus `suite-45` (50+ functions, 57 theorems, warm `lake build` in 2.81s, 0 custom axioms).
- Logged `docs/spike.md` and `docs/benchmarks.md` (including raw OOM and Aeneas failure logs).

### Phase 1 — CLI & anti-cheat gate
- 8-crate Rust workspace (`sorrynot-lang`, `sorrynot-core`, `sorrynot-extract`, `sorrynot-lean`, `sorrynot-gate`, `sorrynot-bench`, `sorrynot-build`, `sorrynot-cli`).
- Cheat-rejection test suite covering `sorry`, `native_decide`, new `axiom`, edited theorem, stale model, unwitnessed precondition, missing theorem, and inflated status level.

### Phase 2 — Agent skill, rules & plugin
- `rules/sorrynot.md` (1,709 bytes, strictly < 2 KB), `skills/sorrynot/`, `skills/sorrynot-review/`, `commands/`, `hooks/hooks.json`, `.claude-plugin/plugin.json`, `llms.txt`, `LICENSE`, and `CONTRIBUTING.md`.
- TypeScript/JavaScript `TypeScriptAdapter` and `model-proven` verification for `checkmate/benchmarks/stats.mjs::computeMedian` (0.64s Lean + 10,000/10,000 diff tests in 75.9 ms).

### Phase 3–5 — Examples, manifests & docs
- `examples/rust-binary-search/` (`working` and `buggy`), `benchmarks/` (48-task manifest, frozen targets), `docs/` guides, multi-stage `Dockerfile`, and `install.sh`.
