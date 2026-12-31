---
description: Run the sorrynot anti-cheat gate and report verification status
argument-hint: [--changed] [target]
---

Run `sorrynot check --json $ARGUMENTS` and summarize:

1. Overall verdict (pass/fail) and verification level (`proven`, `model-proven`, or `tested`).
2. Status of each of the 8 gate checks: fresh extraction, build, axiom audit, spec lock, vacuity, status level, coverage, and mutation.
3. For any failing or timed-out check, explain the root cause (code bug, spec bug, or tool limit) and the next concrete fix.

Do not report `proven` if any check failed, was skipped, or timed out. Never modify `sorrynot.lock`.
