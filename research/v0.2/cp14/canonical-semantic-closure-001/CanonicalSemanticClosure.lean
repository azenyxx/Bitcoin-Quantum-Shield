/-
  BQS V0.2 — CP14.1 — Canonical semantic closure of the L_COV_conditional premises.
  Imports CanonicalCoverage (CP14, owner-verified M2) and, through it, the frozen CP9 modules
  A1IncR2, BQSAMV2Serialization and AuthorizationHistory. Nothing imported is modified.
  STATUS: SOURCE ONLY. Not compiled in CP14.1 (no Lean toolchain); owner verification required.
  Layers kept distinct:
    specification level : `specPost` (CP3A C3 ordering: commitment, then parse_leaf, then pq::verify)
    abstract semantics  : `parse`, `vrfy`, `mkLeaf`, `life` are parameters, with no algorithm or security property
    implementation      : Rust refinement of `specPost` and of the leaf codec is NOT claimed
    cryptography        : no hash injectivity, collision resistance or unforgeability is used
  No proof holes, no axiom declarations.
-/
import CanonicalCoverage

namespace BQS.CP14.Closure
open BQS.CP9
open BQS.CP14

variable {S Key Msg : Type}

abbrev AHist (Key Msg : Type) := BQS.CP9.Auth.Hist Tx (List TxOut) Bytes Key Msg
abbrev ATuple := BQS.CP9.Auth.Tuple Tx (List TxOut) Bytes

/-! ## WP1 — SPEC-SIG: the specification-level post-commitment check -/

/-- parse_leaf(w[1]) followed by pq::verify(pk, m, w[0]). The leaf is read through the frozen
    `extract`, the same opening that A1-INC returns. -/
def sigCheckW (parse : Bytes → Option Key) (vrfy : Key → Msg → Bytes → Bool) (m : Msg)
    (w : List Bytes) : Bool :=
  match extract w with
  | some o =>
    match parse o.leaf with
    | some k => vrfy k m (w.headD [])
    | none => false
  | none => false

/-- Specification post-commitment predicate: signature step on BQSAM v2 (tx, spent, j), then the
    abstract lifecycle condition `life`. -/
def specPost (parse : Bytes → Option Key) (vrfy : Key → Msg → Bytes → Bool)
    (msgOf : Tx → List TxOut → Nat → Msg) (life : S → Tx → List TxOut → Nat → Bool)
    (s : S) (tx : Tx) (spent : List TxOut) (j : Nat) : Bool :=
  (match (tx[j]?).map TxIn.witness with
   | some w => sigCheckW parse vrfy (msgOf tx spent j) w
   | none => false) && life s tx spent j

def specVerifier (P : Params) (other : Tx → List TxOut → Nat → Bool) (parse : Bytes → Option Key)
    (vrfy : Key → Msg → Bytes → Bool) (msgOf : Tx → List TxOut → Nat → Msg)
    (life : S → Tx → List TxOut → Nat → Bool) : Verifier S :=
  { P := P, post := specPost parse vrfy msgOf life, other := other }

/-! ## WP2 — HO-KEY: honest opening grounded in the honest tree (A-HONEST-TREE) -/

/-- Honest commitment data of a target: owner-generated keys, and for each key the honest
    authentication paths of its leaf. Topology, sorting, odd-node promotion and duplicate
    positions stay abstract (open semantics). -/
structure HonestTree (Key : Type) where
  keys  : List Key
  paths : Key → List (List Bytes)

/-- Honest opening: canonical version, the leaf is leaf_script of an owner key, and the path is an
    honest path of that leaf. Defined on leaf BYTES (not leaf hashes) and without reference to
    `parse`, `leafKey` or key equality. -/
def HonestOpening (mkLeaf : Key → Bytes) (T : HonestTree Key) (o : Opening) : Prop :=
  o.ver = LEAF_VERSION_320 ∧ ∃ k ∈ T.keys, o.leaf = mkLeaf k ∧ o.path ∈ T.paths k

/-- Honest key of an opening: an owner key whose leaf script equals the opened leaf. -/
noncomputable def honestKeyOf (mkLeaf : Key → Bytes) (treeOf : S → Target → HonestTree Key)
    (dflt : Key) (s : S) (t : Target) (o : Opening) : Key :=
  @dite Key (∃ k ∈ (treeOf s t).keys, o.leaf = mkLeaf k) (Classical.propDecidable _)
    (fun h => Classical.choose h) (fun _ => dflt)

/-! ## WP3 — authorization history: Signed refined to frozen CP9.4 signature generation -/

/-- BQSAM v2 message of a W-DEF tuple, through the same `msgOf` as the A2 semantics. -/
def msgOfT (base : A2Sem S Key Msg) : Key → ATuple → Msg := fun _ u => base.msgOf u.tx u.spent u.idx

/-- Consolidated semantics. Refined fields: leafKey, sigOf, SigOK (WP1), Honest, honestKey (WP2),
    Signed = frozen SignedMsgK (WP3). Kept from `base` (OPEN): Disclosed (AMB-4), msgOf (AMB-8).
    `unauth` is the AMB-2/AMB-5 choice (for example unauthObj or unauthDef). -/
noncomputable def closedSem (base : A2Sem S Key Msg) (parse : Bytes → Option Key) (dflt : Key)
    (vrfy : Key → Msg → Bytes → Bool) (mkLeaf : Key → Bytes) (treeOf : S → Target → HonestTree Key)
    (H : S → AHist Key Msg) (unauth : S → Tx → List TxOut → Nat → List Bytes → Prop) :
    A2Sem S Key Msg :=
  { base with
    leafKey := fun l => (parse l).getD dflt,
    sigOf := fun w => w.headD [],
    SigOK := fun k m σ => vrfy k m σ = true,
    Honest := fun s t o => HonestOpening mkLeaf (treeOf s t) o,
    honestKey := honestKeyOf mkLeaf treeOf dflt,
    Signed := fun s k m => BQS.CP9.Auth.SignedMsgK (H s) k m,
    Unauth := unauth }

/-! ## Theorems -/

/-- WP1: SPEC-SIG holds unconditionally for the specification verifier. -/
theorem specSig_closed (P : Params) (other : Tx → List TxOut → Nat → Bool)
    (base : A2Sem S Key Msg) (parse : Bytes → Option Key) (dflt : Key)
    (vrfy : Key → Msg → Bytes → Bool) (life : S → Tx → List TxOut → Nat → Bool)
    (mkLeaf : Key → Bytes) (treeOf : S → Target → HonestTree Key) (H : S → AHist Key Msg)
    (unauth : S → Tx → List TxOut → Nat → List Bytes → Prop) :
    SpecSigConformant (specVerifier P other parse vrfy base.msgOf life)
      (closedSem base parse dflt vrfy mkLeaf treeOf H unauth) := by
  unfold SpecSigConformant
  intro s tx spent j w o hpost hw hext
  change specPost parse vrfy base.msgOf life s tx spent j = true at hpost
  unfold specPost at hpost
  rw [hw, Bool.and_eq_true] at hpost
  have h1 : sigCheckW parse vrfy (base.msgOf tx spent j) w = true := hpost.1
  unfold sigCheckW at h1
  rw [hext] at h1
  cases hp : parse o.leaf with
  | none => simp [hp] at h1
  | some k =>
    simp only [hp] at h1
    show vrfy ((parse o.leaf).getD dflt) (base.msgOf tx spent j) (w.headD []) = true
    rw [hp]
    exact h1

/-- Structural: under LEAF-RT, leaf_script is injective, so duplicate leaf bytes carry one key. -/
theorem mkLeaf_injective (parse : Bytes → Option Key) (mkLeaf : Key → Bytes)
    (hrt : ∀ k, parse (mkLeaf k) = some k) {k1 k2 : Key} (h : mkLeaf k1 = mkLeaf k2) : k1 = k2 := by
  simpa [hrt] using congrArg parse h

/-- WP2: HO-KEY follows from LEAF-RT (parse_leaf ∘ leaf_script = some). No hash property is used. -/
theorem hoKey_closed (base : A2Sem S Key Msg) (parse : Bytes → Option Key) (dflt : Key)
    (vrfy : Key → Msg → Bytes → Bool) (mkLeaf : Key → Bytes) (treeOf : S → Target → HonestTree Key)
    (H : S → AHist Key Msg) (unauth : S → Tx → List TxOut → Nat → List Bytes → Prop)
    (hrt : ∀ k, parse (mkLeaf k) = some k) :
    HonestKeyBinding (closedSem base parse dflt vrfy mkLeaf treeOf H unauth) := by
  unfold HonestKeyBinding
  intro s t o hH
  have hH' : HonestOpening mkLeaf (treeOf s t) o := hH
  unfold HonestOpening at hH'
  obtain ⟨_, k, hk, hl, _⟩ := hH'
  have hc : ∃ k ∈ (treeOf s t).keys, o.leaf = mkLeaf k := ⟨k, hk, hl⟩
  show (parse o.leaf).getD dflt = honestKeyOf mkLeaf treeOf dflt s t o
  unfold honestKeyOf
  rw [dif_pos hc]
  have hk0 := (Classical.choose_spec hc).2
  exact (congrArg (fun l => (parse l).getD dflt) hk0).trans (by simp [hrt])

/-- WP3 (W-OBJ): E_MSG forces an owner-signed DIFFERENT transaction with the same BQSAM message,
    under the frozen CP9.4 policies A-AUTH-SIGN, P-GEN-REQ and P-MSG-OK (named, not adopted). -/
theorem emsg_wobj_forces_distinct_tx (base : A2Sem S Key Msg) (parse : Bytes → Option Key)
    (dflt : Key) (vrfy : Key → Msg → Bytes → Bool) (mkLeaf : Key → Bytes)
    (treeOf : S → Target → HonestTree Key) (H : S → AHist Key Msg)
    (s : S) (t : Target) (tx : Tx) (spent : List TxOut) (j : Nat) (w : List Bytes)
    (ha : BQS.CP9.Auth.AAuthSign (H s)) (hg : BQS.CP9.Auth.PGenReq (H s))
    (hm : BQS.CP9.Auth.PMsgOK (msgOfT base) (H s))
    (hE : E_MSG (closedSem base parse dflt vrfy mkLeaf treeOf H (unauthObj H)) s t tx spent j w) :
    ∃ (k : Key) (u : ATuple), BQS.CP9.Auth.SignedTupleK (H s) k u ∧
      base.msgOf u.tx u.spent u.idx = base.msgOf tx spent j ∧ u.tx ≠ tx := by
  unfold E_MSG at hE
  obtain ⟨o, _, _, _, hS, hU⟩ := hE
  have hEM : BQS.CP9.Auth.EMsg (msgOfT base) (H s) (honestKeyOf mkLeaf treeOf dflt s t o)
      ⟨tx, spent, j, o.leaf⟩ := ⟨hS, hU⟩
  obtain ⟨u, hu, hmeq, hne⟩ := BQS.CP9.Auth.emsg_forces_distinct_tx (msgOfT base) (H s) ha hg hm hEM
  exact ⟨_, u, hu, hmeq, hne⟩

/-- WP3 (W-DEF): E_MSG forces a signature generated for a DIFFERENT tuple with the same message,
    under P-MSG-OK only. -/
theorem emsg_wdef_forces_distinct_tuple (base : A2Sem S Key Msg) (parse : Bytes → Option Key)
    (dflt : Key) (vrfy : Key → Msg → Bytes → Bool) (mkLeaf : Key → Bytes)
    (treeOf : S → Target → HonestTree Key) (H : S → AHist Key Msg)
    (s : S) (t : Target) (tx : Tx) (spent : List TxOut) (j : Nat) (w : List Bytes)
    (hm : BQS.CP9.Auth.PMsgOK (msgOfT base) (H s))
    (hE : E_MSG (closedSem base parse dflt vrfy mkLeaf treeOf H (unauthDef H)) s t tx spent j w) :
    ∃ (k : Key) (u : ATuple), BQS.CP9.Auth.SignedTupleK (H s) k u ∧
      base.msgOf u.tx u.spent u.idx = base.msgOf tx spent j ∧
      u ≠ (⟨tx, spent, j, w.getD 1 []⟩ : ATuple) := by
  unfold E_MSG at hE
  obtain ⟨o, _, _, _, hS, hU⟩ := hE
  have hU' : ¬ BQS.CP9.Auth.SignedTuple (H s) (⟨tx, spent, j, w.getD 1 []⟩ : ATuple) := hU
  have hS' : BQS.CP9.Auth.SignedMsgK (H s) (honestKeyOf mkLeaf treeOf dflt s t o)
      (base.msgOf tx spent j) := hS
  obtain ⟨u, hu⟩ := hS'
  refine ⟨honestKeyOf mkLeaf treeOf dflt s t o, u, ⟨_, hu⟩, (hm _ _ _ hu).symm, ?_⟩
  intro heq
  subst heq
  exact hU' ⟨_, _, hu⟩

/-- WP4: L-COV with SPEC-SIG and HO-KEY discharged. Remaining explicit premise: LEAF-RT.
    Disclosed, msgOf, life, treeOf, unauth and H stay as open parameters. -/
theorem L_COV_semantic_closure (P : Params) (other : Tx → List TxOut → Nat → Bool)
    (base : A2Sem S Key Msg) (parse : Bytes → Option Key) (dflt : Key)
    (vrfy : Key → Msg → Bytes → Bool) (life : S → Tx → List TxOut → Nat → Bool)
    (mkLeaf : Key → Bytes) (treeOf : S → Target → HonestTree Key) (H : S → AHist Key Msg)
    (unauth : S → Tx → List TxOut → Nat → List Bytes → Prop)
    (hrt : ∀ k, parse (mkLeaf k) = some k)
    (s : S) (t : Target) (tx : Tx) (w : List Bytes) (spent : List TxOut) (j : Nat)
    (hwin : WinAt (specVerifier P other parse vrfy base.msgOf life)
      (closedSem base parse dflt vrfy mkLeaf treeOf H unauth) s t tx w spent j) :
    E_OPEN (specVerifier P other parse vrfy base.msgOf life)
        (closedSem base parse dflt vrfy mkLeaf treeOf H unauth) s t w ∨
      E_HID (closedSem base parse dflt vrfy mkLeaf treeOf H unauth) s t w ∨
      E_SIG (closedSem base parse dflt vrfy mkLeaf treeOf H unauth) s t tx spent j w ∨
      E_MSG (closedSem base parse dflt vrfy mkLeaf treeOf H unauth) s t tx spent j w :=
  L_COV_conditional (specVerifier P other parse vrfy base.msgOf life)
    (closedSem base parse dflt vrfy mkLeaf treeOf H unauth)
    (specSig_closed P other base parse dflt vrfy life mkLeaf treeOf H unauth)
    (hoKey_closed base parse dflt vrfy mkLeaf treeOf H unauth hrt) s t tx w spent j hwin

/-- WP4 (W-OBJ refinement): the E_MSG branch becomes a cross-transaction message-binding event. -/
theorem L_COV_WObj_refined (P : Params) (other : Tx → List TxOut → Nat → Bool)
    (base : A2Sem S Key Msg) (parse : Bytes → Option Key) (dflt : Key)
    (vrfy : Key → Msg → Bytes → Bool) (life : S → Tx → List TxOut → Nat → Bool)
    (mkLeaf : Key → Bytes) (treeOf : S → Target → HonestTree Key) (H : S → AHist Key Msg)
    (hrt : ∀ k, parse (mkLeaf k) = some k)
    (s : S) (t : Target) (tx : Tx) (w : List Bytes) (spent : List TxOut) (j : Nat)
    (ha : BQS.CP9.Auth.AAuthSign (H s)) (hg : BQS.CP9.Auth.PGenReq (H s))
    (hm : BQS.CP9.Auth.PMsgOK (msgOfT base) (H s))
    (hwin : WinAt (specVerifier P other parse vrfy base.msgOf life)
      (closedSem base parse dflt vrfy mkLeaf treeOf H (unauthObj H)) s t tx w spent j) :
    E_OPEN (specVerifier P other parse vrfy base.msgOf life)
        (closedSem base parse dflt vrfy mkLeaf treeOf H (unauthObj H)) s t w ∨
      E_HID (closedSem base parse dflt vrfy mkLeaf treeOf H (unauthObj H)) s t w ∨
      E_SIG (closedSem base parse dflt vrfy mkLeaf treeOf H (unauthObj H)) s t tx spent j w ∨
      ∃ (k : Key) (u : ATuple), BQS.CP9.Auth.SignedTupleK (H s) k u ∧
        base.msgOf u.tx u.spent u.idx = base.msgOf tx spent j ∧ u.tx ≠ tx := by
  rcases L_COV_semantic_closure P other base parse dflt vrfy life mkLeaf treeOf H (unauthObj H) hrt
      s t tx w spent j hwin with h | h | h | h
  · exact Or.inl h
  · exact Or.inr (Or.inl h)
  · exact Or.inr (Or.inr (Or.inl h))
  · exact Or.inr (Or.inr (Or.inr
      (emsg_wobj_forces_distinct_tx base parse dflt vrfy mkLeaf treeOf H s t tx spent j w ha hg hm h)))

/-- LEAF-RT is satisfiable (a satisfiability witness only, not the canonical codec). -/
theorem leafRT_satisfiable :
    ∃ (parse : Bytes → Option Bytes) (mkLeaf : Bytes → Bytes), ∀ k, parse (mkLeaf k) = some k :=
  ⟨some, id, fun _ => rfl⟩

end BQS.CP14.Closure
