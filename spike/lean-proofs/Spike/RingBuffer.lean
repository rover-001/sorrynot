import «Ring-buffer»

open Aeneas Aeneas.Std Result

namespace spike.ring_buffer

open _root_.ring_buffer

/-- Validity invariant for the fixed-capacity ring buffer. -/
def valid (rb : RingBuffer) : Prop :=
  rb.head.val < CAP.val ∧ rb.len.val ≤ CAP.val

theorem new_valid :
    RingBuffer.new ⦃ rb => valid rb ∧ rb.len.val = 0 ⦄ := by
  unfold RingBuffer.new
  simp [valid, CAP]

theorem push_spec (rb : RingBuffer) (val : Std.U64)
    (hvalid : valid rb) (hnotfull : rb.len.val < CAP.val) :
    RingBuffer.push rb val ⦃ res =>
      res.1 = true ∧ valid res.2 ∧ res.2.len.val = rb.len.val + 1 ∧ res.2.head = rb.head ⦄ := by
  unfold RingBuffer.push
  have hcap : CAP.val = 8 := by simp [CAP]
  have hvalid' := hvalid
  simp only [valid, hcap] at hvalid'
  split
  · scalar_tac
  · split
    · scalar_tac
    · step as ⟨i, hi⟩
      step as ⟨tail, htail⟩
      step as ⟨a, ha⟩
      step as ⟨i1, hi1⟩
      exact show valid { rb with buf := a, len := i1 } ∧ i1.val = rb.len.val + 1 from
        ⟨⟨hvalid.1, by scalar_tac⟩, by scalar_tac⟩

theorem push_full_spec (rb : RingBuffer) (val : Std.U64)
    (hfull : rb.len = CAP) :
    RingBuffer.push rb val ⦃ res => res.1 = false ∧ res.2 = rb ⦄ := by
  unfold RingBuffer.push
  simp [hfull]

theorem pop_spec (rb : RingBuffer)
    (hvalid : valid rb) (hnonempty : rb.len.val > 0) :
    RingBuffer.pop rb ⦃ res =>
      ∃ v, res.1 = some v ∧ valid res.2 ∧ res.2.len.val = rb.len.val - 1 ∧
           v = rb.buf.val[rb.head.val]! ⦄ := by
  unfold RingBuffer.pop
  have hcap : CAP.val = 8 := by simp [CAP]
  have hvalid' := hvalid
  simp only [valid, hcap] at hvalid'
  split
  · scalar_tac
  · split
    · scalar_tac
    · step as ⟨v, hv⟩
      step as ⟨i, hi⟩
      step as ⟨i1, hi1⟩
      step as ⟨i2, hi2⟩
      have hbuf_lt : rb.head.val < rb.buf.val.length := by
        have := rb.buf.property
        scalar_tac
      refine ⟨v, rfl, ⟨by scalar_tac, by scalar_tac⟩, by scalar_tac, ?_⟩
      simp [getElem!_pos rb.buf.val rb.head.val hbuf_lt, hv]

example : valid { buf := Array.repeat 8#usize 0#u64, head := 0#usize, len := 0#usize } := by
  simp [valid, CAP]

#print axioms new_valid
#print axioms push_spec
#print axioms push_full_spec
#print axioms pop_spec

end spike.ring_buffer
