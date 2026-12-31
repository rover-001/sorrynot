# Lean 4 Proof Patterns for Aeneas Models

Aeneas generates pure Lean 4 functions returning `Result α` (`ok v` | `fail e` | `div`). Every theorem must prove termination and panic-freedom (`ok`), not just partial correctness.

## 1. Unfolding Aeneas `Result` Programs

Typical generated code uses `do`-notation over `Result`, e.g.:
```lean
def checked_average (a : Std.U64) (b : Std.U64) : Result Std.U64 := do
  if a <= b
  then let i ← b - a
       let i1 ← i / 2#u64
       a + i1
  else let i ← a - b
       let i1 ← i / 2#u64
       b + i1
```

Strategy:
- Unfold the function definition and use `simp` / `split` (or Aeneas `progress` / `step` tactics) to discharge each `let x ← ...` step.
- Discharge scalar arithmetic bounds with `scalar_tac` or `omega` on `.val`.
- Explicitly conclude with `∃ out, fn args = ok out ∧ Postcondition args out`.

## 2. `UScalar` Arithmetic (`+`, `-`, `/`, `<=`)

- `a ≤ b` implies `b - a` cannot underflow.
- `i / 2#u64` cannot divide by zero or overflow.
- Convert goals to `Nat` using `a.val`, `b.val`, `U64.max` when `omega` is more direct than `scalar_tac`.
- Remember: `ok x = ok y` reduces by `simp`, and `a + i1` reduces to `ok (U64.ofNat ...)` once the overflow side-condition is proven.

## 3. Modeled Overflow-Safe Operations

- `lift (U64.checked_mul elapsed rate)`:
  Case-split on the returned `Option Std.U64`:
  - `none` → branch produces `core.num.U64.MAX` (overflow case).
  - `some v` → `v.val = elapsed.val * rate.val` and `v.val ≤ U64.max`.
- `lift (core.num.U64.saturating_add self.tokens added)`:
  Its `.val` equals `min (self.tokens.val + added.val) U64.max`.
- Avoid `u64::saturating_mul` in Rust; use `checked_mul` + `match` instead (see `aeneas-subset.md`).

## 4. Loops (`@[rust_loop]` / `loop`)

Aeneas extracts loops into a body (`foo_loop.body`) returning `ControlFlow State Out` and a wrapper calling `loop`.
```lean
loop (fun (lo1, hi1) => binary_search_loop.body arr target lo1 hi1) (lo, hi)
```
Strategy:
- Prove a loop invariant `Inv (lo, hi)` and a strictly decreasing `Nat` termination measure `hi.val - lo.val` (for `binary_search`, `mid` lies in `[lo, hi)`, so both `hi - (mid + 1)` and `mid - lo` are strictly smaller).
- Use `loop.spec` / induction on the measure `n = hi.val - lo.val` rather than unfolding `loop` blindly.
- Separate the single-step lemma (`foo_loop.body`) from the full loop lemma (`foo_loop`).

## 5. `Slice` and `Array`

- `Slice.len arr` returns `Std.Usize` with `arr.val.length = (Slice.len arr).val`.
- `Slice.index_usize arr idx` succeeds (`ok arr.val[idx.val]`) when `idx.val < arr.val.length`.
- Always prove `lo < hi` and `mid = lo + (hi - lo) / 2` implies `mid < hi ≤ arr.len`, eliminating out-of-bounds panics before reasoning about element values.

## 6. Vacuity Witnesses

Every theorem with preconditions `Pre x` needs a concrete witness proving `∃ x, Pre x` is inhabited:
```lean
example : ∃ (a b : Std.U64), a ≤ b :=
  ⟨0#u64, 1#u64, by decide⟩
```
For structs, construct a concrete instance with valid fields (e.g., `tokens ≤ capacity`, `capacity > 0`) and prove the precondition holds by `simp` / `decide` / `omega`.
