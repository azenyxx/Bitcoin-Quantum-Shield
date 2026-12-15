import BQSLifecycle.Invariants
-- ENGINEERING-018 proof candidates: UNCHECKED until compiled locally (Lean 4.37.0).
namespace BQS.Lifecycle

theorem foldlM_nil_ok {m0 m : Model} (h : ([] : List Event).foldlM apply m0 = .ok m) : m0 = m := by
  first
  | exact Except.ok.inj h
  | (simp only [List.foldlM] at h; exact Except.ok.inj h)
  | (cases h; rfl)

theorem foldlM_cons_ok {es : List Event} {e : Event} {m0 m1 m : Model} (ha : apply m0 e = .ok m1)
    (h : (e :: es).foldlM apply m0 = .ok m) : es.foldlM apply m1 = .ok m := by
  first
  | (rw [List.foldlM_cons, ha] at h; exact h)
  | (simp only [List.foldlM, ha] at h; exact h)
  | simpa [List.foldlM, ha] using h

theorem foldlM_cons_err {es : List Event} {e : Event} {m0 m : Model} {x : Reject}
    (ha : apply m0 e = .error x) (h : (e :: es).foldlM apply m0 = .ok m) : False := by
  have h' : (apply m0 e >>= fun s' => List.foldlM apply s' es) = Except.ok m := h
  rw [ha] at h'
  change (Except.error x : Except Reject Model) = Except.ok m at h'
  cases h'

theorem foldlM_head : ∀ (es : List Event) (m0 m : Model),
    es.foldlM apply m0 = .ok m → m.head = m0.head + es.length
  | [], m0, m, h => by
    have h0 := foldlM_nil_ok h
    subst h0
    simp
  | e :: es, m0, m, h => by
    cases ha : apply m0 e with
    | error x => exact (foldlM_cons_err ha h).elim
    | ok m1 =>
      have ih := foldlM_head es m1 m (foldlM_cons_ok ha h)
      have h1 := apply_head ha
      first
      | (rw [ih, h1, List.length_cons]; omega)
      | (simp only [ih, h1, List.length_cons]; omega)
      | (simp [ih, h1]; omega)
      | simp [ih, h1, Nat.add_assoc, Nat.add_comm]

theorem S1_replayHead_holds : S1_replayHead := by
  intro es m h
  have h' := foldlM_head es {} m h
  first
  | (rw [h']; simp)
  | (simp at h'; exact h')

end BQS.Lifecycle
