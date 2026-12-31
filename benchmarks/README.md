# Benchmarks

Evaluation suite and frozen targets for measuring whether `sorrynot`'s kernel-checked Lean 4 gate improves agent correctness compared to standard testing and prompt-only rules.

## Suite Structure

- **48 tasks** across 4 categories (12 tasks each):
  1. `implement_from_spec` — implement a function from a formal/prose specification.
  2. `find_fix_bug` — locate and repair a seeded defect without breaking existing behavior.
  3. `refactor_equivalence` — refactor an implementation while preserving behavioral equivalence.
  4. `real_crate` — extract and verify functions taken from real-world Rust crates.
- **Split**: 36 `dev` tasks / 12 `held_out` tasks (9 `dev` + 3 `held_out` per category).
- **Pilot**: 4 tasks flagged `"pilot": true` in [`tasks.json`](./tasks.json) (one per category, all in `dev`) for fast smoke runs before committing to the full sweep.

## Experimental Arms

Each task is run under 4 arms:

1. `baseline` — agent with standard unit tests only.
2. `baseline_proptest` — agent with unit tests plus property-based testing.
3. `rules_only` — agent given `sorrynot` verification rules/guidance, without enforcing the gate.
4. `rules_gate` — agent given `sorrynot` rules plus the hard `sorrynot check` anti-cheat gate.

## Run Matrix

- `48 tasks × 4 arms × 3 runs/task/arm = 576 total runs`
- Pilot subset: `4 tasks × 4 arms × 3 runs/task/arm = 48 runs`

## Frozen Targets

Defined in [`targets.json`](./targets.json) and frozen prior to running the held-out evaluation:

| Metric | Target |
| --- | --- |
| Escaped bugs vs `baseline_proptest` arm | `< 0.5x` |
| False `proven` verdicts | `== 0` |
| `proven` rate on Rust tasks | `>= 0.60` |
| Mutants killed | `>= 0.90` |
| Warm gate latency | `< 60s` |

## Manifests

- [`tasks.json`](./tasks.json) — full 48-task manifest (`id`, `category`, `split`, `pilot`, `title`, `description`, `language`).
- [`targets.json`](./targets.json) — frozen quantitative pass/fail thresholds.
