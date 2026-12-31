import «Binary-search»

open Aeneas Aeneas.Std Result

namespace spike.binary_search

open _root_.binary_search

/-- Soundness and termination of `binary_search_loop`:
    if `lo ≤ hi ≤ arr.len`, the loop terminates without panicking, and
    if it returns `some idx` then `idx < arr.len` and `arr[idx] == target`. -/
theorem binary_search_loop_sound
    (arr : Slice Std.U64) (target : Std.U64) (lo hi : Std.Usize)
    (hbounds : lo.val ≤ hi.val ∧ hi.val ≤ arr.length) :
    binary_search_loop arr target lo hi ⦃ res =>
      ∀ idx, res = some idx → idx.val < arr.length ∧ arr.val[idx.val]! = target ⦄ := by
  unfold binary_search_loop
  have hwf : ∀ (d : Nat) (lo hi : Std.Usize),
      hi.val - lo.val = d →
      lo.val ≤ hi.val ∧ hi.val ≤ arr.length →
      loop (fun x => binary_search_loop.body arr target x.1 x.2) (lo, hi) ⦃ res =>
        ∀ idx, res = some idx → idx.val < arr.length ∧ arr.val[idx.val]! = target ⦄ := by
    intro d
    induction d using Nat.strongRecOn with
    | ind d ih =>
      intro lo hi hd ⟨hle, hhi⟩
      rw [loop]
      dsimp only
      rw [binary_search_loop.body]
      split
      · step as ⟨diff, hdiff⟩
        step as ⟨half, hhalf⟩
        step as ⟨mid, hmid⟩
        step as ⟨val, hval⟩
        split
        · simp
          have hm_lt : mid.val < arr.val.length := by scalar_tac
          exact ⟨by scalar_tac, by simpa [getElem?_pos arr.val mid.val hm_lt, ‹val = target›] using hval.symm⟩
        · split
          · step as ⟨lo1, hlo1⟩
            simp
            simpa using ih (hi.val - lo1.val) (by scalar_tac) lo1 hi rfl ⟨by scalar_tac, hhi⟩
          · simp
            simpa using ih (mid.val - lo.val) (by scalar_tac) lo mid rfl ⟨by scalar_tac, by scalar_tac⟩
      · simp
  exact hwf (hi.val - lo.val) lo hi rfl hbounds

/-- Public soundness theorem for `binary_search`. -/
theorem binary_search_sound (arr : Slice Std.U64) (target : Std.U64) :
    binary_search arr target ⦃ res =>
      ∀ idx, res = some idx → idx.val < arr.length ∧ arr.val[idx.val]! = target ⦄ := by
  unfold binary_search
  exact binary_search_loop_sound arr target 0#usize (Slice.len arr) ⟨Nat.zero_le _, by simp⟩

#print axioms binary_search_sound

end spike.binary_search
