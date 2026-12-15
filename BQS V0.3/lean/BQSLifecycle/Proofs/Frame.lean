import BQSLifecycle.Proofs.Common
-- ENGINEERING-018 proof candidates: UNCHECKED until compiled locally (Lean 4.37.0).
namespace BQS.Lifecycle

theorem step_owner {m n : Model} {e : Event} (h : step m e = .ok n) {s : Slot} {o : Nat}
    (hs : m.owner s = some o) : n.owner s = some o := by
  cases e with
  | provision j => obtain ⟨_, rfl⟩ := step_provision h; exact hs
  | enroll j c p k =>
    obtain ⟨_, _, _, ho, _, rfl⟩ := step_enroll h
    show upd m.owner (c, p) (some j) s = some o
    exact upd_keep hs ho
  | release j c f => obtain ⟨_, _, _, rfl⟩ := step_release h; exact hs
  | beginRecovery j t => obtain ⟨_, _, _, rfl⟩ := step_beginRecovery h; exact hs
  | reconcile j hd => obtain ⟨_, _, _, _, _, _, _, rfl⟩ := step_reconcile h; exact hs
  | retire j => obtain ⟨_, _, _, rfl⟩ := step_retire h; exact hs
  | quarantine j => obtain ⟨_, _, rfl⟩ := step_quarantine h; exact hs
  | notice j f => obtain ⟨_, _, rfl⟩ := step_notice h; exact hs
  | bind j c p k =>
    obtain ⟨r0, _, rfl⟩ := step_bind h
    rcases bindOk_cases m j c p k r0 with ⟨ho, he⟩ | ⟨_, he⟩ | ⟨_, _, _, he⟩
    · rw [he]; show upd m.owner (c, p) (some j) s = some o; exact upd_keep hs (by simp [ho])
    · rw [he]; exact hs
    · rw [he]; exact hs

theorem S5_ownerPreserved_holds : S5_ownerPreserved := by
  intro m m' e s o h hs
  obtain ⟨n, hn, rfl⟩ := apply_ok h
  exact step_owner hn hs

theorem step_contested {m n : Model} {e : Event} (h : step m e = .ok n) : m.contested ⊆ n.contested := by
  cases e with
  | provision j => obtain ⟨_, rfl⟩ := step_provision h; exact sub_refl
  | enroll j c p k => obtain ⟨_, _, _, _, _, rfl⟩ := step_enroll h; exact sub_refl
  | release j c f => obtain ⟨_, _, _, rfl⟩ := step_release h; exact sub_refl
  | beginRecovery j t => obtain ⟨_, _, _, rfl⟩ := step_beginRecovery h; exact sub_refl
  | reconcile j hd => obtain ⟨_, _, _, _, _, _, _, rfl⟩ := step_reconcile h; exact sub_refl
  | retire j => obtain ⟨_, _, _, rfl⟩ := step_retire h; exact sub_refl
  | quarantine j => obtain ⟨_, _, rfl⟩ := step_quarantine h; exact sub_refl
  | notice j f => obtain ⟨_, _, rfl⟩ := step_notice h; exact sub_refl
  | bind j c p k =>
    obtain ⟨r0, _, rfl⟩ := step_bind h
    rcases bindOk_cases m j c p k r0 with ⟨_, he⟩ | ⟨_, he⟩ | ⟨_, _, _, he⟩
    · rw [he]; exact sub_refl
    · rw [he]; exact sub_refl
    · rw [he]; exact sub_ins

theorem S6_contested_holds : S6_contested := by
  intro m m' e h
  obtain ⟨n, hn, rfl⟩ := apply_ok h
  exact step_contested hn

theorem mono_setId {m : Model} {j i : Nat} {r R : Identity} (hr : m.ids i = some r)
    (hsame : i = j → r.keys ⊆ R.keys ∧ r.slots ⊆ R.slots ∧ r.releases ⊆ R.releases) :
    ∃ r', (m.setId j R).ids i = some r' ∧ r.keys ⊆ r'.keys ∧ r.slots ⊆ r'.slots ∧ r.releases ⊆ r'.releases := by
  by_cases hij : i = j
  · subst hij; exact ⟨R, setId_self _ _ _, hsame rfl⟩
  · exact ⟨r, (setId_other hij).trans hr, sub_refl, sub_refl, sub_refl⟩

theorem step_mono {m n : Model} {e : Event} (h : step m e = .ok n) {i : Nat} {r : Identity}
    (hr : m.ids i = some r) :
    ∃ r', n.ids i = some r' ∧ r.keys ⊆ r'.keys ∧ r.slots ⊆ r'.slots ∧ r.releases ⊆ r'.releases := by
  cases e with
  | provision j =>
    obtain ⟨hj, rfl⟩ := step_provision h
    exact mono_setId hr (fun hij => by subst hij; rw [hj] at hr; cases hr)
  | enroll j c p k =>
    obtain ⟨r0, hr0, _, _, _, rfl⟩ := step_enroll h
    exact mono_setId hr (fun hij => by
      subst hij; rw [hr0] at hr; cases hr; exact ⟨sub_ins, sub_ins, sub_refl⟩)
  | release j c f =>
    obtain ⟨r0, hr0, _, rfl⟩ := step_release h
    exact mono_setId hr (fun hij => by
      subst hij; rw [hr0] at hr; cases hr; exact ⟨sub_refl, sub_refl, sub_ins⟩)
  | beginRecovery j t =>
    obtain ⟨r0, hr0, _, rfl⟩ := step_beginRecovery h
    exact mono_setId hr (fun hij => by
      subst hij; rw [hr0] at hr; cases hr; exact ⟨sub_refl, sub_refl, sub_refl⟩)
  | reconcile j hd =>
    obtain ⟨r0, _, _, hr0, _, _, _, rfl⟩ := step_reconcile h
    exact mono_setId hr (fun hij => by
      subst hij; rw [hr0] at hr; cases hr; exact ⟨sub_refl, sub_refl, sub_refl⟩)
  | retire j =>
    obtain ⟨r0, hr0, _, rfl⟩ := step_retire h
    exact mono_setId hr (fun hij => by
      subst hij; rw [hr0] at hr; cases hr; exact ⟨sub_refl, sub_refl, sub_refl⟩)
  | quarantine j =>
    obtain ⟨R0, hR0, rfl⟩ := step_quarantine h
    exact mono_setId hr (fun hij => by
      subst hij; rw [hr] at hR0; subst hR0; exact ⟨sub_refl, sub_refl, sub_refl⟩)
  | notice j f =>
    obtain ⟨R0, hR0, rfl⟩ := step_notice h
    exact mono_setId hr (fun hij => by
      subst hij; rw [hr] at hR0; subst hR0; exact ⟨sub_refl, sub_refl, sub_ins⟩)
  | bind j c p k =>
    obtain ⟨r0, hcase, rfl⟩ := step_bind h
    rcases bindOk_cases m j c p k r0 with ⟨_, he⟩ | ⟨_, he⟩ | ⟨_, _, _, he⟩ <;> rw [he] <;>
      exact mono_setId hr (fun hij => by
        subst hij
        rcases hcase with ⟨hr0, _⟩ | ⟨hn0, _⟩
        · rw [hr0] at hr; cases hr; exact ⟨sub_ins, sub_ins, sub_refl⟩
        · rw [hn0] at hr; cases hr)

theorem S6_monotone_holds : S6_monotone := by
  intro m m' e i r h hr
  obtain ⟨n, hn, rfl⟩ := apply_ok h
  exact step_mono hn hr

theorem s7_setId {m : Model} {j i : Nat} {r R : Identity} (hr : m.ids i = some r)
    (hsame : i = j → (r.state = .quarantined → R.state = .quarantined) ∧
      (r.state = .retired → R.state = .retired ∨ R.state = .quarantined)) :
    (r.state = .quarantined → ∃ r', (m.setId j R).ids i = some r' ∧ r'.state = .quarantined) ∧
    (r.state = .retired → ∃ r', (m.setId j R).ids i = some r' ∧
      (r'.state = .retired ∨ r'.state = .quarantined)) := by
  by_cases hij : i = j
  · subst hij
    exact ⟨fun hq => ⟨R, setId_self _ _ _, (hsame rfl).1 hq⟩, fun ht => ⟨R, setId_self _ _ _, (hsame rfl).2 ht⟩⟩
  · exact ⟨fun hq => ⟨r, (setId_other hij).trans hr, hq⟩, fun ht => ⟨r, (setId_other hij).trans hr, Or.inl ht⟩⟩

theorem step_terminal {m n : Model} {e : Event} (h : step m e = .ok n) {i : Nat} {r : Identity}
    (hr : m.ids i = some r) :
    (r.state = .quarantined → ∃ r', n.ids i = some r' ∧ r'.state = .quarantined) ∧
    (r.state = .retired → ∃ r', n.ids i = some r' ∧ (r'.state = .retired ∨ r'.state = .quarantined)) := by
  cases e with
  | provision j =>
    obtain ⟨hj, rfl⟩ := step_provision h
    exact s7_setId hr (fun hij => by subst hij; rw [hj] at hr; cases hr)
  | enroll j c p k =>
    obtain ⟨r0, hr0, hg, _, _, rfl⟩ := step_enroll h
    exact s7_setId hr (fun hij => by
      subst hij; rw [hr0] at hr; cases hr
      exact ⟨fun hq => by rw [hq] at hg; cases hg, fun ht => by rw [ht] at hg; cases hg⟩)
  | release j c f =>
    obtain ⟨r0, hr0, hg, rfl⟩ := step_release h
    exact s7_setId hr (fun hij => by
      subst hij; rw [hr0] at hr; cases hr
      exact ⟨fun hq => by rw [hq] at hg; cases hg, fun ht => by rw [ht] at hg; cases hg⟩)
  | beginRecovery j t =>
    obtain ⟨r0, hr0, hc, rfl⟩ := step_beginRecovery h
    exact s7_setId hr (fun hij => by
      subst hij; rw [hr0] at hr; cases hr
      exact ⟨fun hq => by rcases hc with hc | hc <;> rw [hq] at hc <;> cases hc,
             fun ht => by rcases hc with hc | hc <;> rw [ht] at hc <;> cases hc⟩)
  | reconcile j hd =>
    obtain ⟨r0, _, _, hr0, hst, _, _, rfl⟩ := step_reconcile h
    exact s7_setId hr (fun hij => by
      subst hij; rw [hr0] at hr; cases hr
      exact ⟨fun hq => by rw [hq] at hst; cases hst, fun ht => by rw [ht] at hst; cases hst⟩)
  | retire j =>
    obtain ⟨r0, hr0, ht0, rfl⟩ := step_retire h
    exact s7_setId hr (fun hij => by
      subst hij; rw [hr0] at hr; cases hr
      exact ⟨fun hq => by rw [hq] at ht0; cases ht0, fun ht => by rw [ht] at ht0; cases ht0⟩)
  | quarantine j =>
    obtain ⟨R0, _, rfl⟩ := step_quarantine h
    exact s7_setId hr (fun _ => ⟨fun _ => rfl, fun _ => Or.inr rfl⟩)
  | notice j f =>
    obtain ⟨R0, hR0, rfl⟩ := step_notice h
    exact s7_setId hr (fun hij => by
      subst hij; rw [hr] at hR0; subst hR0; exact ⟨fun hq => hq, fun ht => Or.inl ht⟩)
  | bind j c p k =>
    obtain ⟨r0, hcase, rfl⟩ := step_bind h
    rcases bindOk_cases m j c p k r0 with ⟨_, he⟩ | ⟨_, he⟩ | ⟨_, _, _, he⟩ <;> rw [he] <;>
      exact s7_setId hr (fun hij => by
        subst hij
        rcases hcase with ⟨hr0, hq0⟩ | ⟨hn0, _⟩
        · rw [hr0] at hr; cases hr; exact ⟨fun _ => hq0, fun _ => Or.inr hq0⟩
        · rw [hn0] at hr; cases hr)

theorem S7_terminal_holds : S7_terminal := by
  intro m m' e i r h hr
  obtain ⟨n, hn, rfl⟩ := apply_ok h
  exact step_terminal hn hr

end BQS.Lifecycle
