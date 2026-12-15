import BQSLifecycle.Model
/-!
# Transition table (S3) — NOT COMPILED

The 54 `expected` arms are generated mechanically from the Rust-generated table
evidence/eng-006/LIFECYCLE-TRANSITIONS.md (ENGINEERING-006), not transcribed by hand.
-/
namespace BQS.Lifecycle

inductive Kind where
  | provision | enroll | release | beginRecovery | reconcile | retire | quarantine | notice | bind
  deriving DecidableEq, Repr

inductive Outcome where
  | to (s : State)
  | rej (r : Reject)
  | vanished
  deriving DecidableEq, Repr

def expected : Option State → Kind → Outcome
  | none, .provision => .to .provisioned
  | none, .enroll => .rej .unknown
  | none, .release => .rej .unknown
  | none, .beginRecovery => .rej .unknown
  | none, .reconcile => .rej .unknown
  | none, .retire => .rej .unknown
  | none, .quarantine => .to .quarantined
  | none, .notice => .to .quarantined
  | none, .bind => .to .quarantined
  | some .provisioned, .provision => .rej .alreadyExists
  | some .provisioned, .enroll => .to .enrolled
  | some .provisioned, .release => .rej .notEnrolled
  | some .provisioned, .beginRecovery => .to .recoveredLocked
  | some .provisioned, .reconcile => .rej .notRecovering
  | some .provisioned, .retire => .to .retired
  | some .provisioned, .quarantine => .to .quarantined
  | some .provisioned, .notice => .to .provisioned
  | some .provisioned, .bind => .rej .notQuarantined
  | some .enrolled, .provision => .rej .alreadyExists
  | some .enrolled, .enroll => .to .enrolled
  | some .enrolled, .release => .to .enrolled
  | some .enrolled, .beginRecovery => .to .recoveredLocked
  | some .enrolled, .reconcile => .rej .notRecovering
  | some .enrolled, .retire => .to .retired
  | some .enrolled, .quarantine => .to .quarantined
  | some .enrolled, .notice => .to .enrolled
  | some .enrolled, .bind => .rej .notQuarantined
  | some .recoveredLocked, .provision => .rej .alreadyExists
  | some .recoveredLocked, .enroll => .rej .locked
  | some .recoveredLocked, .release => .rej .locked
  | some .recoveredLocked, .beginRecovery => .to .recoveredLocked
  | some .recoveredLocked, .reconcile => .to .enrolled
  | some .recoveredLocked, .retire => .to .retired
  | some .recoveredLocked, .quarantine => .to .quarantined
  | some .recoveredLocked, .notice => .to .recoveredLocked
  | some .recoveredLocked, .bind => .rej .notQuarantined
  | some .quarantined, .provision => .rej .alreadyExists
  | some .quarantined, .enroll => .rej .terminal
  | some .quarantined, .release => .rej .terminal
  | some .quarantined, .beginRecovery => .rej .terminal
  | some .quarantined, .reconcile => .rej .terminal
  | some .quarantined, .retire => .rej .terminal
  | some .quarantined, .quarantine => .to .quarantined
  | some .quarantined, .notice => .to .quarantined
  | some .quarantined, .bind => .to .quarantined
  | some .retired, .provision => .rej .alreadyExists
  | some .retired, .enroll => .rej .terminal
  | some .retired, .release => .rej .terminal
  | some .retired, .beginRecovery => .rej .terminal
  | some .retired, .reconcile => .rej .terminal
  | some .retired, .retire => .rej .terminal
  | some .retired, .quarantine => .to .quarantined
  | some .retired, .notice => .to .retired
  | some .retired, .bind => .rej .notQuarantined

def build (es : List Event) : Model :=
  match replay es with
  | .ok m => m
  | .error _ => {}

/-- Canonical model with identity 7 in the given state (as in the Rust coverage test). -/
def canon : Option State → Model
  | none => {}
  | some .provisioned => build [.provision 7]
  | some .enrolled => build [.provision 7, .enroll 7 1 0 42]
  | some .recoveredLocked => build [.provision 7, .enroll 7 1 0 42, .beginRecovery 7 2]
  | some .retired => build [.provision 7, .enroll 7 1 0 42, .retire 7]
  | some .quarantined => build [.provision 7, .enroll 7 1 0 42, .quarantine 7]

def canonEvent : Kind → Model → Event
  | .provision, _ => .provision 7
  | .enroll, _ => .enroll 7 1 1 42
  | .release, _ => .release 7 1 100
  | .beginRecovery, m => .beginRecovery 7 m.head
  | .reconcile, m => .reconcile 7 m.head
  | .retire, _ => .retire 7
  | .quarantine, _ => .quarantine 7
  | .notice, _ => .notice 7 100
  | .bind, _ => .bind 7 1 1 42

def outcomeOf : Except Reject Model → Outcome
  | .error r => .rej r
  | .ok n => match n.ids 7 with
    | some r => .to r.state
    | none => .vanished

def allStates : List (Option State) :=
  [none, some .provisioned, some .enrolled, some .recoveredLocked, some .quarantined, some .retired]

def allKinds : List Kind :=
  [.provision, .enroll, .release, .beginRecovery, .reconcile, .retire, .quarantine, .notice, .bind]

def canonCheck : Bool :=
  allStates.all fun s => (match s with | none => (canon s).ids 7 |>.isNone | some st => ((canon s).ids 7).map (·.state) == some st)

def tableCheck : Bool :=
  allStates.all fun s => allKinds.all fun k => outcomeOf (apply (canon s) (canonEvent k (canon s))) == expected s k

/-- Proof candidate (UNCHECKED): the canonical constructions reach their intended states. -/
theorem canon_states : canonCheck = true := by decide

/-- Proof candidate (UNCHECKED), S3: transition semantics agree with the table on all 54 cells. -/
theorem table_agreement : tableCheck = true := by decide

theorem table_cells : allStates.length * allKinds.length = 54 := by decide

end BQS.Lifecycle
