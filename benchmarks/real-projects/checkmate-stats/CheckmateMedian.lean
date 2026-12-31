-- Hand-written Lean 4 model of `checkmate/benchmarks/stats.mjs::computeMedian`.
-- Uses `2 * median` over `Int` so the spec is exact without floating-point rounding.
-- Verification level: `model-proven` (theorem checked by Lean kernel + differential tests vs JS).

namespace checkmate.stats

/-- Exact integer model of `2 * computeMedian(sorted)`. -/
def computeMedian2 (xs : List Int) : Option Int :=
  match xs with
  | [] => none
  | _ =>
    let n := xs.length
    let mid := n / 2
    if n % 2 = 1 then
      match xs[mid]? with
      | some v => some (2 * v)
      | none => none
    else
      match xs[mid - 1]?, xs[mid]? with
      | some a, some b => some (a + b)
      | _, _ => none

theorem computeMedian2_empty : computeMedian2 [] = none := rfl

theorem computeMedian2_singleton (x : Int) :
    computeMedian2 [x] = some (2 * x) := by
  simp [computeMedian2]

theorem computeMedian2_pair_bounds (a b : Int) (hab : a ≤ b) :
    computeMedian2 [a, b] = some (a + b) ∧ 2 * a ≤ a + b ∧ a + b ≤ 2 * b := by
  refine ⟨by simp [computeMedian2], ?_, ?_⟩ <;> omega

theorem computeMedian2_triple (a b c : Int) :
    computeMedian2 [a, b, c] = some (2 * b) := by
  simp [computeMedian2]

theorem computeMedian2_length_zero_iff (xs : List Int) :
    xs = [] → computeMedian2 xs = none := by
  intro h; subst h; rfl

#print axioms computeMedian2_empty
#print axioms computeMedian2_singleton
#print axioms computeMedian2_pair_bounds
#print axioms computeMedian2_triple

end checkmate.stats
