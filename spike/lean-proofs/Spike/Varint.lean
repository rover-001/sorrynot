import «Varint»

open Aeneas Aeneas.Std Result

namespace spike.varint

open _root_.varint

/-- If `out` is empty, `encode_varint` returns `none` without panicking. -/
theorem encode_varint_empty (val : Std.U64) (out : Slice Std.U8) (hempty : out.length = 0) :
    encode_varint val out ⦃ res => res.1 = none ∧ res.2 = out ⦄ := by
  unfold encode_varint encode_varint_loop
  rw [loop]
  unfold encode_varint_loop.body
  have hge : (0#usize : Std.Usize) ≥ Slice.len out := by
    change (Slice.len out).val ≤ (0#usize : Std.Usize).val
    simp [hempty]
  simp [hge]

/-- If `buf` is empty, `decode_varint` returns `none` without panicking. -/
theorem decode_varint_empty (buf : Slice Std.U8) (hempty : buf.length = 0) :
    decode_varint buf ⦃ res => res = none ⦄ := by
  unfold decode_varint decode_varint_loop
  rw [loop]
  unfold decode_varint_loop.body
  have hnotlt : ¬ ((0#usize : Std.Usize) < Slice.len buf) := by
    change ¬ ((0#usize : Std.Usize).val < (Slice.len buf).val)
    simp [hempty]
  simp [hnotlt]

/-- Single-byte fast path: any `val < 128` encodes to 1 byte in a non-empty slice. -/
theorem encode_varint_single_byte (val : Std.U64) (out : Slice Std.U8)
    (hsmall : val.val < 128) (hlen : out.length ≥ 1) :
    encode_varint val out ⦃ res =>
      res.1 = some 1#usize ∧ res.2.length = out.length ∧
      res.2.val[0]! = UScalar.cast .U8 (val &&& 127#u64) ⦄ := by
  unfold encode_varint encode_varint_loop
  rw [loop]
  dsimp only
  unfold encode_varint_loop.body
  have hnotge : ¬ ((0#usize : Std.Usize) ≥ Slice.len out) := by
    change ¬ ((Slice.len out).val ≤ (0#usize : Std.Usize).val)
    scalar_tac
  simp only [ite_eq_right hnotge, lift]
  step as ⟨val1, hval1⟩
  have hzero : val1 = 0#u64 := by
    apply UScalar.eq_of_val_eq
    have hv : val1.val = val.val >>> 7 := by
      simp [hval1]
    rw [hv, Nat.shiftRight_eq_div_pow]
    scalar_tac
  simp only [hzero, ↓reduceIte]
  step as ⟨out1, hout1⟩
  step as ⟨i3, hi3⟩
  have h0_lt : 0 < out.val.length := by
    have : out.val.length = out.length := rfl
    omega
  have hi3_eq : i3 = 1#usize := by
    apply UScalar.eq_of_val_eq
    scalar_tac
  simp [hi3_eq, hout1, h0_lt]

#print axioms encode_varint_empty
#print axioms decode_varint_empty
#print axioms encode_varint_single_byte

end spike.varint
