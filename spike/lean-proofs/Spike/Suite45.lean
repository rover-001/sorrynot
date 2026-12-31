import «Suite-45»

open Aeneas Aeneas.Std Result

namespace spike.suite_45

open _root_.suite_45

private theorem core_u64_max_val : core.num.U64.MAX.val = U64.max := by
  simp [core.num.U64.MAX, U64.rMax, U64.max, UScalar.max, U64.numBits]

-- === 1. Checked & Saturating Arithmetic (9) ===

theorem clamp_u64_spec (x lo hi : Std.U64) (h : lo.val ≤ hi.val) :
    clamp_u64 x lo hi ⦃ r => lo.val ≤ r.val ∧ r.val ≤ hi.val ⦄ := by
  unfold clamp_u64
  split <;> simp
  · exact h
  · split <;> simp
    · exact h
    · exact ⟨by scalar_tac, by scalar_tac⟩

theorem saturating_sub_u64_spec (a b : Std.U64) :
    saturating_sub_u64 a b ⦃ r => r.val = a.val - b.val ⦄ := by
  unfold saturating_sub_u64
  split
  · step as ⟨r, hr⟩; scalar_tac
  · simp; scalar_tac

theorem saturating_add_u64_spec (a b : Std.U64) :
    saturating_add_u64 a b ⦃ r => r.val ≤ U64.max ⦄ := by
  unfold saturating_add_u64
  simp [lift]
  scalar_tac

theorem abs_diff_u64_spec (a b : Std.U64) :
    abs_diff_u64 a b ⦃ r => r.val = if a.val ≥ b.val then a.val - b.val else b.val - a.val ⦄ := by
  unfold abs_diff_u64
  split
  · step as ⟨r, hr⟩
    have hge : a.val ≥ b.val := ‹_›
    simp [hge, hr]
  · step as ⟨r, hr⟩
    have hnot : ¬ (a.val ≥ b.val) := by scalar_tac
    simp [hnot, hr]

theorem min_u64_spec (a b : Std.U64) :
    min_u64 a b ⦃ r => r.val ≤ a.val ∧ r.val ≤ b.val ∧ (r = a ∨ r = b) ⦄ := by
  unfold min_u64
  split <;> simp
  · exact ‹_›
  · scalar_tac

theorem max_u64_spec (a b : Std.U64) :
    max_u64 a b ⦃ r => a.val ≤ r.val ∧ b.val ≤ r.val ∧ (r = a ∨ r = b) ⦄ := by
  unfold max_u64
  split <;> simp
  · exact ‹_›
  · scalar_tac

theorem div_ceil_u64_zero (a : Std.U64) :
    div_ceil_u64 a 0#u64 ⦃ r => r = none ⦄ := by
  unfold div_ceil_u64; simp

theorem div_ceil_u64_spec (a b : Std.U64) (hb : b.val > 0) :
    div_ceil_u64 a b ⦃ r => ∃ q, r = some q ∧ q.val = (a.val + b.val - 1) / b.val ⦄ := by
  unfold div_ceil_u64
  split
  · scalar_tac
  · step as ⟨q, hq⟩
    step as ⟨rem, hrem⟩
    split
    · simp
      have hdiv : a.val % b.val = 0 := by scalar_tac
      have hqeq : q.val = a.val / b.val := by scalar_tac
      rw [hqeq]
      have hd := Nat.div_add_mod a.val b.val
      have hlt : b.val - 1 < b.val := by omega
      calc a.val / b.val
          = (b.val * (a.val / b.val) + (b.val - 1)) / b.val := by
              rw [Nat.mul_add_div hb, Nat.div_eq_of_lt hlt, Nat.add_zero]
        _ = (a.val + b.val - 1) / b.val := by congr 1; omega
    · have hmod : a.val % b.val ≠ 0 := by
        intro h0
        have hrem0 : rem = 0#u64 := UScalar.eq_of_val_eq (by rw [hrem]; exact h0)
        exact ‹rem ≠ 0#u64› hrem0
      have hb2 : b.val ≥ 2 := by
        by_contra h
        have hb1 : b.val = 1 := by omega
        exact hmod (by rw [hb1]; exact Nat.mod_one _)
      have hq_lt : q.val < U64.max := by
        have hqeq : q.val = a.val / b.val := by scalar_tac
        rw [hqeq]
        have ha_pos : a.val > 0 := by
          by_contra h0
          have : a.val = 0 := by omega
          rw [this] at hmod; simp at hmod
        have hamax : a.val ≤ U64.max := by scalar_tac
        have hlt : a.val / b.val < a.val := Nat.div_lt_self ha_pos (by omega)
        exact Nat.lt_of_lt_of_le hlt hamax
      step as ⟨q1, hq1⟩
      simp
      have hmod_lt : a.val % b.val < b.val := Nat.mod_lt _ hb
      have hd := Nat.div_add_mod a.val b.val
      have hq1_eq : q1.val = a.val / b.val + 1 := by scalar_tac
      rw [hq1_eq]
      have hrem_lt : a.val % b.val - 1 < b.val := by omega
      calc a.val / b.val + 1
          = (b.val * (a.val / b.val + 1) + (a.val % b.val - 1)) / b.val := by
              rw [Nat.mul_add_div hb, Nat.div_eq_of_lt hrem_lt, Nat.add_zero]
        _ = (a.val + b.val - 1) / b.val := by congr 1; ring_nf at hd ⊢; omega

theorem round_down_multiple_spec (x m : Std.U64) (hm : m.val > 0) :
    round_down_multiple x m ⦃ r => ∃ v, r = some v ∧ v.val ≤ x.val ∧ v.val % m.val = 0 ⦄ := by
  unfold round_down_multiple
  split
  · scalar_tac
  · step as ⟨q, hq⟩
    have hmul_le : q.val * m.val ≤ x.val := by
      have := Nat.div_add_mod x.val m.val
      have hqeq : q.val = x.val / m.val := by scalar_tac
      rw [hqeq, Nat.mul_comm]
      omega
    step as ⟨v, hv⟩
    simp
    exact ⟨by omega, by simp [hv, Nat.mul_mod_left]⟩

theorem add_checked_u64_spec (a b : Std.U64) :
    add_checked_u64 a b ⦃ r =>
      match r with
      | some v => v.val = a.val + b.val
      | none => a.val + b.val > U64.max ⦄ := by
  unfold add_checked_u64
  step as ⟨lim, hlim⟩
  · rw [core_u64_max_val]; scalar_tac
  split
  · step as ⟨v, hv⟩
    · have hrmax : U64.rMax = U64.max := by simp [U64.rMax, U64.max, U64.numBits]
      scalar_tac
    exact hv
  · simp
    have hrmax : U64.rMax = U64.max := by simp [U64.rMax, U64.max, U64.numBits]
    scalar_tac

-- === 2. Ranges & Comparisons (9) ===

theorem in_range_inclusive_spec (x lo hi : Std.U64) :
    in_range_inclusive x lo hi ⦃ r => r = true ↔ lo.val ≤ x.val ∧ x.val ≤ hi.val ⦄ := by
  unfold in_range_inclusive
  split <;> simp <;> scalar_tac

theorem in_range_half_open_spec (x lo hi : Std.U64) :
    in_range_half_open x lo hi ⦃ r => r = true ↔ lo.val ≤ x.val ∧ x.val < hi.val ⦄ := by
  unfold in_range_half_open
  split <;> simp <;> scalar_tac

theorem ranges_overlap_spec (a0 a1 b0 b1 : Std.U64) :
    ranges_overlap a0 a1 b0 b1 ⦃ r => r = true ↔ a0.val < b1.val ∧ b0.val < a1.val ⦄ := by
  unfold ranges_overlap
  split <;> simp <;> scalar_tac

theorem distance_to_range_spec (x lo hi : Std.U64) (h : lo.val ≤ hi.val) :
    distance_to_range x lo hi ⦃ r =>
      (lo.val ≤ x.val ∧ x.val ≤ hi.val → r.val = 0) ∧
      (x.val < lo.val → r.val = lo.val - x.val) ∧
      (x.val > hi.val → r.val = x.val - hi.val) ⦄ := by
  unfold distance_to_range
  split
  · step as ⟨r, hr⟩
    simp
    exact ⟨by scalar_tac, by scalar_tac, by scalar_tac⟩
  · split
    · step as ⟨r, hr⟩
      simp
      exact ⟨by scalar_tac, by scalar_tac, by scalar_tac⟩
    · simp
      exact ⟨by scalar_tac, by scalar_tac⟩

theorem clamp_i64_spec (x lo hi : Std.I64) (h : lo.val ≤ hi.val) :
    clamp_i64 x lo hi ⦃ r => lo.val ≤ r.val ∧ r.val ≤ hi.val ⦄ := by
  unfold clamp_i64
  split <;> simp
  · exact h
  · split <;> simp
    · exact h
    · exact ⟨by scalar_tac, by scalar_tac⟩

theorem sign_i64_spec (x : Std.I64) :
    sign_i64 x ⦃ r => (x.val > 0 → r.val = 1) ∧ (x.val < 0 → r.val = -1) ∧ (x.val = 0 → r.val = 0) ⦄ := by
  unfold sign_i64
  split <;> simp
  · exact ⟨by scalar_tac, by scalar_tac⟩
  · split <;> simp <;> scalar_tac

theorem saturating_inc_u64_spec (x : Std.U64) :
    saturating_inc_u64 x ⦃ r => r.val = min U64.max (x.val + 1) ⦄ := by
  unfold saturating_inc_u64
  split
  · rename_i h; rw [h, core_u64_max_val]; simp [U64.rMax, U64.max, U64.numBits]
  · have hlt : x.val < U64.max := by
      have hne : x ≠ core.num.U64.MAX := ‹_›
      have : x.val ≠ U64.max := fun h => hne (UScalar.eq_of_val_eq (by rw [core_u64_max_val]; exact h))
      scalar_tac
    step as ⟨r, hr⟩
    scalar_tac

theorem saturating_dec_u64_spec (x : Std.U64) :
    saturating_dec_u64 x ⦃ r => r.val = x.val - 1 ⦄ := by
  unfold saturating_dec_u64
  split
  · rename_i h; simp [h]
  · step as ⟨r, hr⟩; exact hr

theorem range_len_u64_spec (lo hi : Std.U64) :
    range_len_u64 lo hi ⦃ r => r.val = hi.val - lo.val ⦄ := by
  unfold range_len_u64
  split
  · step as ⟨r, hr⟩; exact hr
  · simp; scalar_tac

-- === 3. Bitwise & Packing (9) ===

theorem is_nonzero_spec (x : Std.U64) :
    is_nonzero x ⦃ r => r = true ↔ x.val ≠ 0 ⦄ := by
  unfold is_nonzero
  simp

theorem is_even_u64_spec (x : Std.U64) :
    is_even_u64 x ⦃ r => r = true ↔ x.val % 2 = 0 ⦄ := by
  unfold is_even_u64
  step as ⟨m, hm⟩
  simp
  constructor
  · intro h; rw [← hm, h]; rfl
  · intro h; apply UScalar.eq_of_val_eq; simpa [hm] using h

theorem is_odd_u64_spec (x : Std.U64) :
    is_odd_u64 x ⦃ r => r = true ↔ x.val % 2 = 1 ⦄ := by
  unfold is_odd_u64
  step as ⟨m, hm⟩
  simp
  constructor
  · intro h; rw [← hm, h]; rfl
  · intro h; apply UScalar.eq_of_val_eq; simpa [hm] using h

theorem set_bit_u64_spec (x : Std.U64) (idx : Std.U32) :
    set_bit_u64 x idx ⦃ r => (idx.val ≥ 64 ↔ r = none) ⦄ := by
  unfold set_bit_u64
  split
  · simp; scalar_tac
  · step as ⟨s, hs⟩
    simp [lift]
    scalar_tac

theorem clear_bit_u64_spec (x : Std.U64) (idx : Std.U32) :
    clear_bit_u64 x idx ⦃ r => (idx.val ≥ 64 ↔ r = none) ⦄ := by
  unfold clear_bit_u64
  split
  · simp; scalar_tac
  · step as ⟨s, hs⟩
    simp [lift]
    scalar_tac

theorem toggle_bit_u64_spec (x : Std.U64) (idx : Std.U32) :
    toggle_bit_u64 x idx ⦃ r => (idx.val ≥ 64 ↔ r = none) ⦄ := by
  unfold toggle_bit_u64
  split
  · simp; scalar_tac
  · step as ⟨s, hs⟩
    simp [lift]
    scalar_tac

theorem get_bit_u64_spec (x : Std.U64) (idx : Std.U32) :
    get_bit_u64 x idx ⦃ r => (idx.val ≥ 64 ↔ r = none) ⦄ := by
  unfold get_bit_u64
  split
  · simp; scalar_tac
  · step as ⟨s, hs⟩
    simp [lift]
    scalar_tac

theorem pack_u32_pair_spec (hi lo : Std.U32) :
    pack_u32_pair hi lo ⦃ r => r.val < 2^64 ⦄ := by
  unfold pack_u32_pair
  simp only [lift]
  step as ⟨s, hs⟩
  simp
  have hlt := (s ||| UScalar.cast .U64 lo).hmax
  change _ < 2^64 at hlt
  exact hlt

theorem unpack_u32_lo_spec (v : Std.U64) :
    unpack_u32_lo v ⦃ r => r.val = v.val % 2^32 ⦄ := by
  unfold unpack_u32_lo
  simp [lift, UScalar.val_and]
  have hmask : (4294967295 : Nat) = 2^32 - 1 := by norm_num
  rw [hmask, Nat.and_two_pow_sub_one_eq_mod]
  simp

-- === 4. Rate Limiting, Counters & Accounting (9) ===

theorem backoff_delay_cap_spec (base : Std.U64) (shift : Std.U32) (max_delay : Std.U64) :
    backoff_delay_cap base shift max_delay ⦃ r => r.val ≤ max_delay.val ⦄ := by
  unfold backoff_delay_cap
  split
  · simp
  · step as ⟨scaled, hscaled⟩
    split <;> simp
    scalar_tac

theorem quota_remaining_spec (limit used : Std.U64) :
    quota_remaining limit used ⦃ r => r.val = limit.val - used.val ⦄ := by
  unfold quota_remaining
  split
  · simp; scalar_tac
  · step as ⟨r, hr⟩; exact hr

theorem quota_can_consume_spec (limit used cost : Std.U64) :
    quota_can_consume limit used cost ⦃ r => r = true ↔ cost.val ≤ limit.val - used.val ⦄ := by
  unfold quota_can_consume quota_remaining
  split
  · simp
    constructor <;> intro h <;> scalar_tac
  · step as ⟨rem, hrem⟩
    simp
    scalar_tac

theorem quota_consume_spec (limit used cost : Std.U64) :
    quota_consume limit used cost ⦃ r =>
      match r with
      | some used' => used'.val = used.val + cost.val ∧ used'.val ≤ max limit.val used.val
      | none => cost.val > limit.val - used.val ⦄ := by
  unfold quota_consume quota_remaining
  split
  · simp
    split
    · step as ⟨u', hu'⟩; exact ⟨hu', by scalar_tac⟩
    · simp; scalar_tac
  · step as ⟨rem, hrem⟩
    split
    · step as ⟨u', hu'⟩; exact ⟨hu', by scalar_tac⟩
    · simp; scalar_tac

theorem window_expired_spec (now start ttl : Std.U64) :
    window_expired now start ttl ⦃ r =>
      r = true ↔ start.val ≤ now.val ∧ now.val - start.val ≥ ttl.val ⦄ := by
  unfold window_expired
  split
  · simp; scalar_tac
  · step as ⟨el, hel⟩
    simp
    scalar_tac

theorem sub_checked_u64_spec (a b : Std.U64) :
    sub_checked_u64 a b ⦃ r =>
      match r with
      | some v => v.val = a.val - b.val ∧ b.val ≤ a.val
      | none => a.val < b.val ⦄ := by
  unfold sub_checked_u64
  split
  · step as ⟨v, hv⟩; exact ⟨hv, ‹_›⟩
  · simp; scalar_tac

theorem credit_transfer_spec (from_ to_ amt : Std.U64) :
    credit_transfer from_ to_ amt ⦃ r =>
      ∀ f' t', r = some (f', t') →
        f'.val + t'.val = from_.val + to_.val ∧ f'.val = from_.val - amt.val ∧ t'.val = to_.val + amt.val ⦄ := by
  unfold credit_transfer
  split
  · simp
  · step as ⟨lim, hlim⟩
    · rw [core_u64_max_val]; scalar_tac
    split
    · simp
    · step as ⟨f', hf'⟩
      step as ⟨t', ht'⟩
      · have hrmax : U64.rMax = U64.max := by simp [U64.rMax, U64.max, U64.numBits]
        scalar_tac
      simp; scalar_tac

theorem split_evenly_spec (total parts : Std.U64) (hp : parts.val > 0) :
    split_evenly total parts ⦃ r =>
      ∃ q rem, r = some (q, rem) ∧ q.val * parts.val + rem.val = total.val ∧ rem.val < parts.val ⦄ := by
  unfold split_evenly
  split
  · scalar_tac
  · step as ⟨q, hq⟩
    step as ⟨rem, hrem⟩
    simp
    refine ⟨?_, ?_⟩
    · have hd := Nat.div_add_mod total.val parts.val
      have hqeq : q.val = total.val / parts.val := by scalar_tac
      have hreq : rem.val = total.val % parts.val := by scalar_tac
      rw [hqeq, hreq, Nat.mul_comm]
      exact hd
    · have := Nat.mod_lt total.val hp
      scalar_tac

theorem saturating_add_capped_spec (cur add cap : Std.U64) :
    saturating_add_capped cur add cap ⦃ r => r.val ≤ cap.val ⦄ := by
  unfold saturating_add_capped
  simp [lift]
  split <;> simp
  scalar_tac

-- === 5. Slices, Tuples & Loops (9) ===

theorem slice_is_empty_spec (s : Slice Std.U64) :
    slice_is_empty s ⦃ r => r = true ↔ s.length = 0 ⦄ := by
  unfold slice_is_empty
  dsimp only
  simp
  constructor
  · intro h; simpa using congrArg UScalar.val h
  · intro h; apply UScalar.eq_of_val_eq; simpa using h

theorem slice_first_spec (s : Slice Std.U64) :
    slice_first s ⦃ r =>
      (s.length = 0 → r = none) ∧
      (∀ v, r = some v → s.length > 0 ∧ v = s.val[0]!) ⦄ := by
  unfold slice_first
  dsimp only
  split
  · simp
  · have hpos : s.length > 0 := by
      have hne : s.len ≠ 0#usize := ‹_›
      have : s.len.val ≠ 0 := fun h0 => hne (UScalar.eq_of_val_eq h0)
      change s.length ≠ 0 at this
      omega
    step as ⟨v, hv⟩
    have h0 : 0 < s.val.length := hpos
    exact ⟨fun hzero => by omega, fun w hw => by
      simp at hw; subst hw
      exact ⟨hpos, by simpa [getElem?_pos s.val 0 h0] using hv⟩⟩

theorem slice_last_spec (s : Slice Std.U64) :
    slice_last s ⦃ r =>
      (s.length = 0 → r = none) ∧
      (∀ v, r = some v → s.length > 0 ∧ v = s.val[s.length - 1]!) ⦄ := by
  unfold slice_last
  dsimp only
  split
  · simp
  · have hpos : s.length > 0 := by
      have hne : s.len ≠ 0#usize := ‹_›
      have : s.len.val ≠ 0 := fun h0 => hne (UScalar.eq_of_val_eq h0)
      change s.length ≠ 0 at this
      omega
    step as ⟨i, hi⟩
    step as ⟨v, hv⟩
    have hlt : s.length - 1 < s.val.length := by
      change s.length - 1 < s.length; omega
    exact ⟨fun hzero => by omega, fun w hw => by
      simp at hw; subst hw
      exact ⟨hpos, by simpa [hi, getElem?_pos s.val (s.length - 1) hlt] using hv⟩⟩

theorem slice_get_opt_spec (s : Slice Std.U64) (idx : Std.Usize) :
    slice_get_opt s idx ⦃ r =>
      (idx.val ≥ s.length → r = none) ∧
      (∀ v, r = some v → idx.val < s.length ∧ v = s.val[idx.val]!) ⦄ := by
  unfold slice_get_opt
  dsimp only
  split
  · step as ⟨v, hv⟩
    have hlt : idx.val < s.val.length := by scalar_tac
    simp
    exact ⟨by scalar_tac, by simpa [getElem?_pos s.val idx.val hlt] using hv⟩
  · simp

theorem pair_swap_spec (a b : Std.U64) :
    pair_swap a b ⦃ r => r.1 = b ∧ r.2 = a ⦄ := by
  unfold pair_swap
  simp

theorem sort2_spec (a b : Std.U64) :
    sort2 a b ⦃ r => r.1.val ≤ r.2.val ∧ ((r.1 = a ∧ r.2 = b) ∨ (r.1 = b ∧ r.2 = a)) ⦄ := by
  unfold sort2
  split <;> simp
  · exact ‹_›
  · scalar_tac

theorem median3_spec (a b c : Std.U64) :
    median3 a b c ⦃ r => r = a ∨ r = b ∨ r = c ⦄ := by
  unfold median3
  split <;> split <;> try split
  all_goals simp

theorem linear_search_sound (s : Slice Std.U64) (target : Std.U64) :
    linear_search s target ⦃ r =>
      ∀ idx, r = some idx → idx.val < s.length ∧ s.val[idx.val]! = target ⦄ := by
  unfold linear_search linear_search_loop
  have hwf : ∀ (d : Nat) (i : Std.Usize),
      s.length - i.val = d →
      i.val ≤ s.length →
      loop (fun i1 => linear_search_loop.body s target i1) i ⦃ r =>
        ∀ idx, r = some idx → idx.val < s.length ∧ s.val[idx.val]! = target ⦄ := by
    intro d
    induction d using Nat.strongRecOn with
    | ind d ih =>
      intro i hd hi
      rw [loop]
      rw [linear_search_loop.body]
      dsimp only
      split
      · step as ⟨v, hv⟩
        split
        · simp
          have hlt : i.val < s.val.length := by scalar_tac
          exact ⟨by scalar_tac, by simpa [getElem?_pos s.val i.val hlt, ‹v = target›] using hv.symm⟩
        · step as ⟨i1, hi1⟩
          simp
          simpa using ih (s.length - i1.val) (by scalar_tac) i1 rfl (by scalar_tac)
      · simp
  exact hwf (s.length - 0) 0#usize rfl (Nat.zero_le _)

theorem count_eq_le_len (s : Slice Std.U64) (target : Std.U64) :
    count_eq s target ⦃ r => r.val ≤ s.length ⦄ := by
  unfold count_eq count_eq_loop
  have hwf : ∀ (d : Nat) (i count : Std.Usize),
      s.length - i.val = d →
      i.val ≤ s.length →
      count.val ≤ i.val →
      loop (fun x => count_eq_loop.body s target x.1 x.2) (i, count) ⦃ r => r.val ≤ s.length ⦄ := by
    intro d
    induction d using Nat.strongRecOn with
    | ind d ih =>
      intro i count hd hi hc
      rw [loop]
      dsimp only
      rw [count_eq_loop.body]
      dsimp only
      split
      · step as ⟨v, hv⟩
        split
        · step as ⟨c1, hc1⟩
          step as ⟨i1, hi1⟩
          simp
          exact ih (s.length - i1.val) (by scalar_tac) i1 c1 rfl (by scalar_tac) (by scalar_tac)
        · step as ⟨i1, hi1⟩
          simp
          exact ih (s.length - i1.val) (by scalar_tac) i1 count rfl (by scalar_tac) (by scalar_tac)
      · simp; scalar_tac
  exact hwf (s.length - 0) 0#usize 0#usize rfl (Nat.zero_le _) (le_refl _)

end spike.suite_45
