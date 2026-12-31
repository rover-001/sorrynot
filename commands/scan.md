---
description: Scan a Rust crate or directory for pure, provable functions
argument-hint: [path]
---

Run `sorrynot scan $ARGUMENTS` (defaulting to the current directory if omitted) and present:

1. Pure, sequential functions in the supported Aeneas subset (candidates for `proven`).
2. Functions with partial support (closures, iterators, nested loops, complex generics) that should be tested before proving.
3. Out-of-scope functions (`unsafe`, async, concurrency, interior mutability, floats, I/O) and how to isolate their pure core if worth proving.

Do not modify any files during scan.
