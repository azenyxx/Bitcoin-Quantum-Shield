/-
  BQS V0.2 — CP14 — L-COV: canonical event coverage for the A2 experiment.
  Conditional structural theorem over frozen CP9 modules, imported UNCHANGED:
    A1IncR2              — PO-A1-001 / A1-INC (canonical acceptance predicate F-V02-032, extraction)
    AuthorizationHistory — CP9.4 history events and the W-OBJ / W-DEF clauses (AMB-2)
  STATUS: SOURCE ONLY, NOT MACHINE-CHECKED (no Lean toolchain in the CP14 environment).
  Unresolved canonical semantics are explicit parameters (`A2Sem`) or named premises.
  Win is NOT defined from the events, and the coverage conclusion is NOT a premise.
  No proof holes, no new axiom declarations, no native_decide.
-/
import A1IncR2
import AuthorizationHistory

namespace BQS.CP14
open BQS.CP9

/-- The frozen verifier model: hash interface, post-commitment check (leaf parsing, signature
    verification, lifecycle behaviour) and the rule for other scripts. -/
structure Verifier (S : Type) where
  P     : Params
  post  : S → Tx → List TxOut → Nat → Bool
  other : Tx → List TxOut → Nat → Bool

/-- Unresolved canonical semantics of the A2 experiment. None of them is resolved here.
    `S` is the whole experiment state at output time (history, disclosures, oracle tables). -/
structure A2Sem (S Key Msg : Type) where
  /-- Honest opening of the target root. Depth, sorted branch encoding, odd-node promotion,
      duplicate leaves and root object vs value (AMB-17) remain OPEN. -/
  Honest    : S → Target → Opening → Prop
  /-- Leaf disclosed at output time. AMB-4 (undisclosed branches of a disclosed target) is OPEN. -/
  Disclosed : S → Target → Opening → Prop
  /-- Honest key bound to an honestly opened leaf. -/
  honestKey : S → Target → Opening → Key
  /-- parse_leaf: the key carried by the leaf bytes. -/
  leafKey   : Bytes → Key
  /-- Signature component of the witness. -/
  sigOf     : List Bytes → Bytes
  /-- Abstract signature verification. No security property is assumed. -/
  SigOK     : Key → Msg → Bytes → Prop
  /-- BQSAM v2 message of (tx, spent, index). AMB-8 (excluded fields) is OPEN. -/
  msgOf     : Tx → List TxOut → Nat → Msg
  /-- Owner-signed message under a key: Signed(H). -/
  Signed    : S → Key → Msg → Prop
  /-- Non-authorization clause of OBJ 1.5. AMB-2 / AMB-5 (W-OBJ, W-DEF, granularity) are OPEN. -/
  Unauth    : S → Tx → List TxOut → Nat → List Bytes → Prop

variable {S Key Msg : Type}

/-- Body of the frozen `A1Win` at a fixed input index. -/
def AcceptAt (V : Verifier S) (s : S) (t : Target) (tx : Tx) (w : List Bytes)
    (spent : List TxOut) (j : Nat) : Prop :=
  (tx[j]?).map TxIn.prevout = some t.outpoint ∧ (tx[j]?).map TxIn.witness = some w ∧
  spent[j]? = some ⟨canonicalSpk t.rho, t.value⟩ ∧ verifyAny V.P V.post V.other s tx spent j = true

/-- Canonical A2 win (OBJ 1.5) at input j: the frozen acceptance predicate plus the abstract
    non-authorization clause. Defined independently of E_OPEN / E_HID / E_SIG / E_MSG. -/
def WinAt (V : Verifier S) (Sm : A2Sem S Key Msg) (s : S) (t : Target) (tx : Tx)
    (w : List Bytes) (spent : List TxOut) (j : Nat) : Prop :=
  AcceptAt V s t tx w spent j ∧ Sm.Unauth s tx spent j w

/-! ### CP4C §2 events, all defined on the SAME extracted opening `extract w` (the A1-INC opening) -/
def E_OPEN (V : Verifier S) (Sm : A2Sem S Key Msg) (s : S) (t : Target) (w : List Bytes) : Prop :=
  ∃ o, extract w = some o ∧ h320Accepts V.P t.rho o ∧ ¬ Sm.Honest s t o

def E_HID (Sm : A2Sem S Key Msg) (s : S) (t : Target) (w : List Bytes) : Prop :=
  ∃ o, extract w = some o ∧ Sm.Honest s t o ∧ ¬ Sm.Disclosed s t o

def E_SIG (Sm : A2Sem S Key Msg) (s : S) (t : Target) (tx : Tx) (spent : List TxOut)
    (j : Nat) (w : List Bytes) : Prop :=
  ∃ o, extract w = some o ∧ Sm.Honest s t o ∧ Sm.Disclosed s t o ∧
    Sm.SigOK (Sm.honestKey s t o) (Sm.msgOf tx spent j) (Sm.sigOf w) ∧
    ¬ Sm.Signed s (Sm.honestKey s t o) (Sm.msgOf tx spent j)

def E_MSG (Sm : A2Sem S Key Msg) (s : S) (t : Target) (tx : Tx) (spent : List TxOut)
    (j : Nat) (w : List Bytes) : Prop :=
  ∃ o, extract w = some o ∧ Sm.Honest s t o ∧ Sm.Disclosed s t o ∧
    Sm.Signed s (Sm.honestKey s t o) (Sm.msgOf tx spent j) ∧ Sm.Unauth s tx spent j w

/-! ### Named correspondence premises (REQUIRED, UNRESOLVED) -/
/-- SPEC-SIG (A-SPEC-CONFORMANT, signature step): post-commitment acceptance implies that the
    signature of w verifies under parse_leaf(w[1]) on BQSAM v2 (tx, spent, j). -/
def SpecSigConformant (V : Verifier S) (Sm : A2Sem S Key Msg) : Prop :=
  ∀ (s : S) (tx : Tx) (spent : List TxOut) (j : Nat) (w : List Bytes) (o : Opening),
    V.post s tx spent j = true → (tx[j]?).map TxIn.witness = some w → extract w = some o →
    Sm.SigOK (Sm.leafKey o.leaf) (Sm.msgOf tx spent j) (Sm.sigOf w)

/-- HO-KEY (honest-opening semantics): an honestly opened leaf carries its honest key. -/
def HonestKeyBinding (Sm : A2Sem S Key Msg) : Prop :=
  ∀ (s : S) (t : Target) (o : Opening), Sm.Honest s t o → Sm.leafKey o.leaf = Sm.honestKey s t o

/-! ### Established logical consequences (unconditional) -/
theorem a1Win_of_acceptAt (V : Verifier S) (s : S) (t : Target) (tx : Tx) (w : List Bytes)
    (spent : List TxOut) (j : Nat) (h : AcceptAt V s t tx w spent j) :
    A1Win V.P V.post V.other s t tx w spent := by
  unfold AcceptAt at h
  unfold A1Win
  exact ⟨j, h⟩

/-- Canonical acceptance at the canonical spk forces the post-commitment check. -/
theorem accept_post (V : Verifier S) (s : S) (t : Target) (tx : Tx) (spent : List TxOut) (j : Nat)
    (hs : spent[j]? = some ⟨canonicalSpk t.rho, t.value⟩)
    (hv : verifyAny V.P V.post V.other s tx spent j = true) : V.post s tx spent j = true := by
  unfold verifyAny at hv
  rw [hs] at hv
  cases htx : tx[j]? with
  | none => rw [htx] at hv; simp at hv
  | some inp =>
    rw [htx] at hv
    have hlen : (canonicalSpk t.rho).length = 42 := by simp [canonicalSpk, t.hrho]
    have hb1 : (canonicalSpk t.rho)[1]? = some 0x28 := by simp [canonicalSpk]
    simp only [hlen, hb1, beq_self_eq_true, Bool.and_self, ite_true, Bool.and_eq_true] at hv
    exact hv.2

/-! ### Main result: L-COV, conditional on SPEC-SIG and HO-KEY, uniform in every A2Sem -/
theorem L_COV_conditional (V : Verifier S) (Sm : A2Sem S Key Msg)
    (hspec : SpecSigConformant V Sm) (hkey : HonestKeyBinding Sm)
    (s : S) (t : Target) (tx : Tx) (w : List Bytes) (spent : List TxOut) (j : Nat)
    (hwin : WinAt V Sm s t tx w spent j) :
    E_OPEN V Sm s t w ∨ E_HID Sm s t w ∨ E_SIG Sm s t tx spent j w ∨ E_MSG Sm s t tx spent j w := by
  unfold WinAt at hwin
  obtain ⟨hacc, hun⟩ := hwin
  have ha1 := a1Win_of_acceptAt V s t tx w spent j hacc
  unfold AcceptAt at hacc
  obtain ⟨_hp, hw, hs, hv⟩ := hacc
  obtain ⟨o, hext, ho⟩ := PO_A1_001_A1_INC V.P V.post V.other s t tx w spent ha1
  unfold E_OPEN E_HID E_SIG E_MSG
  rcases Classical.em (Sm.Honest s t o) with hH | hH
  · rcases Classical.em (Sm.Disclosed s t o) with hD | hD
    · have hpost := accept_post V s t tx spent j hs hv
      have hsig := hspec s tx spent j w o hpost hw hext
      rw [hkey s t o hH] at hsig
      rcases Classical.em (Sm.Signed s (Sm.honestKey s t o) (Sm.msgOf tx spent j)) with hS | hS
      · exact Or.inr (Or.inr (Or.inr ⟨o, hext, hH, hD, hS, hun⟩))
      · exact Or.inr (Or.inr (Or.inl ⟨o, hext, hH, hD, hsig, hS⟩))
    · exact Or.inr (Or.inl ⟨o, hext, hH, hD⟩)
  · exact Or.inl ⟨o, hext, ho, hH⟩

/-! ### AMB-2 correspondence: the two CP9.4 readings as instances of `Unauth` (none adopted) -/
def unauthObj (H : S → BQS.CP9.Auth.Hist Tx (List TxOut) Bytes Key Msg) :
    S → Tx → List TxOut → Nat → List Bytes → Prop :=
  fun s tx _ _ _ => ¬ BQS.CP9.Auth.AuthTx (H s) tx

def unauthDef (H : S → BQS.CP9.Auth.Hist Tx (List TxOut) Bytes Key Msg) :
    S → Tx → List TxOut → Nat → List Bytes → Prop :=
  fun s tx spent j w => ¬ BQS.CP9.Auth.SignedTuple (H s) ⟨tx, spent, j, w.getD 1 []⟩

/-! ### Non-vacuity: both premises are jointly satisfiable (a satisfiability witness, not a qualification) -/
def demoSem (S : Type) : A2Sem S Bytes Unit where
  Honest _ _ _ := True
  Disclosed _ _ _ := True
  honestKey _ _ o := o.leaf
  leafKey l := l
  sigOf _ := []
  SigOK _ _ _ := True
  msgOf _ _ _ := ()
  Signed _ _ _ := False
  Unauth _ _ _ _ _ := True

theorem demoSem_premises (V : Verifier S) :
    SpecSigConformant V (demoSem S) ∧ HonestKeyBinding (demoSem S) := by
  constructor
  · intro _ _ _ _ _ _ _ _ _
    trivial
  · intro _ _ _ _
    rfl

end BQS.CP14
