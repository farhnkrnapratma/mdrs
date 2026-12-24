import Mdrs.Funs

open Aeneas Aeneas.Std Result

namespace mdrs.kernel.url

/-- Bytes a browser drops before reading a URL scheme. -/
def Dropped (b : U8) : Bool := decide (b.val ≤ 32) || decide (b.val = 127)

@[step]
theorem is_dropped_spec (b : U8) : is_dropped b ⦃ r => r = Dropped b ⦄ := by
  unfold is_dropped Dropped
  split <;> simp_all [UScalar.eq_equiv]

def Alpha (b : U8) : Bool :=
  (decide (97 ≤ b.val) && decide (b.val ≤ 122)) || (decide (65 ≤ b.val) && decide (b.val ≤ 90))

@[step]
theorem is_alpha_spec (b : U8) : is_alpha b ⦃ r => r = Alpha b ⦄ := by
  unfold is_alpha Alpha
  split_ifs <;> simp_all

def SchemeByte (b : U8) : Bool :=
  Alpha b || (decide (48 ≤ b.val) && decide (b.val ≤ 57)) || decide (b.val = 43) || decide (b.val = 46) || decide (b.val = 45)

@[step]
theorem is_scheme_byte_spec (b : U8) : is_scheme_byte b ⦃ r => r = SchemeByte b ⦄ := by
  unfold is_scheme_byte SchemeByte
  step*


/-- The bytes a browser reads a scheme from. -/
def keep (l : List U8) : List U8 := l.filter (fun b => !Dropped b)

theorem keep_take_succ (l : List U8) (i : Nat) (h : i < l.length) :
    keep (l.take (i + 1)) = keep (l.take i) ++ (if Dropped l[i] then [] else [l[i]]) := by
  simp only [keep, List.take_add_one, List.getElem?_eq_getElem h, Option.toList_some, List.filter_append]
  split <;> simp_all

theorem keep_length_le (l : List U8) : (keep l).length ≤ l.length := List.length_filter_le _ _

theorem filtered_loop_spec (url : Slice U8) (out : alloc.vec.Vec U8) (i : Usize)
    (hi : i.val ≤ url.length) (hout : out.val = keep (url.val.take i.val)) :
    filtered_loop url out i ⦃ r => r.val = keep url.val ⦄ := by
  unfold filtered_loop
  apply loop.spec_decr_nat (fun p => url.length - p.2.val)
    (fun p => p.2.val ≤ url.length ∧ p.1.val = keep (url.val.take p.2.val))
  · rintro ⟨out, i⟩ ⟨hi, hout⟩
    simp only at hi hout
    unfold filtered_loop.body
    step*
    · have hk := keep_take_succ url.val i.val (by scalar_tac)
      split
      · step*
        simp_all
        scalar_tac
      · have hk1 := keep_length_le (url.val.take i.val)
        have hk2 := Slice.length_ineq url
        simp only [List.length_take] at hk1
        step*
        simp_all
        scalar_tac
    · have : i.val = url.length := by scalar_tac
      simp_all
  · exact ⟨hi, hout⟩

@[step]
theorem filtered_spec (url : Slice U8) : filtered url ⦃ r => r.val = keep url.val ⦄ := by
  unfold filtered
  apply filtered_loop_spec <;> simp [keep]

/-- `e` is the index of the first `:` in `p`, or `p.length` when there is none. -/
def FirstColon (p : List U8) (e : Nat) : Prop :=
  e ≤ p.length ∧ (e < p.length → p[e]!.val = 58) ∧ ∀ j < e, p[j]!.val ≠ 58

theorem FirstColon.unique {p : List U8} {e e' : Nat} (h : FirstColon p e) (h' : FirstColon p e') :
    e = e' := by
  obtain ⟨h1, h2, h3⟩ := h
  obtain ⟨h1', h2', h3'⟩ := h'
  rcases Nat.lt_trichotomy e e' with hl | hl | hl
  · exact absurd (h2 (by omega)) (h3' e hl)
  · exact hl
  · exact absurd (h2' (by omega)) (h3 e' hl)

theorem first_colon_loop_spec (bytes : Slice U8) (i found : Usize)
    (hi : i.val ≤ bytes.length) (hf : found.val ≤ bytes.length)
    (hfi : found.val < bytes.length → found.val < i.val ∧ bytes.val[found.val]!.val = 58)
    (hno : ∀ j < i.val, j < found.val → bytes.val[j]!.val ≠ 58) :
    first_colon_loop bytes i found ⦃ r => FirstColon bytes.val r.val ⦄ := by
  unfold first_colon_loop
  apply loop.spec_decr_nat (fun p => bytes.length - p.1.val)
    (fun p => p.1.val ≤ bytes.length ∧ p.2.val ≤ bytes.length ∧
      (p.2.val < bytes.length → p.2.val < p.1.val ∧ bytes.val[p.2.val]!.val = 58) ∧
      ∀ j < p.1.val, j < p.2.val → bytes.val[j]!.val ≠ 58)
  · rintro ⟨i, found⟩ ⟨hi, hf, hfi, hno⟩
    simp only at hi hf hfi hno
    unfold first_colon_loop.body
    step*
    · have hlen : i.val < bytes.length := by scalar_tac
      split
      · rename_i heq
        have hfl : found.val = bytes.length := by simp_all [UScalar.eq_equiv]
        step*
        have hget : bytes.val[i.val]! = bytes.val[i.val] := getElem!_pos _ _ _
        split
        · step*
          rename_i h58 _ _
          refine ⟨by scalar_tac, by scalar_tac, fun _ => ⟨by scalar_tac, ?_⟩, ?_, by scalar_tac⟩
          · simp_all [UScalar.eq_equiv]
          · intro j hj1 hj2; exact hno j (by omega) (by omega)
        · step*
          rename_i h58 _ _
          refine ⟨by scalar_tac, by scalar_tac, fun h => absurd hfl (by omega), ?_, by scalar_tac⟩
          intro j hj1 hj2
          by_cases hj : j < i.val
          · exact hno j hj (by omega)
          · have hji : j = i.val := by omega
            subst hji; simp_all [UScalar.eq_equiv]
      · rename_i hne
        have hfl : found.val ≠ bytes.length := by simp_all [UScalar.eq_equiv]
        step*
        refine ⟨by scalar_tac, by scalar_tac, fun h => ⟨by have := (hfi h).1; scalar_tac, (hfi h).2⟩, ?_, by scalar_tac⟩
        intro j hj1 hj2; exact hno j (by have := (hfi (by omega)).1; omega) hj2
    · have hil : i.val = bytes.length := by scalar_tac
      refine ⟨hf, fun h => (hfi h).2, fun j hj => hno j (by omega) hj⟩
  · exact ⟨hi, hf, hfi, hno⟩

@[step]
theorem first_colon_spec (bytes : Slice U8) : first_colon bytes ⦃ r => FirstColon bytes.val r.val ⦄ := by
  unfold first_colon
  apply first_colon_loop_spec <;> simp

/-- `p[..e]` is a URL scheme: a letter, then letters, digits, `+`, `.` or `-`. -/
def IsScheme (p : List U8) (e : Nat) : Prop :=
  0 < e ∧ e ≤ p.length ∧ Alpha p[0]! = true ∧ ∀ j, 1 ≤ j → j < e → SchemeByte p[j]! = true

theorem forall_range_succ (a i : Nat) (h : a ≤ i) (P : Nat → Prop) :
    (∀ j, a ≤ j → j < i + 1 → P j) ↔ (∀ j, a ≤ j → j < i → P j) ∧ P i := by
  constructor
  · intro hp; exact ⟨fun j h1 h2 => hp j h1 (by omega), hp i h (by omega)⟩
  · rintro ⟨hp, hi⟩ j h1 h2
    by_cases hj : j < i
    · exact hp j h1 hj
    · have : j = i := by omega
      subst this; exact hi

theorem is_scheme_loop_spec (bytes : Slice U8) (e : Usize) (ok1 : Bool) (i : Usize)
    (h1 : 1 ≤ i.val) (hie : i.val ≤ e.val) (he : e.val ≤ bytes.length)
    (hok : ok1 = true ↔ Alpha bytes.val[0]! = true ∧ ∀ j, 1 ≤ j → j < i.val → SchemeByte bytes.val[j]! = true) :
    is_scheme_loop bytes e ok1 i ⦃ r =>
      r = true ↔ Alpha bytes.val[0]! = true ∧ ∀ j, 1 ≤ j → j < e.val → SchemeByte bytes.val[j]! = true ⦄ := by
  unfold is_scheme_loop
  apply loop.spec_decr_nat (fun p => e.val - p.2.val)
    (fun p => 1 ≤ p.2.val ∧ p.2.val ≤ e.val ∧
      (p.1 = true ↔ Alpha bytes.val[0]! = true ∧ ∀ j, 1 ≤ j → j < p.2.val → SchemeByte bytes.val[j]! = true))
  · rintro ⟨ok1, i⟩ ⟨h1, hie, hok⟩
    simp only at h1 hie hok
    unfold is_scheme_loop.body
    dsimp only
    split
    · have hlen : i.val < bytes.length := by scalar_tac
      have hget : bytes.val[i.val]! = bytes.val[i.val] := getElem!_pos _ _ _
      step*
      have hext := forall_range_succ 1 i.val h1 (fun j => SchemeByte bytes.val[j]! = true)
      split <;> step* <;> refine ⟨by scalar_tac, by scalar_tac, ?_, by scalar_tac⟩
      all_goals
        rw [show i2.val = i.val + 1 by scalar_tac, hext, hget, ← i1_post, ← b_post]
        simp_all
    · step*
  · exact ⟨h1, hie, hok⟩

@[step]
theorem is_scheme_spec (bytes : Slice U8) (e : Usize) :
    is_scheme bytes e ⦃ r => r = true ↔ IsScheme bytes.val e.val ⦄ := by
  unfold is_scheme IsScheme
  split
  · simp_all [UScalar.eq_equiv]
  · dsimp only
    split
    · simp only [WP.spec_ok]; constructor
      · simp
      · rintro ⟨_, h, _⟩; scalar_tac
    · have hne : 0 < e.val := by simp_all [UScalar.eq_equiv]; omega
      have hle : e.val ≤ bytes.length := by scalar_tac
      have hget : bytes.val[0]! = bytes.val[0]'(by scalar_tac) := getElem!_pos _ _ _
      step*
      apply WP.spec_mono (is_scheme_loop_spec bytes e ok1 1#usize (by simp) (by simp; omega) hle
        (by simp_all; intro _ _ _ _; omega))
      intro r hr; rw [hr]; simp [hne, hle]

/-- ASCII lowercase of a byte, as a number. -/
def Lower (b : U8) : Nat := if 65 ≤ b.val ∧ b.val ≤ 90 then b.val + 32 else b.val

@[step]
theorem to_lower_spec (b : U8) : to_lower b ⦃ r => r.val = Lower b ⦄ := by
  unfold to_lower Lower
  split_ifs <;> step*

theorem forall_lt_succ' (i : Nat) (P : Nat → Prop) :
    (∀ j < i + 1, P j) ↔ (∀ j < i, P j) ∧ P i := by
  have := forall_range_succ 0 i (Nat.zero_le _) P
  simpa using this

/-- `p[..e]`, lowercased, spells `w`. -/
def SchemeIs (p : List U8) (e : Nat) (w : List Nat) : Prop :=
  e = w.length ∧ e ≤ p.length ∧ ∀ j < e, Lower p[j]! = w[j]!

theorem prefix_is_loop_spec (bytes : Slice U8) (e : Usize) (word : Slice U8) (same : Bool) (i : Usize)
    (hie : i.val ≤ e.val) (hw : e.val = word.length) (hb : e.val ≤ bytes.length)
    (hs : same = true ↔ ∀ j < i.val, Lower bytes.val[j]! = word.val[j]!.val) :
    prefix_is_loop bytes e word same i ⦃ r =>
      r = true ↔ ∀ j < e.val, Lower bytes.val[j]! = word.val[j]!.val ⦄ := by
  unfold prefix_is_loop
  apply loop.spec_decr_nat (fun p => e.val - p.2.val)
    (fun p => p.2.val ≤ e.val ∧ (p.1 = true ↔ ∀ j < p.2.val, Lower bytes.val[j]! = word.val[j]!.val))
  · rintro ⟨same, i⟩ ⟨hie, hs⟩
    simp only at hie hs
    unfold prefix_is_loop.body
    dsimp only
    split
    · have hlb : i.val < bytes.length := by scalar_tac
      have hlw : i.val < word.length := by scalar_tac
      have hgb : bytes.val[i.val]! = bytes.val[i.val] := getElem!_pos _ _ _
      have hgw : word.val[i.val]! = word.val[i.val] := getElem!_pos _ _ _
      have hext := forall_lt_succ' i.val (fun j => Lower bytes.val[j]! = word.val[j]!.val)
      step*
      split <;> step* <;> refine ⟨by scalar_tac, ?_, by scalar_tac⟩
      all_goals
        rw [show i4.val = i.val + 1 by scalar_tac, hext, hgb, hgw]
        subst_vars
        rw [← i2_post]
        simp_all [UScalar.eq_equiv]
    · step*
  · exact ⟨hie, hs⟩

@[step]
theorem prefix_is_spec (bytes : Slice U8) (e : Usize) (word : Slice U8) :
    prefix_is bytes e word ⦃ r => r = true ↔ SchemeIs bytes.val e.val (word.val.map (·.val)) ⦄ := by
  unfold prefix_is SchemeIs
  dsimp only
  split
  · simp only [WP.spec_ok]; simp_all [UScalar.eq_equiv]
  · rename_i hne
    have hw : e.val = word.length := by simp_all [UScalar.eq_equiv]
    split
    · simp only [WP.spec_ok, Bool.false_eq_true, false_iff, not_and]
      intro _ h; scalar_tac
    · have hb : e.val ≤ bytes.length := by scalar_tac
      apply WP.spec_mono (prefix_is_loop_spec bytes e word true 0#usize (by simp) hw hb (by simp))
      intro r hr; rw [hr]
      simp only [List.length_map]
      constructor
      · intro h; refine ⟨hw, hb, fun j hj => ?_⟩
        rw [h j hj]
        have hj' : j < word.val.length := by scalar_tac
        simp [getElem!_pos, hj']
      · rintro ⟨_, _, h⟩ j hj
        rw [h j hj]
        have hj' : j < word.val.length := by scalar_tac
        simp [getElem!_pos, hj']

/-- The schemes a URL may keep: `http`, `https`, `mailto` and `tel`. -/
def SafeSchemes : List (List Nat) := ["http", "https", "mailto", "tel"].map (·.toList.map Char.toNat)

theorem SafeSchemes_eq :
    SafeSchemes = [[104, 116, 116, 112], [104, 116, 116, 112, 115], [109, 97, 105, 108, 116, 111],
      [116, 101, 108]] := by decide

@[step]
theorem is_safe_scheme_spec (bytes : Slice U8) (e : Usize) :
    is_safe_scheme bytes e ⦃ r => r = true ↔ ∃ w ∈ SafeSchemes, SchemeIs bytes.val e.val w ⦄ := by
  unfold is_safe_scheme
  step*
  all_goals
    subst_vars
    simp_all [SafeSchemes_eq]

/-- **Main theorem.** After dropping the bytes browsers ignore, let `e` be the index of the first
`:`. The URL is kept exactly when there is no colon, or the text before the first colon is not a
scheme, or it is `http`, `https`, `mailto` or `tel` in any ASCII case. -/
theorem url_scheme_allowed_spec (d : Slice U8) :
    url_scheme_allowed d ⦃ r => ∀ e, FirstColon (keep d.val) e →
      (r = true ↔ e = (keep d.val).length ∨ ¬ IsScheme (keep d.val) e ∨
        ∃ w ∈ SafeSchemes, SchemeIs (keep d.val) e w) ⦄ := by
  unfold url_scheme_allowed
  step*
  all_goals
    have hd : (alloc.vec.Vec.deref probe).val = keep d.val := by
      simp only [alloc.vec.Vec.deref, Slice.from_val, probe_post]
    rw [hd] at end_post
  · intro e he
    have := FirstColon.unique he end_post
    subst this
    simp_all [UScalar.eq_equiv]
  · rw [hd] at b_post r_post
    have := FirstColon.unique r_post1 end_post
    subst this
    have hne : «end».val ≠ (keep d.val).length := by simp_all [UScalar.eq_equiv]
    simp_all
  · rw [hd] at b_post
    intro e he
    have := FirstColon.unique he end_post
    subst this
    simp_all

theorem lower_letter (b : U8) (h1 : 97 ≤ Lower b) (h2 : Lower b ≤ 122) :
    Alpha b = true ∧ b.val ≠ 58 := by
  unfold Lower at h1 h2; unfold Alpha
  by_cases h : 65 ≤ b.val ∧ b.val ≤ 90 <;> simp only [h, ite_false] at h1 h2 <;> simp <;> omega

theorem get_left (s l : List U8) (j : Nat) (h : j < s.length) : (s ++ l)[j]! = s[j] := by
  rw [getElem!_pos (s ++ l) j (by simp; omega)]
  simp [List.getElem_append_left h]

theorem get_mid (s rest : List U8) (c : U8) : (s ++ c :: rest)[s.length]! = c := by
  rw [getElem!_pos (s ++ c :: rest) s.length (by simp)]
  simp

/-- A URL whose scheme, after dropping ignored bytes and ignoring ASCII case, spells a lowercase
word `W` outside the allowlist is rejected. -/
theorem rejects_scheme (d : Slice U8) (s rest : List U8) (c : U8) (W : List Nat)
    (hW : W ∉ SafeSchemes) (hne : W ≠ []) (hlow : ∀ x ∈ W, 97 ≤ x ∧ x ≤ 122)
    (hp : keep d.val = s ++ c :: rest) (hc : c.val = 58) (hs : s.map Lower = W) :
    url_scheme_allowed d ⦃ r => r = false ⦄ := by
  apply WP.spec_mono (url_scheme_allowed_spec d)
  intro r hr
  have hlen : s.length = W.length := by rw [← hs, List.length_map]
  have hletter : ∀ j (h : j < s.length), Alpha s[j] = true ∧ s[j].val ≠ 58 := by
    intro j h
    have hm : Lower s[j] = W[j]'(by omega) := by simp [← hs]
    have := hlow (W[j]'(by omega)) (List.getElem_mem _)
    exact lower_letter _ (by omega) (by omega)
  have hfc : FirstColon (keep d.val) s.length := by
    rw [hp]
    refine ⟨by simp, fun _ => by rw [get_mid]; exact hc, fun j hj => ?_⟩
    rw [get_left _ _ _ hj]; exact (hletter j hj).2
  have hspec := hr s.length hfc
  cases r with
  | false => rfl
  | true =>
    exfalso
    rcases hspec.mp rfl with h | h | ⟨w, hw, h⟩
    · rw [hp] at h; simp at h
    · apply h
      have hpos : 0 < s.length := by
        rw [hlen]; exact List.length_pos_of_ne_nil hne
      rw [hp]
      refine ⟨hpos, by simp, ?_, fun j _ hj => ?_⟩
      · rw [get_left _ _ _ hpos]; exact (hletter 0 hpos).1
      · rw [get_left _ _ _ hj]; simp [SchemeByte, (hletter j hj).1]
    · apply hW
      obtain ⟨hl, _, hj⟩ := h
      have : W = w := by
        apply List.ext_getElem (by omega)
        intro j h1 h2
        have := hj j (by omega)
        rw [hp, get_left _ _ _ (by omega)] at this
        rw [← getElem!_pos w j h2, ← this]
        simp [← hs]
      rw [this]; exact hw

/-- **Corollary.** `javascript:`, `vbscript:` and `data:` URLs are rejected however they are cased,
and whatever spaces or control characters are mixed in. -/
theorem rejects_dangerous (d : Slice U8) (s rest : List U8) (c : U8) (word : String)
    (hword : word ∈ ["javascript", "vbscript", "data"])
    (hp : keep d.val = s ++ c :: rest) (hc : c.val = 58)
    (hs : s.map Lower = word.toList.map Char.toNat) :
    url_scheme_allowed d ⦃ r => r = false ⦄ := by
  simp only [List.mem_cons, List.not_mem_nil, or_false] at hword
  rcases hword with rfl | rfl | rfl <;>
    exact rejects_scheme d s rest c _ (by rw [SafeSchemes_eq]; decide) (by decide) (by decide) hp hc hs

end mdrs.kernel.url
