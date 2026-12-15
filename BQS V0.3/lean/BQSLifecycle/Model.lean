/-!
# BQS C2-EXP-1 abstract lifecycle model (ENGINEERING-007)

Pure transition semantics mirroring `rust/bqs-c2-lifecycle/src/model.rs` (ENGINEERING-006).
Synthetic abstract metadata only. NOT COMPILED: no Lean toolchain was available.
Sets are lists with `List.insert`; `ids` and `owner` are total functions.
-/
namespace BQS.Lifecycle

inductive State where
  | provisioned | enrolled | recoveredLocked | quarantined | retired
  deriving DecidableEq, Repr

def State.terminal : State → Bool
  | .quarantined => true
  | .retired => true
  | _ => false

abbrev Slot := Nat × Nat

inductive Event where
  | provision (id : Nat)
  | enroll (id commitment position key : Nat)
  | release (id commitment frame : Nat)
  | beginRecovery (id snapshot : Nat)
  | reconcile (id head : Nat)
  | retire (id : Nat)
  | quarantine (id : Nat)
  | notice (id frame : Nat)
  | bind (id commitment position key : Nat)
  deriving DecidableEq, Repr

inductive Reject where
  | alreadyExists | unknown | notEnrolled | slotOccupied | keyConflict
  | locked | terminal | notRecovering | snapshotSeq | notQuarantined
  deriving DecidableEq, Repr

structure Identity where
  state : State
  keys : List Nat := []
  slots : List Slot := []
  releases : List Nat := []
  prior : Option State := none
  recoveryFrom : Option Nat := none

structure Model where
  head : Nat := 0
  ids : Nat → Option Identity := fun _ => none
  owner : Slot → Option Nat := fun _ => none
  contested : List Slot := []

def upd {α β : Type} [DecidableEq α] (f : α → β) (a : α) (b : β) : α → β :=
  fun x => if x = a then b else f x

def Model.setId (m : Model) (i : Nat) (r : Identity) : Model :=
  { m with ids := upd m.ids i (some r) }

def gate : State → Except Reject Unit
  | .quarantined => .error .terminal
  | .retired => .error .terminal
  | .recoveredLocked => .error .locked
  | _ => .ok ()

/-- Merge-only `bind`: the first owner keeps a slot; a second claimant makes it contested. -/
def bindOk (m : Model) (i c p k : Nat) (r : Identity) : Model :=
  let s : Slot := (c, p)
  let m1 : Model :=
    match m.owner s with
    | none => { m with owner := upd m.owner s (some i) }
    | some o => if o = i then m else { m with contested := m.contested.insert s }
  m1.setId i { r with keys := r.keys.insert k, slots := r.slots.insert s }

/-- One transition without the head increment. Every check precedes construction of the result. -/
def step (m : Model) : Event → Except Reject Model
  | .provision i =>
    match m.ids i with
    | some _ => .error .alreadyExists
    | none => .ok (m.setId i { state := .provisioned })
  | .enroll i c p k =>
    match m.ids i with
    | none => .error .unknown
    | some r => do
      gate r.state
      if (m.owner (c, p)).isSome then throw .slotOccupied
      if r.keys.any (· != k) then throw .keyConflict
      let r' : Identity := { r with keys := r.keys.insert k, slots := r.slots.insert (c, p), state := .enrolled }
      pure { (m.setId i r') with owner := upd m.owner (c, p) (some i) }
  | .release i c f =>
    match m.ids i with
    | none => .error .unknown
    | some r => do
      gate r.state
      if r.state != .enrolled || !(r.slots.any fun s => s.1 == c) then throw .notEnrolled
      pure (m.setId i { r with releases := r.releases.insert f })
  | .beginRecovery i s =>
    match m.ids i with
    | none => .error .unknown
    | some r => do
      if r.state != .recoveredLocked then gate r.state
      if s > m.head then throw .snapshotSeq
      let pr := if r.state == .recoveredLocked then r.prior else some r.state
      pure (m.setId i { r with state := .recoveredLocked, prior := pr, recoveryFrom := some s })
  | .reconcile i h =>
    match m.ids i with
    | none => .error .unknown
    | some r =>
      if r.state.terminal then .error .terminal
      else
        match r.state, r.recoveryFrom, r.prior with
        | .recoveredLocked, some fr, some pr =>
          let st := if h = m.head ∧ h ≥ fr then pr else State.quarantined
          .ok (m.setId i { r with state := st, prior := none, recoveryFrom := none })
        | _, _, _ => .error .notRecovering
  | .retire i =>
    match m.ids i with
    | none => .error .unknown
    | some r =>
      if r.state.terminal then .error .terminal
      else .ok (m.setId i { r with state := .retired, prior := none, recoveryFrom := none })
  | .quarantine i =>
    let r := (m.ids i).getD { state := .quarantined }
    .ok (m.setId i { r with state := .quarantined, prior := none, recoveryFrom := none })
  | .notice i f =>
    let r := (m.ids i).getD { state := .quarantined }
    .ok (m.setId i { r with releases := r.releases.insert f })
  | .bind i c p k =>
    match m.ids i with
    | some r => if r.state != .quarantined then .error .notQuarantined else .ok (bindOk m i c p k r)
    | none => .ok (bindOk m i c p k { state := .quarantined })

/-- Accepted transitions advance `head` by one; rejections return no model (atomic by purity). -/
def apply (m : Model) (e : Event) : Except Reject Model :=
  Except.map (fun n => { n with head := m.head + 1 }) (step m e)

/-- Abstract replay from the empty model. -/
def replay (es : List Event) : Except Reject Model :=
  es.foldlM apply {}

end BQS.Lifecycle
