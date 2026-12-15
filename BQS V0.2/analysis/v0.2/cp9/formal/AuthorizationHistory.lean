/-
  BQS V0.2 — CP9.4 — Authorization history, owner intent and signing events (AMB-2 / D7 investigation).
  Sources (Input A): CP4D-AUTHORIZATION-HISTORY.md §1-3; CP4D-A3-FORMAL-SPECIFICATION.md §5 (W-OBJ, W-DEF);
  CP4C-A2-FORMAL-SPECIFICATION.md (AMB-2); CP4E-POPULATION-AND-REUSE-MODEL.md §4 (typed sets, A-AUTH-SIGN);
  CP4D-CONDITIONAL-ASSURANCE.md (E_MSG); CP7-OWNER-DECISION-REGISTER.md (D7).
  Imports the frozen CP9.3 module unchanged. NO policy is adopted: every policy below is a named hypothesis.
  Owner intent is deliberately NOT a history event (it is external to H).
-/
import BQSAMV2Serialization

namespace BQS.CP9.Auth
open BQS.CP9.Ser

/-- W-DEF tuple: (tx, spent outputs, input index, leaf). -/
structure Tuple (Tx Sp Lf : Type) where
  tx : Tx
  spent : Sp
  idx : Nat
  leaf : Lf

/-- Typed, ordered history events (CP4D §1, CP4E §4). -/
inductive Ev (Tx Sp Lf Key Msg : Type) where
  | ownerAuth (tx : Tx)                                   -- OA: recorded owner authorization (source = owner)
  | ownerAuthScope (k : Key) (t : Tuple Tx Sp Lf)         -- Candidate C object (PROPOSED only)
  | sigRequest (k : Key) (t : Tuple Tx Sp Lf)             -- SR: signing request
  | sigGenerated (k : Key) (t : Tuple Tx Sp Lf) (m : Msg) -- successful signature generation on m under key k
  | publish (tx : Tx)
  | replace (old new : Tx)
  | abandon (tx : Tx)
  | confirm (tx : Tx)                                     -- transaction-wide consensus acceptance

abbrev Hist (Tx Sp Lf Key Msg : Type) := List (Ev Tx Sp Lf Key Msg)

section General
variable {Tx Sp Lf Key Msg : Type}

def AuthTx (H : Hist Tx Sp Lf Key Msg) (tx : Tx) : Prop := Ev.ownerAuth tx ∈ H
def AuthScope (H : Hist Tx Sp Lf Key Msg) (k : Key) (t : Tuple Tx Sp Lf) : Prop := Ev.ownerAuthScope k t ∈ H
def Requested (H : Hist Tx Sp Lf Key Msg) (k : Key) (t : Tuple Tx Sp Lf) : Prop := Ev.sigRequest k t ∈ H
def SignedTupleK (H : Hist Tx Sp Lf Key Msg) (k : Key) (t : Tuple Tx Sp Lf) : Prop := ∃ m, Ev.sigGenerated k t m ∈ H
def SignedTuple (H : Hist Tx Sp Lf Key Msg) (t : Tuple Tx Sp Lf) : Prop := ∃ k m, Ev.sigGenerated k t m ∈ H
def SignedMsgK (H : Hist Tx Sp Lf Key Msg) (k : Key) (m : Msg) : Prop := ∃ t, Ev.sigGenerated k t m ∈ H
def SignedMsg (H : Hist Tx Sp Lf Key Msg) (m : Msg) : Prop := ∃ k t, Ev.sigGenerated k t m ∈ H

/-- W-OBJ (CP4D-A3 §5): acceptance for the target, and the owner never authorized tx. -/
def WObj (AccO : Key → Tuple Tx Sp Lf → Prop) (H : Hist Tx Sp Lf Key Msg) (k : Key) (t : Tuple Tx Sp Lf) : Prop :=
  AccO k t ∧ ¬ AuthTx H t.tx
/-- W-DEF (CP4D-A3 §5): acceptance, and the challenger never signed that (tx, spent, index, leaf). -/
def WDef (AccD : Key → Tuple Tx Sp Lf → Prop) (H : Hist Tx Sp Lf Key Msg) (k : Key) (t : Tuple Tx Sp Lf) : Prop :=
  AccD k t ∧ ¬ SignedTuple H t
/-- Per-key reading of W-DEF (labelled interpretation variant; not a replacement). -/
def WDefK (AccD : Key → Tuple Tx Sp Lf → Prop) (H : Hist Tx Sp Lf Key Msg) (k : Key) (t : Tuple Tx Sp Lf) : Prop :=
  AccD k t ∧ ¬ SignedTupleK H k t
/-- Candidate C win predicate: PROPOSED specification revision, not canonical. -/
def WObjC (AccO : Key → Tuple Tx Sp Lf → Prop) (H : Hist Tx Sp Lf Key Msg) (k : Key) (t : Tuple Tx Sp Lf) : Prop :=
  AccO k t ∧ ¬ AuthScope H k t

/-- A-AUTH-SIGN, exact historical wording: every SR is preceded by an OA for the same transaction. -/
def AAuthSign (H : Hist Tx Sp Lf Key Msg) : Prop :=
  ∀ (pre post : Hist Tx Sp Lf Key Msg) (k : Key) (t : Tuple Tx Sp Lf),
    H = pre ++ Ev.sigRequest k t :: post → Ev.ownerAuth t.tx ∈ pre
/-- P-GEN-REQ (proposed, distinct): every generated signature is preceded by a request for the same key and tuple. -/
def PGenReq (H : Hist Tx Sp Lf Key Msg) : Prop :=
  ∀ (pre post : Hist Tx Sp Lf Key Msg) (k : Key) (t : Tuple Tx Sp Lf) (m : Msg),
    H = pre ++ Ev.sigGenerated k t m :: post → Ev.sigRequest k t ∈ pre
/-- P-MSG-OK (proposed): each generated message is the message function of its key and tuple. -/
def PMsgOK (msgOf : Key → Tuple Tx Sp Lf → Msg) (H : Hist Tx Sp Lf Key Msg) : Prop :=
  ∀ k t m, Ev.sigGenerated k t m ∈ H → m = msgOf k t
/-- P-AUTH-SCOPE (Candidate C, proposed): every SR is preceded by a scoped OA for the same key and tuple. -/
def PAuthScope (H : Hist Tx Sp Lf Key Msg) : Prop :=
  ∀ (pre post : Hist Tx Sp Lf Key Msg) (k : Key) (t : Tuple Tx Sp Lf),
    H = pre ++ Ev.sigRequest k t :: post → Ev.ownerAuthScope k t ∈ pre

theorem oa_ne_sr (x : Tx) (k : Key) (t : Tuple Tx Sp Lf) :
    (Ev.ownerAuth x : Ev Tx Sp Lf Key Msg) ≠ Ev.sigRequest k t := by intro h; cases h
theorem sr_ne_gen (k : Key) (t : Tuple Tx Sp Lf) (m : Msg) :
    (Ev.sigRequest k t : Ev Tx Sp Lf Key Msg) ≠ Ev.sigGenerated k t m := by intro h; cases h

theorem gen_imp_request (H : Hist Tx Sp Lf Key Msg) (hg : PGenReq H) {k : Key} {t : Tuple Tx Sp Lf} {m : Msg}
    (h : Ev.sigGenerated k t m ∈ H) : Requested H k t := by
  obtain ⟨s, u, rfl⟩ := List.append_of_mem h
  exact List.mem_append_left _ (hg s u k t m rfl)

theorem request_imp_auth (H : Hist Tx Sp Lf Key Msg) (ha : AAuthSign H) {k : Key} {t : Tuple Tx Sp Lf}
    (h : Requested H k t) : AuthTx H t.tx := by
  have h' : Ev.sigRequest k t ∈ H := h
  obtain ⟨s, u, rfl⟩ := List.append_of_mem h'
  exact List.mem_append_left _ (ha s u k t rfl)

/-- Under A-AUTH-SIGN AND P-GEN-REQ: signed tuple ⇒ its transaction carries a recorded OA. -/
theorem signed_imp_auth (H : Hist Tx Sp Lf Key Msg) (ha : AAuthSign H) (hg : PGenReq H) {t : Tuple Tx Sp Lf}
    (h : SignedTuple H t) : AuthTx H t.tx := by
  obtain ⟨k, m, hm⟩ := h
  exact request_imp_auth H ha (gen_imp_request H hg hm)

/-- W-OBJ ⇒ W-DEF under A-AUTH-SIGN + P-GEN-REQ + acceptance bridge (one direction only). -/
theorem wobj_imp_wdef (AccO AccD : Key → Tuple Tx Sp Lf → Prop) (H : Hist Tx Sp Lf Key Msg)
    (ha : AAuthSign H) (hg : PGenReq H) (hacc : ∀ k t, AccO k t → AccD k t) {k : Key} {t : Tuple Tx Sp Lf} :
    WObj AccO H k t → WDef AccD H k t :=
  fun ⟨a, b⟩ => ⟨hacc _ _ a, fun h => b (signed_imp_auth H ha hg h)⟩

theorem gen_imp_scope (H : Hist Tx Sp Lf Key Msg) (hs : PAuthScope H) (hg : PGenReq H) {k : Key}
    {t : Tuple Tx Sp Lf} (h : SignedTupleK H k t) : AuthScope H k t := by
  obtain ⟨m, hm⟩ := h
  have hr : Ev.sigRequest k t ∈ H := gen_imp_request H hg hm
  obtain ⟨s, u, rfl⟩ := List.append_of_mem hr
  exact List.mem_append_left _ (hs s u k t rfl)

theorem wobjC_imp_wdefK (AccO AccD : Key → Tuple Tx Sp Lf → Prop) (H : Hist Tx Sp Lf Key Msg)
    (hs : PAuthScope H) (hg : PGenReq H) (hacc : ∀ k t, AccO k t → AccD k t) {k : Key} {t : Tuple Tx Sp Lf} :
    WObjC AccO H k t → WDefK AccD H k t :=
  fun ⟨a, b⟩ => ⟨hacc _ _ a, fun h => b (gen_imp_scope H hs hg h)⟩

/-- Exact conditional equivalence: only under exact scope/sign correspondence (P-AUTH-EQ) and equal acceptance. -/
theorem wobjC_iff_wdefK (AccO AccD : Key → Tuple Tx Sp Lf → Prop) (H : Hist Tx Sp Lf Key Msg)
    (hacc : ∀ k t, AccO k t ↔ AccD k t) (hex : ∀ k t, AuthScope H k t ↔ SignedTupleK H k t)
    (k : Key) (t : Tuple Tx Sp Lf) : WObjC AccO H k t ↔ WDefK AccD H k t := by
  unfold WObjC WDefK; rw [hacc k t, hex k t]

theorem signedTupleK_imp (H : Hist Tx Sp Lf Key Msg) {k : Key} {t : Tuple Tx Sp Lf}
    (h : SignedTupleK H k t) : SignedTuple H t := let ⟨m, hm⟩ := h; ⟨k, m, hm⟩
theorem signedMsgK_imp (H : Hist Tx Sp Lf Key Msg) {k : Key} {m : Msg}
    (h : SignedMsgK H k m) : SignedMsg H m := let ⟨t, ht⟩ := h; ⟨k, t, ht⟩
theorem wdef_imp_wdefK (AccD : Key → Tuple Tx Sp Lf → Prop) (H : Hist Tx Sp Lf Key Msg) {k : Key}
    {t : Tuple Tx Sp Lf} : WDef AccD H k t → WDefK AccD H k t :=
  fun ⟨a, b⟩ => ⟨a, fun h => b (signedTupleK_imp H h)⟩

/-! Monotone history: later events (publication, replacement, abandonment, confirmation) never remove history. -/
theorem auth_mono (H E : Hist Tx Sp Lf Key Msg) {tx : Tx} (h : AuthTx H tx) : AuthTx (H ++ E) tx :=
  List.mem_append_left _ h
theorem signed_mono (H E : Hist Tx Sp Lf Key Msg) {t : Tuple Tx Sp Lf} (h : SignedTuple H t) :
    SignedTuple (H ++ E) t := let ⟨k, m, hm⟩ := h; ⟨k, m, List.mem_append_left _ hm⟩
theorem signedMsgK_mono (H E : Hist Tx Sp Lf Key Msg) {k : Key} {m : Msg} (h : SignedMsgK H k m) :
    SignedMsgK (H ++ E) k m := let ⟨t, ht⟩ := h; ⟨t, List.mem_append_left _ ht⟩
theorem wdef_antitone (AccD : Key → Tuple Tx Sp Lf → Prop) (H E : Hist Tx Sp Lf Key Msg) {k : Key}
    {t : Tuple Tx Sp Lf} : WDef AccD (H ++ E) k t → WDef AccD H k t :=
  fun ⟨a, b⟩ => ⟨a, fun h => b (signed_mono H E h)⟩

/-- E_MSG (CP4D conditional assurance): message signed under k, but tx carries no OA. -/
def EMsg (msgOf : Key → Tuple Tx Sp Lf → Msg) (H : Hist Tx Sp Lf Key Msg) (k : Key) (t : Tuple Tx Sp Lf) : Prop :=
  SignedMsgK H k (msgOf k t) ∧ ¬ AuthTx H t.tx

/-- Narrow E_MSG sublemma: under A-AUTH-SIGN + P-GEN-REQ + P-MSG-OK, E_MSG forces a DIFFERENT transaction
    signed under the same key with the same message (a message-function collision across transactions). -/
theorem emsg_forces_distinct_tx (msgOf : Key → Tuple Tx Sp Lf → Msg) (H : Hist Tx Sp Lf Key Msg)
    (ha : AAuthSign H) (hg : PGenReq H) (hm : PMsgOK msgOf H) {k : Key} {t : Tuple Tx Sp Lf}
    (h : EMsg msgOf H k t) : ∃ t', SignedTupleK H k t' ∧ msgOf k t' = msgOf k t ∧ t'.tx ≠ t.tx := by
  obtain ⟨⟨t', hmem⟩, hna⟩ := h
  refine ⟨t', ⟨_, hmem⟩, (hm _ _ _ hmem).symm, ?_⟩
  intro heq; apply hna; rw [← heq]; exact signed_imp_auth H ha hg ⟨k, _, hmem⟩
end General

/-! ### Composition with frozen CP9.3 (SHA-512 abstract H; no injectivity assumed) -/
theorem authMsg_eq_decompose (H : Bytes → Bytes) (hH : ∀ m, (H m).length = 64) (p q : Proj)
    (hp : Adm p) (hq : Adm q) (alg alg' : UInt8) (i i' : Nat) (lf lf' : Bytes)
    (hi : i < 4294967296) (hi' : i' < 4294967296) (hl : lf.length = 40) (hl' : lf'.length = 40)
    (h : authMsg ⟨alg, H (txctxPre p), i, lf⟩ = authMsg ⟨alg', H (txctxPre q), i', lf'⟩) :
    alg = alg' ∧ i = i' ∧ lf = lf' ∧ (p = q ∨ (txctxPre p ≠ txctxPre q ∧ H (txctxPre p) = H (txctxPre q))) := by
  have e := authMsg_injective _ _ ⟨hH _, hi, hl⟩ ⟨hH _, hi', hl'⟩ h
  simp only [AuthFields.mk.injEq] at e
  obtain ⟨h1, h2, h3, h4⟩ := e
  refine ⟨h1, h3, h4, ?_⟩
  by_cases hpq : p = q
  · exact Or.inl hpq
  · exact Or.inr (ctx_digest_equal_implies_hash_collision H p q hp hq hpq h2)

/-- Equal leaf HASHES do not entail equal leaf ENCODINGS for an abstract hash. -/
theorem leafhash_eq_not_encoding_eq : ∃ (LH : Bytes → Bytes) (e1 e2 : Bytes), e1 ≠ e2 ∧ LH e1 = LH e2 :=
  ⟨fun _ => [], [0], [1], by decide, rfl⟩

/-- Complete transaction = bound-field projection + excluded fields (F-95). -/
structure FullTx where
  proj : Proj
  witness : List Bytes
  scriptSig : Bytes
  deriving DecidableEq
def msgOfFull (H : Bytes → Bytes) (alg : UInt8) (i : Nat) (lf : Bytes) (x : FullTx) : Bytes :=
  authMsg ⟨alg, H (txctxPre x.proj), i, lf⟩
def fx : FullTx := ⟨pA, [[1]], []⟩
def fy : FullTx := ⟨pA, [[2]], []⟩

/-- Same BQSAM v2 message does not imply the same complete transaction (structural; no acceptance claimed). -/
theorem same_msg_distinct_full_tx (H : Bytes → Bytes) (alg : UInt8) (i : Nat) (lf : Bytes) :
    fx ≠ fy ∧ fx.proj = fy.proj ∧ msgOfFull H alg i lf fx = msgOfFull H alg i lf fy :=
  ⟨by decide +kernel, rfl, rfl⟩

/-! ### Countermodels (concrete synthetic types) -/
abbrev TT := Tuple Nat Unit Nat
abbrev HH := Hist Nat Unit Nat Nat Nat
def t0 : TT := ⟨7, (), 0, 1⟩
def t1 : TT := ⟨7, (), 1, 2⟩
def accT : Nat → TT → Prop := fun _ _ => True
def hSignOnly : HH := [Ev.sigRequest 0 t0, Ev.sigGenerated 0 t0 0]
def hMulti : HH := [Ev.ownerAuth 7, Ev.sigRequest 0 t0, Ev.sigGenerated 0 t0 0]
def hGenOnly : HH := [Ev.sigGenerated 0 t0 0]
def hRepl : HH := [Ev.ownerAuth 7, Ev.sigRequest 0 t0, Ev.sigGenerated 0 t0 0, Ev.replace 7 8, Ev.abandon 7]
def hPub : HH := [Ev.publish 7, Ev.confirm 7]
def hK : HH := [Ev.sigGenerated 0 t0 5]
def hScope : HH := [Ev.ownerAuthScope 0 t0]

theorem cm_signed_not_auth : SignedTuple hSignOnly t0 ∧ ¬ AuthTx hSignOnly t0.tx :=
  ⟨⟨0, 0, by simp [hSignOnly]⟩, by simp [AuthTx, hSignOnly, t0]⟩
theorem cm_request_not_signed : Requested ([Ev.sigRequest 0 t0] : HH) 0 t0 ∧ ¬ SignedTuple ([Ev.sigRequest 0 t0] : HH) t0 :=
  ⟨by simp [Requested], by simp [SignedTuple]⟩
theorem cm_wobj_not_wdef : WObj accT hSignOnly 0 t0 ∧ ¬ WDef accT hSignOnly 0 t0 := by
  refine ⟨⟨trivial, by simp [AuthTx, hSignOnly, t0]⟩, ?_⟩
  intro h; obtain ⟨_, h2⟩ := h; exact h2 ⟨0, 0, by simp [hSignOnly]⟩
theorem cm_wdef_not_wobj_under_AAuthSign :
    AAuthSign hMulti ∧ PGenReq hMulti ∧ WDef accT hMulti 0 t1 ∧ ¬ WObj accT hMulti 0 t1 := by
  refine ⟨?_, ?_, ⟨trivial, by simp [SignedTuple, hMulti, t0, t1]⟩, ?_⟩
  · intro pre post k t h
    rcases pre with _ | ⟨a, _ | ⟨b, _ | ⟨c, rest⟩⟩⟩ <;> simp [hMulti] at h
    first
      | (try simp only [and_assoc] at h); obtain ⟨h1, h2, h3, -⟩ := h; subst h1 h2 h3; simp [t0]
      | simp_all [t0]
  · intro pre post k t m h
    rcases pre with _ | ⟨a, _ | ⟨b, _ | ⟨c, rest⟩⟩⟩ <;> simp [hMulti] at h
    first
      | (try simp only [and_assoc] at h); obtain ⟨h1, h2, h3, h4, h5, -⟩ := h; subst h1 h2 h3 h4 h5; simp
      | simp_all [t0]
  · intro h; obtain ⟨_, h2⟩ := h; exact h2 (by simp [AuthTx, hMulti, t1])
theorem cm_aauthsign_alone_insufficient :
    AAuthSign hGenOnly ∧ SignedTuple hGenOnly t0 ∧ ¬ AuthTx hGenOnly t0.tx := by
  refine ⟨?_, ⟨0, 0, by simp [hGenOnly]⟩, by simp [AuthTx, hGenOnly]⟩
  intro pre post k t h
  rcases pre with _ | ⟨a, _ | ⟨b, rest⟩⟩ <;> simp [hGenOnly] at h
theorem cm_replace_abandon : AuthTx hRepl 7 ∧ ¬ AuthTx hRepl 8 ∧ SignedTuple hRepl t0 :=
  ⟨by simp [AuthTx, hRepl], by simp [AuthTx, hRepl], ⟨0, 0, by simp [hRepl]⟩⟩
theorem cm_persist_after_lifecycle :
    SignedTuple (hSignOnly ++ [Ev.abandon 7, Ev.replace 7 8, Ev.publish 8, Ev.confirm 8]) t0 :=
  signed_mono _ _ cm_signed_not_auth.1
theorem cm_publish_confirm_not_auth : ¬ AuthTx hPub 7 := by simp [AuthTx, hPub]
theorem cm_per_key : SignedMsg hK 5 ∧ ¬ SignedMsgK hK 1 5 ∧ ¬ SignedTupleK hK 1 t0 :=
  ⟨⟨0, t0, by simp [hK]⟩, by simp [SignedMsgK, hK], by simp [SignedTupleK, hK]⟩
theorem cm_wdefK_not_wdef : WDefK accT hK 1 t0 ∧ ¬ WDef accT hK 1 t0 := by
  refine ⟨⟨trivial, by simp [SignedTupleK, hK]⟩, ?_⟩
  intro h; obtain ⟨_, h2⟩ := h; exact h2 ⟨0, 5, by simp [hK]⟩
theorem cm_intent_vs_recorded :
    (∃ (H : HH) (Intent : Nat → Prop), AuthTx H 7 ∧ ¬ Intent 7) ∧
    (∃ (H : HH) (Intent : Nat → Prop), Intent 7 ∧ ¬ AuthTx H 7) :=
  ⟨⟨[Ev.ownerAuth 7], fun _ => False, by simp [AuthTx], id⟩, ⟨[], fun _ => True, trivial, by simp [AuthTx]⟩⟩
theorem cm_emsg_without_policy : EMsg (fun (_ : Nat) (_ : TT) => (0 : Nat)) hSignOnly 0 t0 :=
  ⟨⟨t0, by simp [hSignOnly]⟩, by simp [AuthTx, hSignOnly, t0]⟩
theorem cm_scope_not_signed : WDefK accT hScope 0 t0 ∧ ¬ WObjC accT hScope 0 t0 := by
  refine ⟨⟨trivial, by simp [SignedTupleK, hScope]⟩, ?_⟩
  intro h; obtain ⟨_, h2⟩ := h; exact h2 (by simp [AuthScope, hScope])

/-! Candidate A (complete tx) vs Candidate B (projection) on excluded-field variants. -/
abbrev HF := Hist FullTx Unit Nat Nat Nat
def AuthB (H : HF) (p : Proj) : Prop := ∃ x, Ev.ownerAuth x ∈ H ∧ x.proj = p
theorem cand_A_vs_B : ¬ AuthTx ([Ev.ownerAuth fx] : HF) fy ∧ AuthB [Ev.ownerAuth fx] fy.proj := by
  refine ⟨?_, ⟨fx, by simp, rfl⟩⟩
  intro h; simp [AuthTx] at h; exact absurd h (by decide +kernel)
end BQS.CP9.Auth
#print axioms BQS.CP9.Auth.oa_ne_sr
#print axioms BQS.CP9.Auth.sr_ne_gen
#print axioms BQS.CP9.Auth.gen_imp_request
#print axioms BQS.CP9.Auth.request_imp_auth
#print axioms BQS.CP9.Auth.signed_imp_auth
#print axioms BQS.CP9.Auth.wobj_imp_wdef
#print axioms BQS.CP9.Auth.gen_imp_scope
#print axioms BQS.CP9.Auth.wobjC_imp_wdefK
#print axioms BQS.CP9.Auth.wobjC_iff_wdefK
#print axioms BQS.CP9.Auth.signedTupleK_imp
#print axioms BQS.CP9.Auth.signedMsgK_imp
#print axioms BQS.CP9.Auth.wdef_imp_wdefK
#print axioms BQS.CP9.Auth.auth_mono
#print axioms BQS.CP9.Auth.signed_mono
#print axioms BQS.CP9.Auth.signedMsgK_mono
#print axioms BQS.CP9.Auth.wdef_antitone
#print axioms BQS.CP9.Auth.emsg_forces_distinct_tx
#print axioms BQS.CP9.Auth.authMsg_eq_decompose
#print axioms BQS.CP9.Auth.leafhash_eq_not_encoding_eq
#print axioms BQS.CP9.Auth.same_msg_distinct_full_tx
#print axioms BQS.CP9.Auth.cm_signed_not_auth
#print axioms BQS.CP9.Auth.cm_request_not_signed
#print axioms BQS.CP9.Auth.cm_wobj_not_wdef
#print axioms BQS.CP9.Auth.cm_wdef_not_wobj_under_AAuthSign
#print axioms BQS.CP9.Auth.cm_aauthsign_alone_insufficient
#print axioms BQS.CP9.Auth.cm_replace_abandon
#print axioms BQS.CP9.Auth.cm_persist_after_lifecycle
#print axioms BQS.CP9.Auth.cm_publish_confirm_not_auth
#print axioms BQS.CP9.Auth.cm_per_key
#print axioms BQS.CP9.Auth.cm_wdefK_not_wdef
#print axioms BQS.CP9.Auth.cm_intent_vs_recorded
#print axioms BQS.CP9.Auth.cm_emsg_without_policy
#print axioms BQS.CP9.Auth.cm_scope_not_signed
#print axioms BQS.CP9.Auth.cand_A_vs_B
