import «Anarc-png-dimensions-pure»

open Aeneas Aeneas.Std Result

namespace Spike.PngDimensions

open _root_.anarc_png_dimensions_pure

/-- Slices shorter than 24 bytes are rejected without panicking. -/
theorem png_dimensions_short_none (png : Slice Std.U8) (hlen : png.val.length < 24) :
    png_dimensions png = ok none := by
  unfold png_dimensions
  have h : Slice.len png < 24#usize := by
    simp only [Slice.len]
    scalar_tac
  simp [h]

/-- `png_dimensions` is total (never panics) and any returned dimensions are strictly positive
    and come from a slice of length at least 24. -/
theorem png_dimensions_spec (png : Slice Std.U8) :
    png_dimensions png ⦃ res =>
      ∀ w h, res = some (w, h) →
        png.val.length ≥ 24 ∧ w.val > 0 ∧ h.val > 0 ⦄ := by
  unfold png_dimensions
  by_cases hlen : Slice.len png < 24#usize
  · simp [hlen]
  · simp only [hlen, ↓reduceIte]
    have hge : 24 ≤ png.val.length := by
      simp only [Slice.len] at hlen
      scalar_tac
    have step_byte : ∀ (i : Std.Usize) (b : Std.U8) (k : Result (Option (Std.U32 × Std.U32))),
        i.val < png.val.length →
        k ⦃ res => ∀ w h, res = some (w, h) → png.val.length ≥ 24 ∧ w.val > 0 ∧ h.val > 0 ⦄ →
        (do let x ← Slice.index_usize png i; if x != b then ok none else k) ⦃ res =>
          ∀ w h, res = some (w, h) → png.val.length ≥ 24 ∧ w.val > 0 ∧ h.val > 0 ⦄ := by
      intro i b k hi hk
      step as ⟨x, _⟩
      split
      · simp
      · exact hk
    have step_read : ∀ (i : Std.Usize) (k : Std.U8 → Result (Option (Std.U32 × Std.U32))),
        i.val < png.val.length →
        (∀ x, k x ⦃ res => ∀ w h, res = some (w, h) → png.val.length ≥ 24 ∧ w.val > 0 ∧ h.val > 0 ⦄) →
        (do let x ← Slice.index_usize png i; k x) ⦃ res =>
          ∀ w h, res = some (w, h) → png.val.length ≥ 24 ∧ w.val > 0 ∧ h.val > 0 ⦄ := by
      intro i k hi hk
      step as ⟨x, _⟩
      exact hk x
    repeat apply step_byte _ _ _ (by scalar_tac)
    repeat (apply step_read _ _ (by scalar_tac); intro _)
    step as ⟨width, _⟩
    repeat (apply step_read _ _ (by scalar_tac); intro _)
    step as ⟨height, _⟩
    split
    · split
      · simp
        exact ⟨hge, by scalar_tac, by scalar_tac⟩
      · simp
    · simp

end Spike.PngDimensions
