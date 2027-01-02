import Mdrs.Funs

open Aeneas Aeneas.Std Result

namespace mdrs.kernel.slug

/-- Bytes an id may hold: ASCII `a`-`z`, `0`-`9`, `-`, `_`, and every byte of a non-ASCII
character. -/
def IdByte (b : U8) : Bool :=
  (decide (97 ≤ b.val) && decide (b.val ≤ 122)) || (decide (48 ≤ b.val) && decide (b.val ≤ 57)) ||
    decide (b.val = 45) || decide (b.val = 95) || decide (128 ≤ b.val)

@[step]
theorem is_id_byte_spec (b : U8) : is_id_byte b ⦃ r => r = IdByte b ⦄ := by
  unfold is_id_byte IdByte
  step*

/-- The bytes of `l` that may stay in an id. -/
def idFilter (l : List U8) : List U8 := l.filter IdByte

theorem idFilter_take_succ (l : List U8) (i : Nat) (h : i < l.length) :
    idFilter (l.take (i + 1)) = idFilter (l.take i) ++ (if IdByte l[i] then [l[i]] else []) := by
  simp only [idFilter, List.take_add_one, List.getElem?_eq_getElem h, Option.toList_some,
    List.filter_append]
  split <;> simp_all

theorem id_bytes_loop_spec (slug : Slice U8) (out : alloc.vec.Vec U8) (i : Usize)
    (hi : i.val ≤ slug.length) (hout : out.val = idFilter (slug.val.take i.val)) :
    id_bytes_loop slug out i ⦃ r => r.val = idFilter slug.val ⦄ := by
  unfold id_bytes_loop
  apply loop.spec_decr_nat (fun p => slug.length - p.2.val)
    (fun p => p.2.val ≤ slug.length ∧ p.1.val = idFilter (slug.val.take p.2.val))
  · rintro ⟨out, i⟩ ⟨hi, hout⟩
    simp only at hi hout
    unfold id_bytes_loop.body
    step*
    · have hk := idFilter_take_succ slug.val i.val (by scalar_tac)
      split
      · have hk1 : (idFilter (slug.val.take i.val)).length ≤ i.val := by
          have := List.length_filter_le IdByte (slug.val.take i.val)
          simp only [List.length_take] at this; simp only [idFilter]; omega
        have hk2 := Slice.length_ineq slug
        step*
        simp_all
        scalar_tac
      · step*
        simp_all
        scalar_tac
    · have : i.val = slug.length := by scalar_tac
      simp_all
  · exact ⟨hi, hout⟩

/-- **Exact spec.** `id_bytes` keeps exactly the id bytes of its input, in order. -/
@[step]
theorem id_bytes_spec (slug : Slice U8) : id_bytes slug ⦃ r => r.val = idFilter slug.val ⦄ := by
  unfold id_bytes
  apply id_bytes_loop_spec <;> simp [idFilter]

/-- **Attribute safety.** Every byte of the output is an id byte, so it is never `"`, `'`, `<`,
`>`, `&`, `=`, a backtick, whitespace, a control character or DEL. -/
theorem id_bytes_safe (slug : Slice U8) :
    id_bytes slug ⦃ r => ∀ b ∈ r.val, IdByte b = true ∧
      b.val ∉ [34, 39, 60, 62, 38, 61, 96] ∧ 32 < b.val ∧ b.val ≠ 127 ⦄ := by
  apply WP.spec_mono (id_bytes_spec slug)
  intro r hr b hb
  rw [hr, idFilter, List.mem_filter] at hb
  have h := hb.2
  refine ⟨h, ?_⟩
  simp only [IdByte, Bool.or_eq_true, Bool.and_eq_true, decide_eq_true_eq] at h
  simp only [List.mem_cons, List.not_mem_nil, or_false, not_or]
  omega

/-- **Idempotence.** Filtering the output again changes nothing. -/
theorem id_bytes_idem (slug slug' : Slice U8) :
    id_bytes slug ⦃ r => slug'.val = r.val → id_bytes slug' ⦃ r' => r'.val = r.val ⦄ ⦄ := by
  apply WP.spec_mono (id_bytes_spec slug)
  intro r hr hs
  apply WP.spec_mono (id_bytes_spec slug')
  intro r' hr'
  rw [hr', hs, hr, idFilter, idFilter, List.filter_filter]
  simp

end mdrs.kernel.slug
