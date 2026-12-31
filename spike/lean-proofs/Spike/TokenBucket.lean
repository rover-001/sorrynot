import «Token-bucket»

open Aeneas Aeneas.Std Result

namespace spike.token_bucket

open _root_.token_bucket

/-- Refill invariant: tokens never exceed capacity, `last_ts` is monotonic,
    and `refill` never panics. -/
theorem refill_spec (tb : TokenBucket) (now : Std.U64)
    (hcap : tb.tokens.val ≤ tb.capacity.val) :
    TokenBucket.refill tb now ⦃ tb' =>
      tb'.tokens.val ≤ tb.capacity.val ∧
      tb'.capacity = tb.capacity ∧
      tb'.rate_per_sec = tb.rate_per_sec ∧
      tb'.last_ts.val ≥ tb.last_ts.val ⦄ := by
  unfold TokenBucket.refill
  split
  · simp [hcap]
  · step as ⟨elapsed, hel⟩
    cases hcm : U64.checked_mul elapsed tb.rate_per_sec
    · simp [lift]
      split
      · simp; scalar_tac
      · simp; scalar_tac
    · simp [lift]
      split
      · simp; scalar_tac
      · simp; scalar_tac

/-- Witness example demonstrating `refill_spec`'s precondition is satisfiable. -/
example : (TokenBucket.new 10#u64 2#u64 100#u64 =
    ok { tokens := 10#u64, capacity := 10#u64, rate_per_sec := 2#u64, last_ts := 100#u64 }) := by
  rfl

#print axioms refill_spec

end spike.token_bucket
