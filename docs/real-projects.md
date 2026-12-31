# Real-World Projects Evaluation (Phase 4 Template)

Template for evaluating `sorrynot` on functions taken from real-world Rust codebases. The goal is to record honestly what extracts cleanly to `proven`, what falls back to `model-proven`, and what stays `tested`.

## Candidate Targets

| Project / Domain | Target Function(s) | Why It Matters | Expected Level | Blockers / Notes |
| --- | --- | --- | --- | --- |
| Load balancer backend selection | Weighted round-robin index selection, least-connections tie-break | Off-by-one or overflow bugs route traffic out of bounds or starve healthy backends | `proven` | Keep slice lookup pure; isolate atomics/metrics outside the helper |
| Stella (chess engine) | Square coordinate bounds, knight move offset filter, sliding ray step bounds | Board-edge wrap-around bugs produce illegal moves that unit tests can miss | `proven` | Fixed-size arrays and bitboards should be tested early with Aeneas |
| Codecs & parsers | Length-prefixed frame header, hex nibble decoder, ASCII decimal `u64` accumulator, UTF-8 continuation classifier | Parser panics and silent integer wraps are high-impact security/reliability defects | `proven` | Check slice slicing and `Result`/`Option` error paths in LLBC |
| Scheduler / protocol helpers | Priority bucket index, RFC-style modular sequence comparison, consistent hash ring lookup | Wrap-around arithmetic is notoriously easy to get wrong under edge inputs | `proven` | Ensure modular arithmetic avoids unsupported intrinsics |

## Per-Function Extraction Log Template

Copy this block for each evaluated function:

```markdown
### `<crate>::<module>::<function>`

- **Source commit**: `<sha>`
- **Extraction command**: `charon cargo ... && aeneas -backend lean ...`
- **Outcome**: `proven` | `model-proven` | `tested`
- **What extracted cleanly**: ...
- **What failed to extract (if any)**:
  - Unsupported Rust feature / trait / intrinsic: ...
  - Required refactor (pure helper extraction): ...
- **Theorem(s) proved**: ...
- **Time**: extraction `<Xs>`, proof `<Xm>`, warm `sorrynot check` `<Xs>`
- **Bugs or edge cases discovered**: ...
```

## Summary Metrics to Record

- Total functions attempted
- Fraction reaching `proven` without refactor
- Fraction reaching `proven` after extracting a pure helper
- Fraction remaining `model-proven` or `tested` (with categorized root causes)
- Real bugs found during proof attempts
