# Contributing to sorrynot

Thank you for contributing to `sorrynot`.

## Phase Workflow

Work is organized into gated phases. Each phase ends with a pass/fail check before moving on:

1. **Phase 0 (feasibility spike):** Pin Aeneas, Charon, Lean, and Rust nightly in `toolchain.lock`. Prove 5 functions by hand in `spike/` and log extraction limits.
2. **Phase 1 (CLI & gate):** Build `init`, `extract`, `check --json`, and `report`. Add cheat tests (`sorry`, new axiom, edited theorem, stale model, impossible precondition).
3. **Phase 2 (skill):** Agent rules (`rules/sorrynot.md`, kept strictly under 2 KB), skills, references, hooks, and commands.
4. **Phase 3 (benchmarks):** Run the benchmark suite comparing baseline, property-testing, rules-only, and rules + gate.
5. **Phase 4 (real projects):** Verify functions from external Rust codebases and report extraction limits honestly.
6. **Phase 5 (release):** Plugin packaging, `dist/` builds, CI, and documentation with raw results.

## Commit Conventions

Use conventional commits scoped to the component:

- `feat(gate): reject new axioms`
- `feat(extract): pin charon invocation`
- `fix(lean): handle loop body unfolding`
- `docs(skill): document saturating_mul workaround`
- `test(gate): add vacuity witness rejection test`

Keep commits small, real, and tied to a single change. Update `CHANGELOG.md` for user-visible changes.

## Running Tests

Run Rust workspace tests with:

```bash
cargo test --workspace
```

When changing `rules/sorrynot.md`, verify it stays strictly under 2048 bytes:

```bash
wc -c rules/sorrynot.md
```

When changing `hooks/hooks.json` or `.claude-plugin/plugin.json`, validate JSON syntax:

```bash
python3 -m json.tool hooks/hooks.json > /dev/null
python3 -m json.tool .claude-plugin/plugin.json > /dev/null
```

## Rules & Trust

- Do not weaken specs or add `sorry` / `axiom` / `native_decide` to make proofs pass.
- Do not edit generated `.lean` files produced by Aeneas.
- Keep `toolchain.lock` and `rust-toolchain.toml` pinned when testing proof reproducibility.
