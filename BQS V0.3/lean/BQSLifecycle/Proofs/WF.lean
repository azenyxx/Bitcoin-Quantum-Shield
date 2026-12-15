import BQSLifecycle.Proofs.Common
import BQSLifecycle.Proofs.Replay
-- ENGINEERING-018 proof candidates: UNCHECKED until compiled locally (Lean 4.37.0).
namespace BQS.Lifecycle

theorem wf_setId_old {m : Model} {j : Nat} {r R : Identity} (hwf : WF m) (hr : m.ids j = some r)
    (hk : R.keys = r.keys) (hs : R.slots = r.slots) (h2 : R.state ≠ .quarantined → r.state ≠ .quarantined)
    (h5 : (R.state = .recoveredLocked ↔ R.prior.isSome = true) ∧
      (R.state = .recoveredLocked ↔ R.recoveryFrom.isSome = true))
    (h6 : R.state = .provisioned → R.slots = [] ∧ R.keys = [])
    (h7 : R.prior = none ∨ R.prior = some .provisioned ∨ R.prior = some .enrolled)
    (h8 : R.prior = some .provisioned → R.slots = [] ∧ R.keys = []) : WF (m.setId j R) := by
  obtain ⟨w1, w2, w3, w4, w5, w6, w7, w8⟩ := hwf
  refine ⟨?_, ?_, ?_, ?_, ?_, ?_, ?_, ?_⟩
  · intro s o ho
    obtain ⟨r1, hr1, hs1⟩ := w1 s o ho
    by_cases hoj : o = j
    · subst hoj; rw [hr] at hr1; cases hr1
      exact ⟨R, setId_self _ _ _, by rw [hs]; exact hs1⟩
    · exact ⟨r1, (setId_other hoj).trans hr1, hs1⟩
  · intro i r' hi hq
    rcases ids_setId_cases hi with ⟨rfl, rfl⟩ | ⟨_, hi'⟩
    · obtain ⟨hl, ho⟩ := w2 _ _ hr (h2 hq)
      rw [hk, hs]; exact ⟨hl, ho⟩
    · exact w2 i r' hi' hq
  · intro i r' hi s hs'
    rcases ids_setId_cases hi with ⟨rfl, rfl⟩ | ⟨_, hi'⟩
    · rw [hs] at hs'; exact w3 _ _ hr s hs'
    · exact w3 i r' hi' s hs'
  · exact w4
  all_goals
    intro i r' hi
    rcases ids_setId_cases hi with ⟨rfl, rfl⟩ | ⟨_, hi'⟩
    · assumption
    · first | exact w5 i r' hi' | exact w6 i r' hi' | exact w7 i r' hi' | exact w8 i r' hi'

theorem wf_setId_new {m : Model} {j : Nat} {R : Identity} (hwf : WF m) (hj : m.ids j = none)
    (hk : R.keys = []) (hs : R.slots = [])
    (h5 : (R.state = .recoveredLocked ↔ R.prior.isSome = true) ∧
      (R.state = .recoveredLocked ↔ R.recoveryFrom.isSome = true))
    (h6 : R.state = .provisioned → R.slots = [] ∧ R.keys = [])
    (h7 : R.prior = none ∨ R.prior = some .provisioned ∨ R.prior = some .enrolled)
    (h8 : R.prior = some .provisioned → R.slots = [] ∧ R.keys = []) : WF (m.setId j R) := by
  obtain ⟨w1, w2, w3, w4, w5, w6, w7, w8⟩ := hwf
  refine ⟨?_, ?_, ?_, ?_, ?_, ?_, ?_, ?_⟩
  · intro s o ho
    obtain ⟨r1, hr1, hs1⟩ := w1 s o ho
    by_cases hoj : o = j
    · subst hoj; rw [hj] at hr1; cases hr1
    · exact ⟨r1, (setId_other hoj).trans hr1, hs1⟩
  · intro i r' hi hq
    rcases ids_setId_cases hi with ⟨rfl, rfl⟩ | ⟨_, hi'⟩
    · rw [hk, hs]; exact ⟨Nat.zero_le _, fun s hs' => by cases hs'⟩
    · exact w2 i r' hi' hq
  · intro i r' hi s hs'
    rcases ids_setId_cases hi with ⟨rfl, rfl⟩ | ⟨_, hi'⟩
    · rw [hs] at hs'; cases hs'
    · exact w3 i r' hi' s hs'
  · exact w4
  all_goals
    intro i r' hi
    rcases ids_setId_cases hi with ⟨rfl, rfl⟩ | ⟨_, hi'⟩
    · assumption
    · first | exact w5 i r' hi' | exact w6 i r' hi' | exact w7 i r' hi' | exact w8 i r' hi'

theorem wf_enroll {m : Model} {j c p k : Nat} {r : Identity} (hwf : WF m) (hr : m.ids j = some r)
    (hg : gate r.state = .ok ()) (ho : (m.owner (c, p)).isSome = false)
    (hk : r.keys.any (fun x => x != k) = false) :
    WF { (m.setId j { r with keys := r.keys.insert k, slots := r.slots.insert (c, p), state := .enrolled })
         with owner := upd m.owner (c, p) (some j) } := by
  obtain ⟨w1, w2, w3, w4, w5, w6, w7, w8⟩ := hwf
  have hnq : r.state ≠ .quarantined := by intro h; rw [h] at hg; cases hg
  have hnrl : r.state ≠ .recoveredLocked := by intro h; rw [h] at hg; cases hg
  have hown : ∀ s ∈ r.slots.insert (c, p), upd m.owner (c, p) (some j) s = some j := by
    intro s hs
    rcases mem_ins_cases hs with rfl | hs
    · simp [upd]
    · exact upd_keep ((w2 j r hr hnq).2 s hs) ho
  refine ⟨?_, ?_, ?_, ?_, ?_, ?_, ?_, ?_⟩
  · intro s o hso
    change upd m.owner (c, p) (some j) s = some o at hso
    by_cases hsc : s = (c, p)
    · subst hsc
      have hoj : j = o := by simpa [upd] using hso
      subst hoj
      exact ⟨_, setId_self _ _ _, mem_ins_self _ _⟩
    · have hso' : m.owner s = some o := by simpa [upd, hsc] using hso
      obtain ⟨r1, hr1, hs1⟩ := w1 s o hso'
      by_cases hoj : o = j
      · subst hoj; rw [hr] at hr1; cases hr1
        exact ⟨_, setId_self _ _ _, mem_ins_of_mem hs1⟩
      · exact ⟨r1, (setId_other hoj).trans hr1, hs1⟩
  · intro i r' hi hq
    rcases ids_setId_cases hi with ⟨rfl, rfl⟩ | ⟨_, hi'⟩
    · exact ⟨keys_ins_len (w2 _ _ hr hnq).1 hk, hown⟩
    · obtain ⟨hl, hos⟩ := w2 i r' hi' hq
      exact ⟨hl, fun s hs => upd_keep (hos s hs) ho⟩
  · intro i r' hi s hs
    rcases ids_setId_cases hi with ⟨rfl, rfl⟩ | ⟨_, hi'⟩
    · exact Or.inl (hown s hs)
    · rcases w3 i r' hi' s hs with h | h
      · exact Or.inl (upd_keep h ho)
      · exact Or.inr h
  · intro s hs
    have h4 := w4 s hs
    show (upd m.owner (c, p) (some j) s).isSome = true
    cases hx : m.owner s with
    | none => rw [hx] at h4; cases h4
    | some o => simp [upd_keep hx ho]
  · intro i r' hi; rcases ids_setId_cases hi with ⟨rfl, rfl⟩ | ⟨_, hi'⟩
    · exact ⟨iff_of_false (by decide) (fun h => hnrl ((w5 _ _ hr).1.mpr h)),
        iff_of_false (by decide) (fun h => hnrl ((w5 _ _ hr).2.mpr h))⟩
    · exact w5 i r' hi'
  · intro i r' hi; rcases ids_setId_cases hi with ⟨rfl, rfl⟩ | ⟨_, hi'⟩
    · intro h; cases h
    · exact w6 i r' hi'
  · intro i r' hi; rcases ids_setId_cases hi with ⟨rfl, rfl⟩ | ⟨_, hi'⟩
    · exact w7 _ _ hr
    · exact w7 i r' hi'
  · intro i r' hi; rcases ids_setId_cases hi with ⟨rfl, rfl⟩ | ⟨_, hi'⟩
    · intro h
      have hp : r.prior = some .provisioned := h
      exact absurd ((w5 _ _ hr).1.mpr (by simp [hp])) hnrl
    · exact w8 i r' hi'

theorem wf_bind_core {m : Model} {j c p k : Nat} {r0 : Identity} (O : Slot → Option Nat) (C : List Slot)
    (hwf : WF m)
    (hcase : (m.ids j = some r0 ∧ r0.state = .quarantined) ∨ (m.ids j = none ∧ r0 = { state := .quarantined }))
    (hOk : ∀ s o, m.owner s = some o → O s = some o)
    (hOn : ∀ s o, O s = some o → m.owner s = some o ∨ (s = (c, p) ∧ o = j))
    (hCk : ∀ s ∈ m.contested, s ∈ C) (hCn : ∀ s ∈ C, s ∈ m.contested ∨ s = (c, p))
    (hcp : O (c, p) = some j ∨ (c, p) ∈ C) (hcpS : (c, p) ∈ C → (O (c, p)).isSome = true) :
    WF (({ m with owner := O, contested := C } : Model).setId j
      { r0 with keys := r0.keys.insert k, slots := r0.slots.insert (c, p) }) := by
  obtain ⟨w1, w2, w3, w4, w5, w6, w7, w8⟩ := hwf
  have hq0 : r0.state = .quarantined := by
    rcases hcase with ⟨_, h⟩ | ⟨_, rfl⟩
    · exact h
    · rfl
  have hp0 : r0.prior = none ∧ r0.recoveryFrom = none := by
    rcases hcase with ⟨h, _⟩ | ⟨_, rfl⟩
    · have h5 := w5 _ _ h
      rw [hq0] at h5
      constructor
      · cases hx : r0.prior with
        | none => rfl
        | some _ => exact absurd (h5.1.mpr (by simp [hx])) (by decide)
      · cases hx : r0.recoveryFrom with
        | none => rfl
        | some _ => exact absurd (h5.2.mpr (by simp [hx])) (by decide)
    · exact ⟨rfl, rfl⟩
  have hcov : ∀ s ∈ r0.slots, m.owner s = some j ∨ s ∈ m.contested := by
    rcases hcase with ⟨h, _⟩ | ⟨_, rfl⟩
    · exact w3 _ _ h
    · intro s hs; cases hs
  have hpt : ∀ s, m.owner s = some j → s ∈ r0.slots := by
    intro s hs
    obtain ⟨r1, hr1, hs1⟩ := w1 s j hs
    rcases hcase with ⟨h, _⟩ | ⟨h, _⟩
    · rw [h] at hr1; cases hr1; exact hs1
    · rw [h] at hr1; cases hr1
  refine ⟨?_, ?_, ?_, ?_, ?_, ?_, ?_, ?_⟩
  · intro s o hso
    rcases hOn s o hso with hm | ⟨rfl, rfl⟩
    · obtain ⟨r1, hr1, hs1⟩ := w1 s o hm
      by_cases hoj : o = j
      · subst hoj; exact ⟨_, setId_self _ _ _, mem_ins_of_mem (hpt s hm)⟩
      · exact ⟨r1, (setId_other hoj).trans hr1, hs1⟩
    · exact ⟨_, setId_self _ _ _, mem_ins_self _ _⟩
  · intro i r' hi hq
    rcases ids_setId_cases hi with ⟨rfl, rfl⟩ | ⟨_, hi'⟩
    · exact absurd hq0 hq
    · obtain ⟨hl, hos⟩ := w2 i r' hi' hq
      exact ⟨hl, fun s hs => hOk s i (hos s hs)⟩
  · intro i r' hi s hs
    rcases ids_setId_cases hi with ⟨rfl, rfl⟩ | ⟨_, hi'⟩
    · rcases mem_ins_cases hs with rfl | hs0
      · rcases hcp with h | h
        · exact Or.inl h
        · exact Or.inr h
      · rcases hcov s hs0 with h | h
        · exact Or.inl (hOk s _ h)
        · exact Or.inr (hCk s h)
    · rcases w3 i r' hi' s hs with h | h
      · exact Or.inl (hOk s i h)
      · exact Or.inr (hCk s h)
  · intro s hs
    rcases hCn s hs with h | rfl
    · have h4 := w4 s h
      cases hx : m.owner s with
      | none => rw [hx] at h4; cases h4
      | some o => show (O s).isSome = true; simp [hOk s o hx]
    · exact hcpS hs
  · intro i r' hi; rcases ids_setId_cases hi with ⟨rfl, rfl⟩ | ⟨_, hi'⟩
    · show (r0.state = .recoveredLocked ↔ r0.prior.isSome = true) ∧
        (r0.state = .recoveredLocked ↔ r0.recoveryFrom.isSome = true)
      rw [hq0, hp0.1, hp0.2]
      exact ⟨iff_of_false (by decide) (by decide), iff_of_false (by decide) (by decide)⟩
    · exact w5 i r' hi'
  · intro i r' hi; rcases ids_setId_cases hi with ⟨rfl, rfl⟩ | ⟨_, hi'⟩
    · intro h; exact absurd (hq0.symm.trans h) (by decide)
    · exact w6 i r' hi'
  · intro i r' hi; rcases ids_setId_cases hi with ⟨rfl, rfl⟩ | ⟨_, hi'⟩
    · exact Or.inl hp0.1
    · exact w7 i r' hi'
  · intro i r' hi; rcases ids_setId_cases hi with ⟨rfl, rfl⟩ | ⟨_, hi'⟩
    · intro h
      have h' : r0.prior = some .provisioned := h
      rw [hp0.1] at h'; cases h'
    · exact w8 i r' hi'

theorem wf_bind {m : Model} {j c p k : Nat} {r0 : Identity} (hwf : WF m)
    (hcase : (m.ids j = some r0 ∧ r0.state = .quarantined) ∨ (m.ids j = none ∧ r0 = { state := .quarantined })) :
    WF (bindOk m j c p k r0) := by
  rcases bindOk_cases m j c p k r0 with ⟨ho, he⟩ | ⟨ho, he⟩ | ⟨o, ho, _, he⟩
  · rw [he]
    refine wf_bind_core (upd m.owner (c, p) (some j)) m.contested hwf hcase ?_ ?_ ?_ ?_ ?_ ?_
    · intro s o hs; exact upd_keep hs (by simp [ho])
    · intro s o hs
      simp only [upd] at hs
      split at hs
      · rename_i h; exact Or.inr ⟨h, (Option.some.inj hs).symm⟩
      · exact Or.inl hs
    · intro s hs; exact hs
    · intro s hs; exact Or.inl hs
    · left; simp [upd]
    · intro _; simp [upd]
  · rw [he]
    refine wf_bind_core m.owner m.contested hwf hcase ?_ ?_ ?_ ?_ ?_ ?_
    · intro s o hs; exact hs
    · intro s o hs; exact Or.inl hs
    · intro s hs; exact hs
    · intro s hs; exact Or.inl hs
    · exact Or.inl ho
    · intro _; simp [ho]
  · rw [he]
    refine wf_bind_core m.owner (m.contested.insert (c, p)) hwf hcase ?_ ?_ ?_ ?_ ?_ ?_
    · intro s o hs; exact hs
    · intro s o hs; exact Or.inl hs
    · intro s hs; exact mem_ins_of_mem hs
    · intro s hs
      rcases mem_ins_cases hs with h | h
      · exact Or.inr h
      · exact Or.inl h
    · exact Or.inr (mem_ins_self _ _)
    · intro _; simp [ho]

theorem step_wf {m n : Model} {e : Event} (hwf : WF m) (h : step m e = .ok n) : WF n := by
  have hw := hwf
  obtain ⟨_, _, _, _, w5, w6, w7, w8⟩ := hw
  cases e with
  | provision j =>
    obtain ⟨hj, rfl⟩ := step_provision h
    exact wf_setId_new hwf hj rfl rfl ⟨iff_of_false (by decide) (by decide), iff_of_false (by decide) (by decide)⟩
      (fun _ => ⟨rfl, rfl⟩) (Or.inl rfl) (fun h => by cases h)
  | enroll j c p k =>
    obtain ⟨r, hr, hg, ho, hk, rfl⟩ := step_enroll h
    exact wf_enroll hwf hr hg ho hk
  | release j c f =>
    obtain ⟨r, hr, _, rfl⟩ := step_release h
    exact wf_setId_old hwf hr rfl rfl (fun hq => hq) (w5 _ _ hr) (w6 _ _ hr) (w7 _ _ hr) (w8 _ _ hr)
  | beginRecovery j s =>
    obtain ⟨r, hr, hc, rfl⟩ := step_beginRecovery h
    generalize hP : (if r.state == .recoveredLocked then r.prior else some r.state) = P
    have hPs : P.isSome = true := by
      rw [← hP]; split
      · rename_i hc'; exact (w5 _ _ hr).1.mp (by simpa using hc')
      · rfl
    have hP7 : P = none ∨ P = some .provisioned ∨ P = some .enrolled := by
      rw [← hP]; split
      · exact w7 _ _ hr
      · rename_i hc'
        have hg : gate r.state = .ok () := by
          rcases hc with hc | hc
          · exact absurd (by simp [hc]) hc'
          · exact hc
        revert hg hc'
        cases r.state <;> intro hg hc' <;>
          first
          | exact Or.inr (Or.inl rfl)
          | exact Or.inr (Or.inr rfl)
          | cases hg
          | exact absurd (by decide) hc'
    have hP8 : P = some .provisioned → r.slots = [] ∧ r.keys = [] := by
      rw [← hP]; split
      · exact w8 _ _ hr
      · intro h6; exact w6 _ _ hr (Option.some.inj h6)
    exact wf_setId_old hwf hr rfl rfl
      (fun _ hq => by rcases hc with hc | hc <;> rw [hq] at hc <;> cases hc)
      ⟨iff_of_true rfl hPs, iff_of_true rfl rfl⟩ (fun h => by cases h) hP7 hP8
  | reconcile j hd =>
    obtain ⟨r, fr, pr, hr, hst, _, hpr, rfl⟩ := step_reconcile h
    generalize hS : (if hd = m.head ∧ hd ≥ fr then pr else State.quarantined) = S
    have hS' : S = pr ∨ S = .quarantined := by rw [← hS]; split <;> simp
    have hp7 : pr = .provisioned ∨ pr = .enrolled := by
      rcases w7 _ _ hr with h7 | h7 | h7 <;> rw [hpr] at h7
      · cases h7
      · exact Or.inl (Option.some.inj h7)
      · exact Or.inr (Option.some.inj h7)
    have hSrl : S ≠ .recoveredLocked := by
      rcases hS' with rfl | rfl
      · rcases hp7 with rfl | rfl <;> decide
      · decide
    exact wf_setId_old hwf hr rfl rfl (fun _ hq => by rw [hq] at hst; cases hst)
      ⟨iff_of_false hSrl (by decide), iff_of_false hSrl (by decide)⟩
      (fun h6 => by
        have h6' : S = .provisioned := h6
        rcases hS' with h | h <;> rw [h] at h6'
        · subst h6'; exact w8 _ _ hr hpr
        · cases h6')
      (Or.inl rfl) (fun h => by cases h)
  | retire j =>
    obtain ⟨r, hr, ht, rfl⟩ := step_retire h
    exact wf_setId_old hwf hr rfl rfl (fun _ hq => by rw [hq] at ht; cases ht)
      ⟨iff_of_false (by decide) (by decide), iff_of_false (by decide) (by decide)⟩
      (fun h => by cases h) (Or.inl rfl) (fun h => by cases h)
  | quarantine j =>
    obtain ⟨R0, hR0, rfl⟩ := step_quarantine h
    cases hj : m.ids j with
    | none =>
      rw [hj] at hR0; subst hR0
      exact wf_setId_new hwf hj rfl rfl
        ⟨iff_of_false (by decide) (by decide), iff_of_false (by decide) (by decide)⟩
        (fun h => by cases h) (Or.inl rfl) (fun h => by cases h)
    | some r =>
      rw [hj] at hR0; subst hR0
      exact wf_setId_old hwf hj rfl rfl (fun hq => (hq rfl).elim)
        ⟨iff_of_false (by decide) (by decide), iff_of_false (by decide) (by decide)⟩
        (fun h => by cases h) (Or.inl rfl) (fun h => by cases h)
  | notice j f =>
    obtain ⟨R0, hR0, rfl⟩ := step_notice h
    cases hj : m.ids j with
    | none =>
      rw [hj] at hR0; subst hR0
      exact wf_setId_new hwf hj rfl rfl
        ⟨iff_of_false (by decide) (by decide), iff_of_false (by decide) (by decide)⟩
        (fun h => by cases h) (Or.inl rfl) (fun h => by cases h)
    | some r =>
      rw [hj] at hR0; subst hR0
      exact wf_setId_old hwf hj rfl rfl (fun hq => hq) (w5 _ _ hj) (w6 _ _ hj) (w7 _ _ hj) (w8 _ _ hj)
  | bind j c p k =>
    obtain ⟨r0, hcase, rfl⟩ := step_bind h
    exact wf_bind hwf hcase

theorem wf_head {n : Model} (h : WF n) (x : Nat) : WF { n with head := x } := by
  obtain ⟨w1, w2, w3, w4, w5, w6, w7, w8⟩ := h
  exact ⟨w1, w2, w3, w4, w5, w6, w7, w8⟩

theorem S8_wfPreserved_holds : S8_wfPreserved := by
  intro m m' e hwf h
  obtain ⟨n, hn, rfl⟩ := apply_ok h
  exact wf_head (step_wf hwf hn) _

theorem foldlM_wf : ∀ (es : List Event) (m0 m : Model), WF m0 → es.foldlM apply m0 = .ok m → WF m
  | [], m0, m, hw, h => by
    have h0 := foldlM_nil_ok h
    subst h0; exact hw
  | e :: es, m0, m, hw, h => by
    cases ha : apply m0 e with
    | error x => exact (foldlM_cons_err ha h).elim
    | ok m1 => exact foldlM_wf es m1 m (S8_wfPreserved_holds m0 m1 e hw ha) (foldlM_cons_ok ha h)

theorem S8_reachableWF_holds : S8_reachableWF := by
  intro m hm
  obtain ⟨es, h⟩ := hm
  exact foldlM_wf es {} m wf_empty h

end BQS.Lifecycle
