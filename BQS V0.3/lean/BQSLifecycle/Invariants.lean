import BQSLifecycle.Model
/-!
# Structural invariants (ENGINEERING-007) — NOT COMPILED

`theorem` = proof candidate, UNCHECKED (no toolchain). `def ... : Prop` = statement only, no proof.
No placeholder proof terms and no new axioms are used anywhere in this development.
-/
namespace BQS.Lifecycle

/-- S1 candidate: an accepted transition advances `head` by exactly one. -/
theorem apply_head {m m' : Model} {e : Event} (h : apply m e = .ok m') : m'.head = m.head + 1 := by
  unfold apply at h
  cases hs : step m e <;> simp [hs, Except.map] at h
  subst h
  rfl

/-- S2 candidate: a rejection carries no model; it is exactly the rejection of `step`. -/
theorem apply_error {m : Model} {e : Event} {r : Reject} : apply m e = .error r ↔ step m e = .error r := by
  unfold apply
  cases step m e <;> simp [Except.map]

/-- S9 candidate: abstract replay is deterministic. -/
theorem replay_deterministic {es : List Event} {a b : Model}
    (ha : replay es = .ok a) (hb : replay es = .ok b) : a = b := by
  rw [ha] at hb
  exact Except.ok.inj hb

/-- S9 candidate: replay of an extended history is replay followed by one transition. -/
theorem replay_snoc (es : List Event) (e : Event) :
    replay (es ++ [e]) = (replay es).bind (fun m => apply m e) := by
  simp [replay, List.foldlM_append] <;> rfl

/-- Well-formedness (WF1–WF8 of docs/FORMAL-INVARIANT-REGISTER.md; WF7–WF8 added by SUP-LF-02). -/
def WF (m : Model) : Prop :=
  (∀ s o, m.owner s = some o → ∃ r, m.ids o = some r ∧ s ∈ r.slots) ∧
  (∀ i r, m.ids i = some r → r.state ≠ .quarantined → r.keys.length ≤ 1 ∧ ∀ s ∈ r.slots, m.owner s = some i) ∧
  (∀ i r, m.ids i = some r → ∀ s ∈ r.slots, m.owner s = some i ∨ s ∈ m.contested) ∧
  (∀ s ∈ m.contested, (m.owner s).isSome = true) ∧
  (∀ i r, m.ids i = some r →
    (r.state = .recoveredLocked ↔ r.prior.isSome = true) ∧ (r.state = .recoveredLocked ↔ r.recoveryFrom.isSome = true)) ∧
  (∀ i r, m.ids i = some r → r.state = .provisioned → r.slots = [] ∧ r.keys = []) ∧
  (∀ i r, m.ids i = some r → r.prior = none ∨ r.prior = some .provisioned ∨ r.prior = some .enrolled) ∧
  (∀ i r, m.ids i = some r → r.prior = some .provisioned → r.slots = [] ∧ r.keys = [])

/-- S8 base case candidate: the empty model is well formed. -/
theorem wf_empty : WF ({} : Model) := by
  refine ⟨?_, ?_, ?_, ?_, ?_, ?_, ?_, ?_⟩ <;> intros <;> simp_all

/-- S5 (statement only), single transition: a slot owner never changes, for every event including `bind`. -/
def S5_ownerPreserved : Prop :=
  ∀ (m m' : Model) (e : Event) (s : Slot) (o : Nat), apply m e = .ok m' → m.owner s = some o → m'.owner s = some o

/-- S6 (statement only): per-identity metadata and the contested set never shrink in one transition. -/
def S6_monotone : Prop :=
  ∀ (m m' : Model) (e : Event) (i : Nat) (r : Identity), apply m e = .ok m' → m.ids i = some r →
    ∃ r', m'.ids i = some r' ∧ r.keys ⊆ r'.keys ∧ r.slots ⊆ r'.slots ∧ r.releases ⊆ r'.releases

def S6_contested : Prop :=
  ∀ (m m' : Model) (e : Event), apply m e = .ok m' → m.contested ⊆ m'.contested

/-- S7 (statement only): quarantined stays quarantined; retired becomes retired or quarantined. -/
def S7_terminal : Prop :=
  ∀ (m m' : Model) (e : Event) (i : Nat) (r : Identity), apply m e = .ok m' → m.ids i = some r →
    (r.state = .quarantined → ∃ r', m'.ids i = some r' ∧ r'.state = .quarantined) ∧
    (r.state = .retired → ∃ r', m'.ids i = some r' ∧ (r'.state = .retired ∨ r'.state = .quarantined))

/-- S8 (statement only), arbitrary WF models. Without WF7–WF8 this is false (SUP-LF-02 counterexamples). -/
def S8_wfPreserved : Prop :=
  ∀ (m m' : Model) (e : Event), WF m → apply m e = .ok m' → WF m'

/-- S1 lifted to replay (statement only). -/
def S1_replayHead : Prop :=
  ∀ (es : List Event) (m : Model), replay es = .ok m → m.head = es.length

end BQS.Lifecycle

namespace BQS.Lifecycle

/-- Reachable abstract states: results of replay from the empty model (SUP-LF-02). -/
def Reachable (m : Model) : Prop := ∃ es : List Event, replay es = .ok m

/-- S8 (statement only), reachable form: every reachable state is well formed. -/
def S8_reachableWF : Prop := ∀ m : Model, Reachable m → WF m

end BQS.Lifecycle
