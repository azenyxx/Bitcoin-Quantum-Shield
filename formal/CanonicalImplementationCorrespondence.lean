/-
  BQS V0.2 — CP14.2 — Canonical implementation correspondence.
  Imports CanonicalSemanticClosure (CP14.1, owner-verified S2) and, through it, CanonicalCoverage, A1IncR2,
  BQSAMV2Serialization and AuthorizationHistory. Nothing imported is modified.
  STATUS: SOURCE ONLY. Not compiled in CP14.2 (no Lean toolchain); owner verification required.
  Evidence layers kept distinct:
    formal model theorem  : the statements below
    source correspondence : `leafScript`/`parseLeaf` transcribe crates/bqs-native/src/lib.rs l.159-166, and
                            `rustPost` transcribes the post-commitment part of verify_input_320_core l.290-313;
                            this is a reading of the source, NOT a machine-checked Rust refinement
    executed tests        : rust/cp14_2_leaf_codec.rs (finite evidence, not a proof)
  No hash injectivity or collision resistance is assumed. No proof holes and no axiom declarations.
-/
import CanonicalSemanticClosure

namespace BQS.CP14.Impl
open BQS.CP9
open BQS.CP14
open BQS.CP14.Closure

variable {S Key Msg Alg : Type}

/-! ## WP1 — leaf codec model and LEAF-RT on the admitted domain -/

/-- Interface of `AlgId`: `to_byte`, `from_byte` and `pk_len`. Functions only; no property is assumed. -/
structure AlgCodec (Alg : Type) where
  toByte   : Alg → UInt8
  fromByte : UInt8 → Option Alg
  pkLen    : Alg → Nat

def OP_CHECKPQSIG_X : UInt8 := 0xbb

/-- `leaf_script(alg, pk)` = 0x01, alg.to_byte(), pk.len() as u8, pk, OP_CHECKPQSIG_X. -/
def leafScript (C : AlgCodec Alg) (a : Alg) (pk : Bytes) : Bytes :=
  0x01 :: C.toByte a :: UInt8.ofNat pk.length :: (pk ++ [OP_CHECKPQSIG_X])

/-- `parse_leaf(s)`: s[0] = 0x01; alg = from_byte(s[1]); s[2] as usize = pk_len; s.len() = 3 + pk_len + 1;
    last byte = OP_CHECKPQSIG_X; result (alg, s[3..3+pk_len]). The Rust `len >= 4` check is implied. -/
def parseLeaf (C : AlgCodec Alg) (s : Bytes) : Option (Alg × Bytes) :=
  match s with
  | b0 :: b1 :: b2 :: rest =>
    if b0 = 0x01 then
      (C.fromByte b1).bind fun a =>
        if b2.toNat = C.pkLen a ∧ rest.length = C.pkLen a + 1 ∧ rest.getLast? = some OP_CHECKPQSIG_X
        then some (a, rest.take (C.pkLen a)) else none
    else none
  | _ => none

/-- Round trip of the codec model for one key. Hypotheses: the key length matches `pk_len`, the length
    fits the one-byte length field, and the algorithm byte round-trips (ALG-RT for this `a`). -/
theorem leaf_rt (C : AlgCodec Alg) (a : Alg) (pk : Bytes) (hadm : pk.length = C.pkLen a)
    (hbyte : C.pkLen a < 256) (halg : C.fromByte (C.toByte a) = some a) :
    parseLeaf C (leafScript C a pk) = some (a, pk) := by
  have h1 : (UInt8.ofNat pk.length).toNat = C.pkLen a := by
    rw [hadm]; simp; omega
  have h2 : (pk ++ [OP_CHECKPQSIG_X]).length = C.pkLen a + 1 := by simp [hadm]
  have h3 : (pk ++ [OP_CHECKPQSIG_X]).getLast? = some OP_CHECKPQSIG_X := by simp
  have h4 : (pk ++ [OP_CHECKPQSIG_X]).take (C.pkLen a) = pk := by rw [← hadm]; simp
  have hc : (UInt8.ofNat pk.length).toNat = C.pkLen a ∧ (pk ++ [OP_CHECKPQSIG_X]).length = C.pkLen a + 1 ∧
      (pk ++ [OP_CHECKPQSIG_X]).getLast? = some OP_CHECKPQSIG_X := ⟨h1, h2, h3⟩
  have e : parseLeaf C (leafScript C a pk) = (C.fromByte (C.toByte a)).bind (fun a' =>
      if (UInt8.ofNat pk.length).toNat = C.pkLen a' ∧ (pk ++ [OP_CHECKPQSIG_X]).length = C.pkLen a' + 1 ∧
        (pk ++ [OP_CHECKPQSIG_X]).getLast? = some OP_CHECKPQSIG_X
      then some (a', (pk ++ [OP_CHECKPQSIG_X]).take (C.pkLen a')) else none) := rfl
  rw [e, halg]
  show (if (UInt8.ofNat pk.length).toNat = C.pkLen a ∧ (pk ++ [OP_CHECKPQSIG_X]).length = C.pkLen a + 1 ∧
      (pk ++ [OP_CHECKPQSIG_X]).getLast? = some OP_CHECKPQSIG_X
    then some (a, (pk ++ [OP_CHECKPQSIG_X]).take (C.pkLen a)) else none) = some (a, pk)
  rw [if_pos hc, h4]

/-- Admitted key domain, taken from the codec's own structure (key length = pk_len, and pk_len fits
    the one-byte length field). It is NOT defined as "round trip succeeds". -/
abbrev AdmKey (C : AlgCodec Alg) := {p : Alg × Bytes // p.2.length = C.pkLen p.1 ∧ C.pkLen p.1 < 256}

/-- parse_leaf with its result typed in the admitted domain. Rust rejects every leaf whose pk_len does
    not fit the length byte, so this agrees with Rust acceptance (source reading). -/
def parseAdm (C : AlgCodec Alg) (s : Bytes) : Option (AdmKey C) :=
  (parseLeaf C s).bind fun p =>
    if h : p.2.length = C.pkLen p.1 ∧ C.pkLen p.1 < 256 then some ⟨p, h⟩ else none

def mkLeafAdm (C : AlgCodec Alg) (k : AdmKey C) : Bytes := leafScript C k.1.1 k.1.2

/-- LEAF-RT for every admitted key, given ALG-RT. -/
theorem leafRT_admitted (C : AlgCodec Alg) (halg : ∀ a, C.fromByte (C.toByte a) = some a)
    (k : AdmKey C) : parseAdm C (mkLeafAdm C k) = some k := by
  unfold parseAdm mkLeafAdm
  rw [leaf_rt C k.1.1 k.1.2 k.2.1 k.2.2 (halg _)]
  show (if h : k.1.2.length = C.pkLen k.1.1 ∧ C.pkLen k.1.1 < 256 then some ⟨(k.1.1, k.1.2), h⟩ else none)
    = some k
  exact (dif_pos k.2).trans rfl

/-! ## WP2 — model of the Rust post-commitment path, and its refinement of the specification verifier -/

/-- Post-commitment part of verify_input_320_core, read from source: `gate` covers the input and
    configuration pre-checks (spent/input counts, index, cfg.enabled, empty scriptSig, witness size,
    three witness items); then parse_leaf(w[1]); the profile algorithm (`profile`, SLH-DSA-SHA2-256s);
    the signature length (`sigLen`); and pq::verify (`vrfy`) on `msgOf`. Only the uncached path
    (ctxh = None) is modelled. -/
def rustPost (C : AlgCodec Alg) (vrfy : AdmKey C → Msg → Bytes → Bool)
    (msgOf : Tx → List TxOut → Nat → Msg) (gate : S → Tx → List TxOut → Nat → Bool)
    (profile : Alg → Bool) (sigLen : Alg → Nat) (s : S) (tx : Tx) (spent : List TxOut) (j : Nat) : Bool :=
  gate s tx spent j &&
    (match (tx[j]?).map TxIn.witness with
     | some w =>
       (match extract w with
        | some o =>
          (match parseAdm C o.leaf with
           | some k => profile k.1.1 && ((w.headD []).length == sigLen k.1.1) && vrfy k (msgOf tx spent j) (w.headD [])
           | none => false)
        | none => false)
     | none => false)

def rustVerifier (P : Params) (other : Tx → List TxOut → Nat → Bool) (C : AlgCodec Alg)
    (vrfy : AdmKey C → Msg → Bytes → Bool) (msgOf : Tx → List TxOut → Nat → Msg)
    (gate : S → Tx → List TxOut → Nat → Bool) (profile : Alg → Bool) (sigLen : Alg → Nat) : Verifier S :=
  { P := P, post := rustPost C vrfy msgOf gate profile sigLen, other := other }

/-- Acceptance by the Rust-path model implies acceptance by the CP14.1 specification verifier. -/
theorem rustPost_imp_specPost (C : AlgCodec Alg) (vrfy : AdmKey C → Msg → Bytes → Bool)
    (msgOf : Tx → List TxOut → Nat → Msg) (gate : S → Tx → List TxOut → Nat → Bool)
    (profile : Alg → Bool) (sigLen : Alg → Nat) (s : S) (tx : Tx) (spent : List TxOut) (j : Nat)
    (h : rustPost C vrfy msgOf gate profile sigLen s tx spent j = true) :
    specPost (parseAdm C) vrfy msgOf gate s tx spent j = true := by
  unfold rustPost at h
  unfold specPost
  rw [Bool.and_eq_true] at h
  obtain ⟨hg, hw⟩ := h
  rw [Bool.and_eq_true]
  refine ⟨?_, hg⟩
  cases hx : (tx[j]?).map TxIn.witness with
  | none => rw [hx] at hw; simp at hw
  | some w =>
    rw [hx] at hw
    show sigCheckW (parseAdm C) vrfy (msgOf tx spent j) w = true
    unfold sigCheckW
    cases he : extract w with
    | none => simp [he] at hw
    | some o =>
      cases hp : parseAdm C o.leaf with
      | none => simp [he, hp] at hw
      | some k =>
        simp only [he, hp, Bool.and_eq_true] at hw
        simp only [hp]
        exact hw.2

/-- SPEC-SIG carries over to any verifier whose post-commitment acceptance implies another's. -/
theorem specSig_of_post_imp (V V' : Verifier S) (Sm : A2Sem S Key Msg)
    (himp : ∀ (s : S) (tx : Tx) (spent : List TxOut) (j : Nat),
      V.post s tx spent j = true → V'.post s tx spent j = true)
    (h : SpecSigConformant V' Sm) : SpecSigConformant V Sm := by
  unfold SpecSigConformant at *
  intro s tx spent j w o hp hw he
  exact h s tx spent j w o (himp s tx spent j hp) hw he

/-! ## WP5 — L-COV for the Rust-path model with the admitted codec -/

/-- L-COV for the Rust-path model. SPEC-SIG and HO-KEY are discharged; ALG-RT (`halg`) is the only
    remaining hypothesis. Open parameters: P, other, vrfy, gate, profile, sigLen, base.msgOf,
    base.Disclosed, treeOf, H and unauth. -/
theorem L_COV_rust_model (P : Params) (other : Tx → List TxOut → Nat → Bool) (C : AlgCodec Alg)
    (base : A2Sem S (AdmKey C) Msg) (dflt : AdmKey C) (vrfy : AdmKey C → Msg → Bytes → Bool)
    (gate : S → Tx → List TxOut → Nat → Bool) (profile : Alg → Bool) (sigLen : Alg → Nat)
    (treeOf : S → Target → HonestTree (AdmKey C)) (H : S → AHist (AdmKey C) Msg)
    (unauth : S → Tx → List TxOut → Nat → List Bytes → Prop)
    (halg : ∀ a, C.fromByte (C.toByte a) = some a)
    (s : S) (t : Target) (tx : Tx) (w : List Bytes) (spent : List TxOut) (j : Nat)
    (hwin : WinAt (rustVerifier P other C vrfy base.msgOf gate profile sigLen)
      (closedSem base (parseAdm C) dflt vrfy (mkLeafAdm C) treeOf H unauth) s t tx w spent j) :
    E_OPEN (rustVerifier P other C vrfy base.msgOf gate profile sigLen)
        (closedSem base (parseAdm C) dflt vrfy (mkLeafAdm C) treeOf H unauth) s t w ∨
      E_HID (closedSem base (parseAdm C) dflt vrfy (mkLeafAdm C) treeOf H unauth) s t w ∨
      E_SIG (closedSem base (parseAdm C) dflt vrfy (mkLeafAdm C) treeOf H unauth) s t tx spent j w ∨
      E_MSG (closedSem base (parseAdm C) dflt vrfy (mkLeafAdm C) treeOf H unauth) s t tx spent j w :=
  L_COV_conditional (rustVerifier P other C vrfy base.msgOf gate profile sigLen)
    (closedSem base (parseAdm C) dflt vrfy (mkLeafAdm C) treeOf H unauth)
    (specSig_of_post_imp (rustVerifier P other C vrfy base.msgOf gate profile sigLen)
      (specVerifier P other (parseAdm C) vrfy base.msgOf gate)
      (closedSem base (parseAdm C) dflt vrfy (mkLeafAdm C) treeOf H unauth)
      (fun s tx spent j h => rustPost_imp_specPost C vrfy base.msgOf gate profile sigLen s tx spent j h)
      (specSig_closed P other base (parseAdm C) dflt vrfy gate (mkLeafAdm C) treeOf H unauth))
    (hoKey_closed base (parseAdm C) dflt vrfy (mkLeafAdm C) treeOf H unauth (leafRT_admitted C halg))
    s t tx w spent j hwin

/-! ## WP3 — BQSAM v2 message correspondence (CP9.3 authMsg) -/

/-- BQSAM v2 message as a function of the A1 transaction model. `proj`, `Hctx`, `algOf` and `leafH`
    are explicit parameters. The frozen A1 `Tx` has no version, locktime, outputs or sequence, so
    `proj` cannot be built from existing definitions (MSG-INST stays OPEN). -/
def msgOfR (proj : Tx → List TxOut → BQS.CP9.Ser.Proj) (Hctx : Bytes → Bytes)
    (algOf : Tx → Nat → UInt8) (leafH : Tx → Nat → Bytes) (tx : Tx) (spent : List TxOut) (j : Nat) : Bytes :=
  BQS.CP9.Ser.authMsg ⟨algOf tx j, Hctx (BQS.CP9.Ser.txctxPre (proj tx spent)), j, leafH tx j⟩

/-- W-OBJ E_MSG, when msgOf is the BQSAM v2 message, gives a signed tuple of a DIFFERENT transaction
    with the same index and either (a) an equal serialization projection (a difference only in
    excluded fields: AMB-8 / F-95) or (b) a txctx digest collision of `Hctx` on distinct preimages.
    Structural serialization injectivity is used; hash injectivity is NOT assumed. -/
theorem emsg_wobj_projection_or_ctx_collision (base : A2Sem S Key Bytes) (parse : Bytes → Option Key)
    (dflt : Key) (vrfy : Key → Bytes → Bytes → Bool) (mkLeaf : Key → Bytes)
    (treeOf : S → Target → HonestTree Key) (H : S → AHist Key Bytes)
    (proj : Tx → List TxOut → BQS.CP9.Ser.Proj) (Hctx : Bytes → Bytes) (algOf : Tx → Nat → UInt8)
    (leafH : Tx → Nat → Bytes)
    (hmsg : ∀ tx spent j, base.msgOf tx spent j = msgOfR proj Hctx algOf leafH tx spent j)
    (hH : ∀ m, (Hctx m).length = 64) (hlh : ∀ tx j, (leafH tx j).length = 40)
    (hAdm : ∀ tx spent, BQS.CP9.Ser.Adm (proj tx spent))
    (s : S) (t : Target) (tx : Tx) (spent : List TxOut) (j : Nat) (w : List Bytes)
    (hj : j < 4294967296)
    (hidx : ∀ (k : Key) (u : ATuple), BQS.CP9.Auth.SignedTupleK (H s) k u → u.idx < 4294967296)
    (ha : BQS.CP9.Auth.AAuthSign (H s)) (hg : BQS.CP9.Auth.PGenReq (H s))
    (hm : BQS.CP9.Auth.PMsgOK (msgOfT base) (H s))
    (hE : E_MSG (closedSem base parse dflt vrfy mkLeaf treeOf H (unauthObj H)) s t tx spent j w) :
    ∃ (k : Key) (u : ATuple), BQS.CP9.Auth.SignedTupleK (H s) k u ∧ u.tx ≠ tx ∧ u.idx = j ∧
      (proj u.tx u.spent = proj tx spent ∨
        (BQS.CP9.Ser.txctxPre (proj u.tx u.spent) ≠ BQS.CP9.Ser.txctxPre (proj tx spent) ∧
          Hctx (BQS.CP9.Ser.txctxPre (proj u.tx u.spent)) = Hctx (BQS.CP9.Ser.txctxPre (proj tx spent)))) := by
  obtain ⟨k, u, hu, hmeq, hne⟩ :=
    emsg_wobj_forces_distinct_tx base parse dflt vrfy mkLeaf treeOf H s t tx spent j w ha hg hm hE
  rw [hmsg, hmsg] at hmeq
  obtain ⟨_, hij, _, hc⟩ := BQS.CP9.Auth.authMsg_eq_decompose Hctx hH (proj u.tx u.spent) (proj tx spent)
    (hAdm _ _) (hAdm _ _) (algOf u.tx u.idx) (algOf tx j) u.idx j (leafH u.tx u.idx) (leafH tx j)
    (hidx k u hu) hj (hlh _ _) (hlh _ _) hmeq
  exact ⟨k, u, hu, hne, hij, hc⟩

/-! ## WP4 — per-key vs global signing history (SUP-14.1-04): both readings, neither adopted -/

/-- The global reading: Signed(H) = some key signed the message. -/
noncomputable def globalSem (base : A2Sem S Key Msg) (parse : Bytes → Option Key) (dflt : Key)
    (vrfy : Key → Msg → Bytes → Bool) (mkLeaf : Key → Bytes) (treeOf : S → Target → HonestTree Key)
    (H : S → AHist Key Msg) (unauth : S → Tx → List TxOut → Nat → List Bytes → Prop) : A2Sem S Key Msg :=
  { closedSem base parse dflt vrfy mkLeaf treeOf H unauth with
    Signed := fun s _ m => BQS.CP9.Auth.SignedMsg (H s) m }

/-- L-COV also holds under the global reading. SPEC-SIG and HO-KEY do not depend on Signed. -/
theorem L_COV_global_signed (P : Params) (other : Tx → List TxOut → Nat → Bool)
    (base : A2Sem S Key Msg) (parse : Bytes → Option Key) (dflt : Key)
    (vrfy : Key → Msg → Bytes → Bool) (life : S → Tx → List TxOut → Nat → Bool)
    (mkLeaf : Key → Bytes) (treeOf : S → Target → HonestTree Key) (H : S → AHist Key Msg)
    (unauth : S → Tx → List TxOut → Nat → List Bytes → Prop)
    (hrt : ∀ k, parse (mkLeaf k) = some k)
    (s : S) (t : Target) (tx : Tx) (w : List Bytes) (spent : List TxOut) (j : Nat)
    (hwin : WinAt (specVerifier P other parse vrfy base.msgOf life)
      (globalSem base parse dflt vrfy mkLeaf treeOf H unauth) s t tx w spent j) :
    E_OPEN (specVerifier P other parse vrfy base.msgOf life)
        (globalSem base parse dflt vrfy mkLeaf treeOf H unauth) s t w ∨
      E_HID (globalSem base parse dflt vrfy mkLeaf treeOf H unauth) s t w ∨
      E_SIG (globalSem base parse dflt vrfy mkLeaf treeOf H unauth) s t tx spent j w ∨
      E_MSG (globalSem base parse dflt vrfy mkLeaf treeOf H unauth) s t tx spent j w :=
  L_COV_conditional (specVerifier P other parse vrfy base.msgOf life)
    (globalSem base parse dflt vrfy mkLeaf treeOf H unauth)
    (specSig_closed P other base parse dflt vrfy life mkLeaf treeOf H unauth)
    (hoKey_closed base parse dflt vrfy mkLeaf treeOf H unauth hrt) s t tx w spent j hwin

/-- Global E_SIG ⊆ per-key E_SIG. -/
theorem esig_global_imp_perkey (base : A2Sem S Key Msg) (parse : Bytes → Option Key) (dflt : Key)
    (vrfy : Key → Msg → Bytes → Bool) (mkLeaf : Key → Bytes) (treeOf : S → Target → HonestTree Key)
    (H : S → AHist Key Msg) (unauth : S → Tx → List TxOut → Nat → List Bytes → Prop)
    (s : S) (t : Target) (tx : Tx) (spent : List TxOut) (j : Nat) (w : List Bytes)
    (h : E_SIG (globalSem base parse dflt vrfy mkLeaf treeOf H unauth) s t tx spent j w) :
    E_SIG (closedSem base parse dflt vrfy mkLeaf treeOf H unauth) s t tx spent j w := by
  unfold E_SIG at h ⊢
  obtain ⟨o, h1, h2, h3, h4, h5⟩ := h
  exact ⟨o, h1, h2, h3, h4, fun hk => h5 (BQS.CP9.Auth.signedMsgK_imp (H s) hk)⟩

/-- Per-key E_MSG ⊆ global E_MSG. The readings differ only at the E_SIG/E_MSG boundary. -/
theorem emsg_perkey_imp_global (base : A2Sem S Key Msg) (parse : Bytes → Option Key) (dflt : Key)
    (vrfy : Key → Msg → Bytes → Bool) (mkLeaf : Key → Bytes) (treeOf : S → Target → HonestTree Key)
    (H : S → AHist Key Msg) (unauth : S → Tx → List TxOut → Nat → List Bytes → Prop)
    (s : S) (t : Target) (tx : Tx) (spent : List TxOut) (j : Nat) (w : List Bytes)
    (h : E_MSG (closedSem base parse dflt vrfy mkLeaf treeOf H unauth) s t tx spent j w) :
    E_MSG (globalSem base parse dflt vrfy mkLeaf treeOf H unauth) s t tx spent j w := by
  unfold E_MSG at h ⊢
  obtain ⟨o, h1, h2, h3, h4, h5⟩ := h
  exact ⟨o, h1, h2, h3, BQS.CP9.Auth.signedMsgK_imp (H s) h4, h5⟩

/-! ## WP1 (concrete) — transcription of the actual `AlgId` (crates/bqs-pqcrypto/src/lib.rs l.9-18) -/

/-- `pub enum AlgId { SlhDsaSha2_128s, SlhDsaSha2_256s }`. -/
inductive RAlg where
  | slhDsaSha2_128s
  | slhDsaSha2_256s
  deriving DecidableEq

/-- to_byte: 128s ↦ 0x01, 256s ↦ 0x02. from_byte: 0x01, 0x02, otherwise Err. pk_len = 2·n with
    n = 16 or 32. -/
def rustAlgCodec : AlgCodec RAlg where
  toByte a := match a with
    | .slhDsaSha2_128s => 0x01
    | .slhDsaSha2_256s => 0x02
  fromByte b := if b = 0x01 then some .slhDsaSha2_128s else if b = 0x02 then some .slhDsaSha2_256s else none
  pkLen a := match a with
    | .slhDsaSha2_128s => 2 * 16
    | .slhDsaSha2_256s => 2 * 32

/-- ALG-RT for the transcribed AlgId: PROVED, no hypothesis. -/
theorem rust_alg_rt : ∀ a, rustAlgCodec.fromByte (rustAlgCodec.toByte a) = some a := by
  intro a; cases a <;> decide

/-- Every transcribed algorithm's pk_len fits the one-byte length field, so the admitted domain is
    exactly {(alg, pk) | pk.len() = alg.pk_len()}. -/
theorem rust_pk_len_byte : ∀ a, rustAlgCodec.pkLen a < 256 := by
  intro a; cases a <;> decide

/-- LEAF-RT for the transcribed codec, for every admitted key, with no remaining hypothesis. -/
theorem rust_leaf_rt (k : AdmKey rustAlgCodec) :
    parseAdm rustAlgCodec (mkLeafAdm rustAlgCodec k) = some k :=
  leafRT_admitted rustAlgCodec rust_alg_rt k

/-- L-COV for the Rust-path model over the transcribed codec. No hypothesis remains beyond the
    explicit open parameters and the model-to-Rust source correspondence. -/
theorem L_COV_rust_codec (P : Params) (other : Tx → List TxOut → Nat → Bool)
    (base : A2Sem S (AdmKey rustAlgCodec) Msg) (dflt : AdmKey rustAlgCodec)
    (vrfy : AdmKey rustAlgCodec → Msg → Bytes → Bool) (gate : S → Tx → List TxOut → Nat → Bool)
    (profile : RAlg → Bool) (sigLen : RAlg → Nat)
    (treeOf : S → Target → HonestTree (AdmKey rustAlgCodec)) (H : S → AHist (AdmKey rustAlgCodec) Msg)
    (unauth : S → Tx → List TxOut → Nat → List Bytes → Prop)
    (s : S) (t : Target) (tx : Tx) (w : List Bytes) (spent : List TxOut) (j : Nat)
    (hwin : WinAt (rustVerifier P other rustAlgCodec vrfy base.msgOf gate profile sigLen)
      (closedSem base (parseAdm rustAlgCodec) dflt vrfy (mkLeafAdm rustAlgCodec) treeOf H unauth) s t tx w spent j) :
    E_OPEN (rustVerifier P other rustAlgCodec vrfy base.msgOf gate profile sigLen)
        (closedSem base (parseAdm rustAlgCodec) dflt vrfy (mkLeafAdm rustAlgCodec) treeOf H unauth) s t w ∨
      E_HID (closedSem base (parseAdm rustAlgCodec) dflt vrfy (mkLeafAdm rustAlgCodec) treeOf H unauth) s t w ∨
      E_SIG (closedSem base (parseAdm rustAlgCodec) dflt vrfy (mkLeafAdm rustAlgCodec) treeOf H unauth)
        s t tx spent j w ∨
      E_MSG (closedSem base (parseAdm rustAlgCodec) dflt vrfy (mkLeafAdm rustAlgCodec) treeOf H unauth)
        s t tx spent j w :=
  L_COV_rust_model P other rustAlgCodec base dflt vrfy gate profile sigLen treeOf H unauth rust_alg_rt
    s t tx w spent j hwin

end BQS.CP14.Impl
