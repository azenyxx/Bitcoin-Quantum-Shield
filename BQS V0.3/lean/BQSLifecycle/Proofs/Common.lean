import BQSLifecycle.Invariants
-- ENGINEERING-018 proof candidates: UNCHECKED until compiled locally (Lean 4.37.0).
namespace BQS.Lifecycle

theorem ex_bind_ok {α β : Type} (a : α) (f : α → Except Reject β) : (Except.ok a >>= f) = f a := rfl
theorem ex_bind_err {α β : Type} (x : Reject) (f : α → Except Reject β) :
    (Except.error x >>= f) = (Except.error x : Except Reject β) := rfl
theorem ex_pure {α : Type} (a : α) : (pure a : Except Reject α) = Except.ok a := rfl
theorem ex_throw {α : Type} (x : Reject) : (throw x : Except Reject α) = Except.error x := rfl

theorem mem_ins_of_mem {α : Type} [BEq α] {a b : α} {l : List α} (h : b ∈ l) : b ∈ l.insert a := by
  first
  | (unfold List.insert; split <;> (first | exact h | exact List.Mem.tail _ h))
  | exact List.mem_insert_of_mem h

theorem mem_ins_self {α : Type} [BEq α] [LawfulBEq α] (a : α) (l : List α) : a ∈ l.insert a := by
  first
  | exact List.mem_insert_self a l
  | (unfold List.insert; split <;> (first | (rename_i he; simpa using he) | exact List.Mem.head _))

theorem mem_ins_cases {α : Type} [BEq α] {a x : α} {l : List α} (h : x ∈ l.insert a) :
    x = a ∨ x ∈ l := by
  unfold List.insert at h
  split at h
  · exact Or.inr h
  · first
    | exact List.mem_cons.mp h
    | (cases h with | head => exact Or.inl rfl | tail _ h' => exact Or.inr h')

theorem sub_refl {α : Type} {l : List α} : l ⊆ l := by intro _ h; exact h
theorem sub_ins {α : Type} [BEq α] {a : α} {l : List α} : l ⊆ l.insert a := by
  intro _ h; exact mem_ins_of_mem h

theorem keys_ins_len {l : List Nat} {k : Nat} (hl : l.length ≤ 1)
    (hk : l.any (fun x => x != k) = false) : (l.insert k).length ≤ 1 := by
  match l, hl, hk with
  | [], _, _ => first | simp [List.insert] | decide | (unfold List.insert; simp)
  | [x], _, hk =>
    have hx : x = k := by simpa using hk
    subst hx
    first | simp [List.insert] | (unfold List.insert; simp)
  | _ :: _ :: _, hl, _ => first | (simp at hl) | (simp only [List.length_cons] at hl; omega)

theorem apply_ok {m m' : Model} {e : Event} (h : apply m e = .ok m') :
    ∃ n, step m e = .ok n ∧ m' = { n with head := m.head + 1 } := by
  cases hs : step m e with
  | error r =>
    have he : apply m e = .error r := by
      first | (unfold apply; rw [hs]; rfl) | (unfold apply; rw [hs]) | simp [apply, hs, Except.map]
    rw [he] at h; (first | (simp only [ex_throw, ex_bind_err] at h; done) | (simp only [ex_throw, ex_bind_err] at h; cases h) | cases h)
  | ok n =>
    have he : apply m e = .ok { n with head := m.head + 1 } := by
      first | (unfold apply; rw [hs]; rfl) | (unfold apply; rw [hs]) | simp [apply, hs, Except.map]
    rw [he] at h
    exact ⟨n, rfl, (Except.ok.inj h).symm⟩

theorem setId_ids (m : Model) (j : Nat) (R : Identity) (i : Nat) :
    (m.setId j R).ids i = if i = j then some R else m.ids i := rfl
theorem setId_self (m : Model) (j : Nat) (R : Identity) : (m.setId j R).ids j = some R := by
  first | rw [setId_ids, if_pos (Eq.refl j)] | simp [setId_ids]
theorem setId_other {m : Model} {i j : Nat} {R : Identity} (h : i ≠ j) :
    (m.setId j R).ids i = m.ids i := by
  first | rw [setId_ids, if_neg h] | simp [setId_ids, h]
theorem ids_setId_cases {m : Model} {j i : Nat} {R r : Identity} (h : (m.setId j R).ids i = some r) :
    (i = j ∧ r = R) ∨ (i ≠ j ∧ m.ids i = some r) := by
  by_cases hij : i = j
  · subst hij; rw [setId_self] at h; exact Or.inl ⟨rfl, (Option.some.inj h).symm⟩
  · rw [setId_other hij] at h; exact Or.inr ⟨hij, h⟩

theorem step_provision {m n : Model} {i : Nat} (h : step m (.provision i) = .ok n) :
    m.ids i = none ∧ n = m.setId i { state := .provisioned } := by
  simp only [step] at h
  split at h
  · (first | (simp only [ex_throw, ex_bind_err] at h; done) | (simp only [ex_throw, ex_bind_err] at h; cases h) | cases h)
  · rename_i hr; (first | (injection h with h'; subst h') | cases h); exact ⟨hr, rfl⟩

theorem step_enroll {m n : Model} {i c p k : Nat} (h : step m (.enroll i c p k) = .ok n) :
    ∃ r, m.ids i = some r ∧ gate r.state = .ok () ∧ (m.owner (c, p)).isSome = false ∧
      r.keys.any (fun x => x != k) = false ∧
      n = { (m.setId i { r with keys := r.keys.insert k, slots := r.slots.insert (c, p), state := .enrolled })
            with owner := upd m.owner (c, p) (some i) } := by
  simp only [step] at h
  split at h
  · (first | (simp only [ex_throw, ex_bind_err] at h; done) | (simp only [ex_throw, ex_bind_err] at h; cases h) | cases h)
  · rename_i r hr
    revert h
    cases hg : gate r.state with
    | error x => intro h; (first | (simp only [ex_throw, ex_bind_err] at h; done) | (simp only [ex_throw, ex_bind_err] at h; cases h) | cases h)
    | ok u =>
      intro h
      try simp only [ex_bind_ok, ex_pure] at h
      split at h
      · (first | (simp only [ex_throw, ex_bind_err] at h; done) | (simp only [ex_throw, ex_bind_err] at h; cases h) | cases h)
      · rename_i ho
        try simp only [ex_bind_ok, ex_pure] at h
        split at h
        · (first | (simp only [ex_throw, ex_bind_err] at h; done) | (simp only [ex_throw, ex_bind_err] at h; cases h) | cases h)
        · rename_i hk
          try simp only [ex_bind_ok, ex_pure] at h
          (first | (injection h with h'; subst h') | cases h)
          exact ⟨r, hr, hg, by simpa using ho, by simpa using hk, rfl⟩

theorem step_release {m n : Model} {i c f : Nat} (h : step m (.release i c f) = .ok n) :
    ∃ r, m.ids i = some r ∧ gate r.state = .ok () ∧ n = m.setId i { r with releases := r.releases.insert f } := by
  simp only [step] at h
  split at h
  · (first | (simp only [ex_throw, ex_bind_err] at h; done) | (simp only [ex_throw, ex_bind_err] at h; cases h) | cases h)
  · rename_i r hr
    revert h
    cases hg : gate r.state with
    | error x => intro h; (first | (simp only [ex_throw, ex_bind_err] at h; done) | (simp only [ex_throw, ex_bind_err] at h; cases h) | cases h)
    | ok u =>
      intro h
      try simp only [ex_bind_ok, ex_pure] at h
      split at h
      · (first | (simp only [ex_throw, ex_bind_err] at h; done) | (simp only [ex_throw, ex_bind_err] at h; cases h) | cases h)
      · try simp only [ex_bind_ok, ex_pure] at h
        (first | (injection h with h'; subst h') | cases h)
        exact ⟨r, hr, hg, rfl⟩

theorem step_beginRecovery {m n : Model} {i s : Nat} (h : step m (.beginRecovery i s) = .ok n) :
    ∃ r, m.ids i = some r ∧ (r.state = .recoveredLocked ∨ gate r.state = .ok ()) ∧
      n = m.setId i { r with
        state := .recoveredLocked,
        prior := (if r.state == .recoveredLocked then r.prior else some r.state),
        recoveryFrom := some s } := by
  simp only [step] at h
  split at h
  · (first | (simp only [ex_throw, ex_bind_err] at h; done) | (simp only [ex_throw, ex_bind_err] at h; cases h) | cases h)
  · rename_i r hr
    try simp only [ex_bind_ok, ex_pure] at h
    split at h
    · revert h
      cases hg : gate r.state with
      | error x => intro h; (first | (simp only [ex_throw, ex_bind_err] at h; done) | (simp only [ex_throw, ex_bind_err] at h; cases h) | cases h)
      | ok u =>
        intro h
        try simp only [ex_bind_ok, ex_pure] at h
        split at h
        · (first | (simp only [ex_throw, ex_bind_err] at h; done) | (simp only [ex_throw, ex_bind_err] at h; cases h) | cases h)
        · try simp only [ex_bind_ok, ex_pure] at h
          (first | (injection h with h'; subst h') | cases h)
          exact ⟨r, hr, Or.inr hg, rfl⟩
    · rename_i hc
      try simp only [ex_bind_ok, ex_pure] at h
      split at h
      · (first | (simp only [ex_throw, ex_bind_err] at h; done) | (simp only [ex_throw, ex_bind_err] at h; cases h) | cases h)
      · try simp only [ex_bind_ok, ex_pure] at h
        (first | (injection h with h'; subst h') | cases h)
        exact ⟨r, hr, Or.inl (by simpa using hc), rfl⟩

theorem step_reconcile {m n : Model} {i hd : Nat} (h : step m (.reconcile i hd) = .ok n) :
    ∃ r fr pr, m.ids i = some r ∧ r.state = .recoveredLocked ∧ r.recoveryFrom = some fr ∧
      r.prior = some pr ∧ n = m.setId i { r with
        state := (if hd = m.head ∧ hd ≥ fr then pr else State.quarantined), prior := none, recoveryFrom := none } := by
  simp only [step] at h
  split at h
  · (first | (simp only [ex_throw, ex_bind_err] at h; done) | (simp only [ex_throw, ex_bind_err] at h; cases h) | cases h)
  · rename_i r hr
    split at h
    · (first | (simp only [ex_throw, ex_bind_err] at h; done) | (simp only [ex_throw, ex_bind_err] at h; cases h) | cases h)
    · split at h
      · (first | (injection h with h'; subst h') | cases h)
        exact ⟨r, _, _, hr, by assumption, by assumption, by assumption, rfl⟩
      · (first | (simp only [ex_throw, ex_bind_err] at h; done) | (simp only [ex_throw, ex_bind_err] at h; cases h) | cases h)

theorem step_retire {m n : Model} {i : Nat} (h : step m (.retire i) = .ok n) :
    ∃ r, m.ids i = some r ∧ r.state.terminal = false ∧
      n = m.setId i { r with state := .retired, prior := none, recoveryFrom := none } := by
  simp only [step] at h
  split at h
  · (first | (simp only [ex_throw, ex_bind_err] at h; done) | (simp only [ex_throw, ex_bind_err] at h; cases h) | cases h)
  · rename_i r hr
    split at h
    · (first | (simp only [ex_throw, ex_bind_err] at h; done) | (simp only [ex_throw, ex_bind_err] at h; cases h) | cases h)
    · rename_i ht; (first | (injection h with h'; subst h') | cases h); exact ⟨r, hr, by simpa using ht, rfl⟩

theorem step_quarantine {m n : Model} {i : Nat} (h : step m (.quarantine i) = .ok n) :
    ∃ r, (m.ids i).getD { state := .quarantined } = r ∧
      n = m.setId i { r with state := .quarantined, prior := none, recoveryFrom := none } := by
  simp only [step] at h
  (first | (injection h with h'; subst h') | cases h)
  exact ⟨_, rfl, rfl⟩

theorem step_notice {m n : Model} {i f : Nat} (h : step m (.notice i f) = .ok n) :
    ∃ r, (m.ids i).getD { state := .quarantined } = r ∧ n = m.setId i { r with releases := r.releases.insert f } := by
  simp only [step] at h
  (first | (injection h with h'; subst h') | cases h)
  exact ⟨_, rfl, rfl⟩

theorem step_bind {m n : Model} {i c p k : Nat} (h : step m (.bind i c p k) = .ok n) :
    ∃ r, ((m.ids i = some r ∧ r.state = .quarantined) ∨ (m.ids i = none ∧ r = { state := .quarantined })) ∧
      n = bindOk m i c p k r := by
  simp only [step] at h
  split at h
  · rename_i r hr
    split at h
    · (first | (simp only [ex_throw, ex_bind_err] at h; done) | (simp only [ex_throw, ex_bind_err] at h; cases h) | cases h)
    · rename_i hq; (first | (injection h with h'; subst h') | cases h); exact ⟨r, Or.inl ⟨hr, by simpa using hq⟩, rfl⟩
  · rename_i hr; (first | (injection h with h'; subst h') | cases h); exact ⟨_, Or.inr ⟨hr, rfl⟩, rfl⟩

theorem bindOk_cases (m : Model) (i c p k : Nat) (r : Identity) :
    (m.owner (c, p) = none ∧ bindOk m i c p k r =
      ({ m with owner := upd m.owner (c, p) (some i) } : Model).setId i
        { r with keys := r.keys.insert k, slots := r.slots.insert (c, p) }) ∨
    (m.owner (c, p) = some i ∧ bindOk m i c p k r =
      m.setId i { r with keys := r.keys.insert k, slots := r.slots.insert (c, p) }) ∨
    (∃ o, m.owner (c, p) = some o ∧ o ≠ i ∧ bindOk m i c p k r =
      ({ m with contested := m.contested.insert (c, p) } : Model).setId i
        { r with keys := r.keys.insert k, slots := r.slots.insert (c, p) }) := by
  cases ho : m.owner (c, p) with
  | none =>
    refine Or.inl ⟨rfl, ?_⟩
    first | (simp only [bindOk, ho]; done) | (simp only [bindOk, ho]; rfl) | (simp [bindOk, ho]; done) | (unfold bindOk; simp [ho])
  | some o =>
    by_cases hoi : o = i
    · subst hoi
      refine Or.inr (Or.inl ⟨rfl, ?_⟩)
      first | (simp [bindOk, ho]; done) | (unfold bindOk; simp [ho])
    · refine Or.inr (Or.inr ⟨o, rfl, hoi, ?_⟩)
      first | (simp [bindOk, ho, hoi]; done) | (unfold bindOk; simp [ho, hoi])

theorem upd_keep {f : Slot → Option Nat} {s t : Slot} {o i : Nat}
    (hs : f s = some o) (ht : (f t).isSome = false) : upd f t (some i) s = some o := by
  simp only [upd]
  split
  · rename_i h; subst h; rw [hs] at ht; cases ht
  · exact hs

end BQS.Lifecycle
