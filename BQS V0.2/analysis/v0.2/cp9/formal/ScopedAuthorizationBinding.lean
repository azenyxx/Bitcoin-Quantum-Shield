/-
  BQS V0.2 — CP9.5 — Scoped authorization (Candidate C, D7-P1-R1 overlay) and post-commitment message correspondence.
  Imports frozen CP9.3 (fb2485f6…) and CP9.4 (6c7a80f1…) unchanged.
  Source model (MANUAL translation) of crates/bqs-native/src/lib.rs e76f48d9…:
    parse_leaf l.160-166 · h320/leaf_hash_320 l.223-228 · txctx_hash_320 l.265-271 · auth_message_320_with_ctx l.272-276 ·
    auth_message_320 l.277-281 · sign_input_320 l.282-285 · verify_input_320(_core) l.287-313 (ctxh l.289/312, pq::verify l.313);
    crates/bqs-pqcrypto/src/lib.rs AlgId l.9-16 (to_byte/from_byte).
  SHA-512 (Hc) and leaf_hash_320 (Hl) are ABSTRACT functions; only output lengths are assumed where stated.
  Layers kept separate: model (definitions) · specification (W-OBJ-C overlay) · operational policy (named hypotheses) ·
  implementation (manual correspondence only; nothing here is an implementation fact).
-/
import AuthorizationHistory

namespace BQS.CP9.Scope
open BQS.CP9.Ser BQS.CP9.Auth

/-- AlgId (bqs-pqcrypto l.9). -/
inductive Alg | s128 | s256
  deriving DecidableEq, Repr
def Alg.toByte : Alg → UInt8
  | .s128 => 0x01
  | .s256 => 0x02
def Alg.ofByte (b : UInt8) : Option Alg :=
  if b = 0x01 then some .s128 else if b = 0x02 then some .s256 else none
def LEAF_VERSION_320 : UInt8 := 0xb3

theorem Alg.toByte_injective {a b : Alg} (h : a.toByte = b.toByte) : a = b := by
  cases a <;> cases b <;> first | rfl | exact absurd h (by decide)
theorem Alg.ofByte_toByte (a : Alg) : Alg.ofByte a.toByte = some a := by cases a <;> decide

/-- Concrete scope body (F-V02-112). Key identity is carried separately (AMB-22: identity semantics left abstract).
    proj: CP9.3 projection; its InRec list carries the spent-output association (value, script) per input.
    leaf: leaf ENCODING (witness[1]); it determines the public-key VALUE via parse_leaf. Leaf OCCURRENCE (tree position)
    and target UTXO identity are not part of the signed message and are not represented here. -/
structure Body where
  proj : Proj
  idx  : Nat
  leaf : Bytes
  alg  : Alg
  deriving DecidableEq

def BodyOK (b : Body) : Prop := Adm b.proj ∧ b.idx < b.proj.ins.length
instance (b : Body) : Decidable (BodyOK b) := by unfold BodyOK; infer_instance

def spentOf (p : Proj) : List (Nat × Bytes) := p.ins.map (fun r => (r.value, r.script))
abbrev STuple := Tuple Proj (List (Nat × Bytes)) (Bytes × Alg)
abbrev SHist (K : Type) := Hist Proj (List (Nat × Bytes)) (Bytes × Alg) K Bytes
/-- Mapping to the CP9.4 Tuple (tx := projection, spent := paired spent data, leaf := (encoding, alg)). -/
def toTuple (b : Body) : STuple := ⟨b.proj, spentOf b.proj, b.idx, (b.leaf, b.alg)⟩

theorem toTuple_injective {b b' : Body} (h : toTuple b = toTuple b') : b = b' := by
  obtain ⟨p, i, l, a⟩ := b
  obtain ⟨p', i', l', a'⟩ := b'
  simp only [toTuple, Tuple.mk.injEq, Prod.mk.injEq] at h
  obtain ⟨rfl, -, rfl, rfl, rfl⟩ := h
  rfl

/-! ### Source-derived message construction -/
/-- auth_message_320_with_ctx l.272-276, in Rust push order. -/
def withCtxSrc (ctx : Bytes) (idx : Nat) (lh : Bytes) (a : Alg) : Bytes :=
  MAGIC ++ [AUTHMSG_VERSION_320] ++ [UInt8.ofNat DOMAIN.length] ++ DOMAIN ++ [a.toByte] ++ [BIND_ALL] ++ ctx ++ le 4 idx ++ lh
/-- auth_message_320 l.277-281 (spent/inputs pairing is structural in Proj; the l.267 length check is subsumed). -/
def authMessage320Src (Hc : Bytes → Bytes) (p : Proj) (idx : Nat) (lh : Bytes) (a : Alg) : Option Bytes :=
  if idx < p.ins.length then some (withCtxSrc (Hc (txctxPre p)) idx lh a) else none
/-- sign_input_320 l.282-285: message only (pq::sign not modelled); alg fixed to SLH-DSA-SHA2-256s. -/
def signInput320Msg (Hc : Bytes → Bytes) (Hl : UInt8 → Bytes → Bytes) (p : Proj) (idx : Nat) (leaf : Bytes) : Option Bytes :=
  authMessage320Src Hc p idx (Hl LEAF_VERSION_320 leaf) Alg.s256
/-- verify_input_320_core l.290-313, message slice only. Earlier rejections (witness shape, commitment path,
    parse_leaf template) are abstracted; `a` is the alg parsed from the leaf; the guard mirrors l.292, 303, 309. -/
def verifierMsg (Hc : Bytes → Bytes) (Hl : UInt8 → Bytes → Bytes) (ctxh : Option Bytes) (p : Proj) (idx : Nat)
    (ctrl0 : UInt8) (leaf : Bytes) (a : Alg) : Option Bytes :=
  if idx < p.ins.length ∧ ctrl0 = LEAF_VERSION_320 ∧ a = Alg.s256 then
    match ctxh with
    | some c => some (withCtxSrc c idx (Hl ctrl0 leaf) a)
    | none => authMessage320Src Hc p idx (Hl ctrl0 leaf) a
  else none

/-- Scope message (model). -/
def msgB (Hc : Bytes → Bytes) (Hl : UInt8 → Bytes → Bytes) (b : Body) : Bytes :=
  authMsg ⟨b.alg.toByte, Hc (txctxPre b.proj), b.idx, Hl LEAF_VERSION_320 b.leaf⟩
def msgOfT (Hc : Bytes → Bytes) (Hl : UInt8 → Bytes → Bytes) {K : Type} : K → STuple → Bytes :=
  fun _ t => authMsg ⟨t.leaf.2.toByte, Hc (txctxPre t.tx), t.idx, Hl LEAF_VERSION_320 t.leaf.1⟩

theorem withCtxSrc_eq (ctx : Bytes) (idx : Nat) (lh : Bytes) (a : Alg) :
    withCtxSrc ctx idx lh a = authMsg ⟨a.toByte, ctx, idx, lh⟩ := by
  simp [withCtxSrc, authMsg, authPrefix, List.append_assoc]

/-- Cached = uncached verifier message, UNDER the cache-correctness hypothesis P-CACHE-OK (c = txctx digest). -/
theorem verifier_cached_eq_uncached (Hc : Bytes → Bytes) (Hl : UInt8 → Bytes → Bytes) (c : Bytes) (p : Proj)
    (idx : Nat) (ctrl0 : UInt8) (leaf : Bytes) (a : Alg) (hcache : c = Hc (txctxPre p)) :
    verifierMsg Hc Hl (some c) p idx ctrl0 leaf a = verifierMsg Hc Hl none p idx ctrl0 leaf a := by
  subst hcache
  by_cases hg : idx < p.ins.length ∧ ctrl0 = LEAF_VERSION_320 ∧ a = Alg.s256
  · unfold verifierMsg authMessage320Src
    first | simp only [if_pos hg, if_pos hg.1] | simp [hg]
  · unfold verifierMsg; simp only [if_neg hg]

/-- A stale 64-byte cache entry changes the verifier message (needs no hash property). -/
theorem cached_stale_changes_msg (Hc : Bytes → Bytes) (Hl : UInt8 → Bytes → Bytes) (c : Bytes) (p : Proj)
    (idx : Nat) (ctrl0 : UInt8) (leaf : Bytes) (a : Alg)
    (hg : idx < p.ins.length ∧ ctrl0 = LEAF_VERSION_320 ∧ a = Alg.s256) (hi : idx < 4294967296)
    (hc : c.length = 64) (hd : (Hc (txctxPre p)).length = 64) (hl : (Hl ctrl0 leaf).length = 40)
    (hne : c ≠ Hc (txctxPre p)) :
    verifierMsg Hc Hl (some c) p idx ctrl0 leaf a ≠ verifierMsg Hc Hl none p idx ctrl0 leaf a := by
  unfold verifierMsg authMessage320Src
  first | simp only [if_pos hg, if_pos hg.1] | simp [hg]
  intro h
  have h' := Option.some.inj h
  rw [withCtxSrc_eq, withCtxSrc_eq] at h'
  have e := authMsg_injective _ _ ⟨hc, hi, hl⟩ ⟨hd, hi, hl⟩ h'
  simp only [AuthFields.mk.injEq] at e
  exact hne e.2.1

/-- Source-level agreement: the library signer message equals the uncached verifier message (verifier side). -/
theorem signer_eq_verifier_uncached (Hc : Bytes → Bytes) (Hl : UInt8 → Bytes → Bytes) (p : Proj) (idx : Nat)
    (leaf : Bytes) (hidx : idx < p.ins.length) :
    signInput320Msg Hc Hl p idx leaf = verifierMsg Hc Hl none p idx LEAF_VERSION_320 leaf Alg.s256 := by
  have hg : idx < p.ins.length ∧ LEAF_VERSION_320 = LEAF_VERSION_320 ∧ Alg.s256 = Alg.s256 := ⟨hidx, rfl, rfl⟩
  unfold verifierMsg signInput320Msg
  rw [if_pos hg]

theorem signer_eq_verifier_cached (Hc : Bytes → Bytes) (Hl : UInt8 → Bytes → Bytes) (c : Bytes) (p : Proj)
    (idx : Nat) (leaf : Bytes) (hidx : idx < p.ins.length) (hcache : c = Hc (txctxPre p)) :
    signInput320Msg Hc Hl p idx leaf = verifierMsg Hc Hl (some c) p idx LEAF_VERSION_320 leaf Alg.s256 := by
  rw [verifier_cached_eq_uncached Hc Hl c p idx _ leaf _ hcache]
  exact signer_eq_verifier_uncached Hc Hl p idx leaf hidx

/-- The library signer constructs exactly the scope message of ⟨p, idx, leaf, s256⟩. -/
theorem signer_msg_eq_scope_msg (Hc : Bytes → Bytes) (Hl : UInt8 → Bytes → Bytes) (p : Proj) (idx : Nat)
    (leaf : Bytes) (hidx : idx < p.ins.length) :
    signInput320Msg Hc Hl p idx leaf = some (msgB Hc Hl ⟨p, idx, leaf, Alg.s256⟩) := by
  unfold signInput320Msg authMessage320Src
  (rw [if_pos hidx, withCtxSrc_eq]) <;> rfl

/-! ### Operational-policy layer (named hypotheses; NOT implementation facts) -/
section Policy
variable {K : Type}

/-- P-SIGNER-LIB (operational, OPEN): every generation event in H was produced by sign_input_320 on its tuple. -/
def PSignerLib (Hc : Bytes → Bytes) (Hl : UInt8 → Bytes → Bytes) (H : SHist K) : Prop :=
  ∀ k t m, Ev.sigGenerated k t m ∈ H → t.leaf.2 = Alg.s256 ∧ signInput320Msg Hc Hl t.tx t.idx t.leaf.1 = some m

/-- P-MSG-OK (CP9.4) follows from P-SIGNER-LIB plus the source-derived signer model. -/
theorem signerLib_imp_PMsgOK (Hc : Bytes → Bytes) (Hl : UInt8 → Bytes → Bytes) (H : SHist K)
    (hs : PSignerLib Hc Hl H) : PMsgOK (msgOfT Hc Hl) H := by
  intro k t m hm
  obtain ⟨ha, hsm⟩ := hs k t m hm
  unfold signInput320Msg authMessage320Src at hsm
  split at hsm
  · have e := Option.some.inj hsm
    rw [← e, withCtxSrc_eq]; simp only [msgOfT, ha]
  · cases hsm

/-- CP9.4 generic inclusion specialises to concrete scopes: SignedTuple_k ⊆ AuthScope (one-way). -/
theorem scoped_signed_imp_authScope (H : SHist K) (hs : PAuthScope H) (hg : PGenReq H) {k : K} {b : Body}
    (h : SignedTupleK H k (toTuple b)) : AuthScope H k (toTuple b) :=
  gen_imp_scope H hs hg h

/-- P-OA-AUTHENTIC (F-V02-113, trust boundary): a recorded scoped OA reflects actual owner approval `Appr`. -/
def POAAuthentic (Appr : K → Body → Prop) (H : SHist K) : Prop := ∀ k b, AuthScope H k (toTuple b) → Appr k b

theorem signed_imp_owner_intent (Appr : K → Body → Prop) (H : SHist K) (hs : PAuthScope H) (hg : PGenReq H)
    (hauth : POAAuthentic Appr H) {k : K} {b : Body} (h : SignedTupleK H k (toTuple b)) : Appr k b :=
  hauth k b (gen_imp_scope H hs hg h)

/-- The message does not depend on the key identity (key-indexing gap). -/
theorem msg_key_independent (Hc : Bytes → Bytes) (Hl : UInt8 → Bytes → Bytes) (k k' : K) (t : STuple) :
    msgOfT Hc Hl k t = msgOfT Hc Hl k' t := rfl
end Policy

/-! ### Message classification and E_MSG reduction -/
theorem msg_eq_classify (Hc : Bytes → Bytes) (Hl : UInt8 → Bytes → Bytes) (hc : ∀ m, (Hc m).length = 64)
    (hl : ∀ v m, (Hl v m).length = 40) (b b' : Body) (hb : BodyOK b) (hb' : BodyOK b') (hne : b ≠ b')
    (h : msgB Hc Hl b = msgB Hc Hl b') :
    b.alg = b'.alg ∧ b.idx = b'.idx ∧ Hl LEAF_VERSION_320 b.leaf = Hl LEAF_VERSION_320 b'.leaf ∧
    ((b.proj ≠ b'.proj ∧ txctxPre b.proj ≠ txctxPre b'.proj ∧ Hc (txctxPre b.proj) = Hc (txctxPre b'.proj)) ∨
     (b.proj = b'.proj ∧ b.leaf ≠ b'.leaf)) := by
  obtain ⟨p, i, lf, a⟩ := b
  obtain ⟨p', i', lf', a'⟩ := b'
  obtain ⟨hp, hi⟩ := hb
  obtain ⟨hp', hi'⟩ := hb'
  try dsimp only at hi
  try dsimp only at hi'
  try dsimp only at hp
  try dsimp only at hp'
  have hp0 := hp; obtain ⟨_, _, hni, _, _, _⟩ := hp0
  have hp0' := hp'; obtain ⟨_, _, hni', _, _, _⟩ := hp0'
  have h32 : i < 4294967296 := by omega
  have h32' : i' < 4294967296 := by omega
  have e := authMsg_eq_decompose Hc hc p p' hp hp' a.toByte a'.toByte i i' (Hl LEAF_VERSION_320 lf)
    (Hl LEAF_VERSION_320 lf') h32 h32' (hl _ _) (hl _ _) h
  obtain ⟨ha, hieq, hlf, hor⟩ := e
  have ha' : a = a' := Alg.toByte_injective ha
  refine ⟨ha', hieq, hlf, ?_⟩
  rcases hor with hpq | hcol
  · right; refine ⟨hpq, ?_⟩
    intro hle; apply hne; subst hpq hle ha' hieq; rfl
  · left; obtain ⟨hpre, hdig⟩ := hcol
    exact ⟨fun hpq => hpre (congrArg txctxPre hpq), hpre, hdig⟩

/-- Under P-AUTH-SCOPE + P-GEN-REQ + P-MSG-OK and well-formed signed scopes, E_MSG for scope b reduces to a
    DIFFERENT signed scope b' under the SAME key with equal alg and index, and either a txctx-digest collision on
    distinct pre-hash inputs or a leaf-hash collision on distinct leaf encodings (same projection). -/
theorem emsg_scoped_reduction {K : Type} (Hc : Bytes → Bytes) (Hl : UInt8 → Bytes → Bytes)
    (hc : ∀ m, (Hc m).length = 64) (hl : ∀ v m, (Hl v m).length = 40) (H : SHist K)
    (hs : PAuthScope H) (hg : PGenReq H) (hm : PMsgOK (msgOfT Hc Hl) H)
    (hwf : ∀ k t m, Ev.sigGenerated k t m ∈ H → ∃ b, BodyOK b ∧ t = toTuple b)
    {k : K} {b : Body} (hb : BodyOK b) (hsig : SignedMsgK H k (msgB Hc Hl b)) (hna : ¬ AuthScope H k (toTuple b)) :
    ∃ b', SignedTupleK H k (toTuple b') ∧ b' ≠ b ∧ b'.alg = b.alg ∧ b'.idx = b.idx ∧
      Hl LEAF_VERSION_320 b'.leaf = Hl LEAF_VERSION_320 b.leaf ∧
      ((b'.proj ≠ b.proj ∧ txctxPre b'.proj ≠ txctxPre b.proj ∧ Hc (txctxPre b'.proj) = Hc (txctxPre b.proj)) ∨
       (b'.proj = b.proj ∧ b'.leaf ≠ b.leaf)) := by
  obtain ⟨t', hmem⟩ := hsig
  obtain ⟨b', hb', rfl⟩ := hwf _ _ _ hmem
  have hmsg : msgB Hc Hl b' = msgB Hc Hl b := (hm _ _ _ hmem).symm
  have hne : b' ≠ b := by
    intro e; subst e; exact hna (gen_imp_scope H hs hg ⟨_, hmem⟩)
  exact ⟨b', ⟨_, hmem⟩, hne, msg_eq_classify Hc Hl hc hl b' b hb' hb hne hmsg⟩

/-! ### Countermodels and non-vacuity (synthetic; degenerate hashes are NOT SHA-512) -/
def Hc0 : Bytes → Bytes := fun m => List.replicate 64 (UInt8.ofNat m.length)
def Hl0 : UInt8 → Bytes → Bytes := fun v _ => List.replicate 40 v
def b0 : Body := ⟨pA, 0, [0x01, 0x02, 0x03], Alg.s256⟩
def b1 : Body := ⟨pA, 0, [0x09], Alg.s256⟩
def pV3 : Proj := ⟨3, 0, [inA, inB], [outA]⟩
def b2 : Body := ⟨pV3, 0, [0x01, 0x02, 0x03], Alg.s256⟩
def hS0 : SHist Nat := [Ev.ownerAuthScope 0 (toTuple b0)]

/-- F-V02-115: an approved scope need not be signed; the one-way policy holds on this history. -/
theorem cm_scope_approved_unsigned :
    PAuthScope hS0 ∧ PGenReq hS0 ∧ AuthScope hS0 0 (toTuple b0) ∧ ¬ SignedTupleK hS0 0 (toTuple b0) := by
  refine ⟨?_, ?_, by simp [AuthScope, hS0], by simp [SignedTupleK, hS0]⟩
  · intro pre post k t h
    rcases pre with _ | ⟨a, rest⟩ <;> simp [hS0] at h
  · intro pre post k t m h
    rcases pre with _ | ⟨a, rest⟩ <;> simp [hS0] at h
/-- F-V02-113: a recorded scoped OA does not establish actual owner approval. -/
theorem cm_recorded_not_intent : AuthScope hS0 0 (toTuple b0) ∧ ¬ POAAuthentic (fun (_ : Nat) (_ : Body) => False) hS0 :=
  ⟨by simp [AuthScope, hS0], fun h => h 0 b0 (by simp [AuthScope, hS0])⟩
theorem ex_body_ok : BodyOK b0 ∧ BodyOK b1 ∧ BodyOK b2 := by decide
theorem ex_msg_len : (msgB Hc0 Hl0 b0).length = 138 := by decide +kernel
theorem ex_signer_verifier :
    signInput320Msg Hc0 Hl0 pA 0 [1, 2, 3] = verifierMsg Hc0 Hl0 none pA 0 0xb3 [1, 2, 3] Alg.s256 ∧
    signInput320Msg Hc0 Hl0 pA 0 [1, 2, 3] ≠ none := by decide +kernel
theorem ex_stale_cache :
    verifierMsg Hc0 Hl0 (some (List.replicate 64 0)) pA 0 0xb3 [1, 2, 3] Alg.s256 ≠
    verifierMsg Hc0 Hl0 none pA 0 0xb3 [1, 2, 3] Alg.s256 := by decide +kernel
theorem ex_verifier_rejects :
    verifierMsg Hc0 Hl0 none pA 0 0xb0 [1, 2, 3] Alg.s256 = none ∧
    verifierMsg Hc0 Hl0 none pA 2 0xb3 [1, 2, 3] Alg.s256 = none ∧
    verifierMsg Hc0 Hl0 none pA 0 0xb3 [1, 2, 3] Alg.s128 = none := by decide +kernel
/-- Leaf-hash branch is reachable (same projection, distinct encodings, equal Hl). -/
theorem ex_leafhash_branch : b0 ≠ b1 ∧ msgB Hc0 Hl0 b0 = msgB Hc0 Hl0 b1 := by decide +kernel
/-- Digest branch is reachable (distinct admissible projections, equal Hc). -/
theorem ex_digest_branch : b0 ≠ b2 ∧ msgB Hc0 Hl0 b0 = msgB Hc0 Hl0 b2 := by decide +kernel
end BQS.CP9.Scope
#print axioms BQS.CP9.Scope.Alg.toByte_injective
#print axioms BQS.CP9.Scope.Alg.ofByte_toByte
#print axioms BQS.CP9.Scope.toTuple_injective
#print axioms BQS.CP9.Scope.withCtxSrc_eq
#print axioms BQS.CP9.Scope.verifier_cached_eq_uncached
#print axioms BQS.CP9.Scope.cached_stale_changes_msg
#print axioms BQS.CP9.Scope.signer_eq_verifier_uncached
#print axioms BQS.CP9.Scope.signer_eq_verifier_cached
#print axioms BQS.CP9.Scope.signer_msg_eq_scope_msg
#print axioms BQS.CP9.Scope.signerLib_imp_PMsgOK
#print axioms BQS.CP9.Scope.scoped_signed_imp_authScope
#print axioms BQS.CP9.Scope.signed_imp_owner_intent
#print axioms BQS.CP9.Scope.msg_key_independent
#print axioms BQS.CP9.Scope.msg_eq_classify
#print axioms BQS.CP9.Scope.emsg_scoped_reduction
#print axioms BQS.CP9.Scope.cm_scope_approved_unsigned
#print axioms BQS.CP9.Scope.cm_recorded_not_intent
#print axioms BQS.CP9.Scope.ex_body_ok
#print axioms BQS.CP9.Scope.ex_msg_len
#print axioms BQS.CP9.Scope.ex_signer_verifier
#print axioms BQS.CP9.Scope.ex_stale_cache
#print axioms BQS.CP9.Scope.ex_verifier_rejects
#print axioms BQS.CP9.Scope.ex_leafhash_branch
#print axioms BQS.CP9.Scope.ex_digest_branch
