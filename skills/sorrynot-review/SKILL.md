---
name: sorrynot-review
description: Adversarially review sorrynot specs, Lean 4 theorem statements, preconditions, and gate reports before accepting a `proven` claim.
---

# sorrynot Adversarial Review

Review a `sorrynot` proof as a skeptic looking for ways an agent could pass checks without proving what the user actually wanted.

## Checklist

1. **Spec fidelity**
   - Does the Lean theorem say the same thing as the plain-English spec?
   - Does it explicitly prove **termination** and **panic-freedom** (`∃ out, fn args = ok out ∧ ...`), not just `∀ out, fn args = ok out → ...`?
   - Are edge cases covered (empty slice, `0`, `u64::MAX`, equal bounds, overflow, `now <= last_ts`)?

2. **Preconditions and vacuity**
   - Were any preconditions added or strengthened compared to the user's request?
   - Could a caller satisfy the preconditions in real life? Is there a concrete witness input?
   - Watch for contradictions (`a < b ∧ b < a`), impossible bounds, or overly narrow domains (e.g., `n = 0`).

3. **Anti-cheat signals**
   - Search proof files and generated files for `sorry`, `admit`, `axiom`, `unsafe`, `native_decide`, `partial def`, `implemented_by`, `extern`.
   - Confirm `#print axioms` output contains only standard Lean axioms (no `sorryAx`, no `Lean.ofReduceBool`, no custom or unmodeled Aeneas axioms).
   - Verify generated `.lean` files were **not** edited after extraction.
   - Verify `sorrynot.lock` was **not** modified by the agent.

4. **Mutation sensitivity**
   - Think of 2–3 plausible bugs in the Rust function (off-by-one `<` vs `<=`, missing saturation, wrong branch, returning constant).
   - Would the theorem statement reject each bug? If not, flag the spec as weak.

5. **Gate and status honesty**
   - Confirm `sorrynot check --json` ran and every check passed (no skipped or timed-out checks).
   - Confirm the reported status matches the actual level (`proven`, `model-proven`, `tested, not proven: <why>`, `bug found: <input>`, `not done: <why>`).

## Output Format

Report:
- **Verdict**: `ACCEPT` | `REJECT` | `NEEDS SPEC CHANGE`
- **Findings**: numbered list with file/line references and severity (`blocker` | `warning` | `note`)
- **Suggested mutants**: concrete Rust edits that the spec should reject
