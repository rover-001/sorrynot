import «Checked-average»

open Aeneas Aeneas.Std Result

namespace spike.checked_average

/-- For all `u64` inputs `a, b`, `checked_average a b` never panics and
    equals `floor((a + b) / 2)` in exact natural-number arithmetic. -/
theorem checked_average_spec (a b : Std.U64) :
    checked_average.checked_average a b ⦃ r => r.val = (a.val + b.val) / 2 ⦄ := by
  unfold checked_average.checked_average
  split
  · step as ⟨i, hi⟩
    step as ⟨i1, hi1⟩
    step as ⟨r, hr⟩
    scalar_tac
  · step as ⟨i, hi⟩
    step as ⟨i1, hi1⟩
    step as ⟨r, hr⟩
    scalar_tac

#print axioms checked_average_spec

end spike.checked_average
