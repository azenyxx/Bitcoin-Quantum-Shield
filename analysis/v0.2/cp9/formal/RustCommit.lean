/-
  BQS V0.2 — CP9.2 — Rust commitment-path refinement (sub-obligation of PO-IMPL-001).
  Operational model hand-derived from crates/bqs-native/src/lib.rs (sha256 e76f48d9…):
    h320 l.224-227 · leaf_hash_320 l.228 · branch_320 l.230-234 · verify_input_320 l.288 ·
    verify_input_320_core l.290-314 · verify_input_any l.316-323 · constants l.7, 215-221.
  Specification: frozen A1Inc.R2.lean (sha256 2d0b7f5d…), imported unchanged as module A1IncR2.
  The model is a MANUAL TRANSLATION; its correspondence to the Rust source is NOT machine-checked.
  No `sorry`, no `axiom`, no `native_decide`.
-/
import A1IncR2

namespace BQS.CP9.Rust
open BQS.CP9

/-- Representation invariant for Rust `[u8; 40]`. -/
structure D40 where
  bytes : Bytes
  len40 : bytes.length = 40

/-- Hash interface of lib.rs: `h320(tag, data) -> [u8;40]` (l.224) and CompactSize `compact` (l.58), both ABSTRACT.
    No property (collision resistance, RO behaviour, domain separation) is assumed. -/
structure RustHash where
  h320    : Bytes → Bytes → D40
  compact : Nat → Bytes

def leafTag   : Bytes := "BQS-320/leaf/v1".toUTF8.data.toList
def branchTag : Bytes := "BQS-320/branch/v1".toUTF8.data.toList

/-- Rust slice comparison `a <= b` (lexicographic) used by branch_320 l.232. -/
def lexLe : Bytes → Bytes → Bool
  | [], _ => true
  | _ :: _, [] => false
  | x :: xs, y :: ys => if x < y then true else if y < x then false else lexLe xs ys

/-- leaf_hash_320 (l.228): h320(tag_leaf, ver ‖ compact(len) ‖ script). -/
def leafHash (R : RustHash) (ver : Byte) (script : Bytes) : D40 :=
  R.h320 leafTag (ver :: (R.compact script.length ++ script))

/-- branch_320 (l.230-234): canonical ordering, then h320(tag_branch, lo ‖ hi). -/
def branchB (R : RustHash) (a b : Bytes) : Bytes :=
  (R.h320 branchTag (if lexLe a b then a ++ b else b ++ a)).bytes

/-- ADAPTER to the accepted abstract interface (the only link between the two models). -/
def toParams (R : RustHash) : Params := { HL := fun v l => (leafHash R v l).bytes, HB := branchB R }

/-- `ctrl[1..].chunks(40)` (l.307): Rust `slice::chunks`, structural recursion with ample fuel. -/
def chunksAux : Nat → Bytes → List Bytes
  | 0, _ => []
  | f + 1, b => if b = [] then [] else b.take 40 :: chunksAux f (b.drop 40)
def rustChunks (b : Bytes) : List Bytes := chunksAux b.length b

inductive Err where
  | SpentOutputsMismatch | InputIndex | NotNativeOutput | ExperimentalDisabled | ScriptSigNotEmpty
  | WitnessTooLarge | WitnessItemCount | ControlBlockMalformed | UnknownLeafVersion | PathTooDeep
  | CommitmentMismatch | ProgramLength | Post
  deriving Repr, DecidableEq

structure RIn where
  prevout   : Nat × Nat
  scriptSig : Bytes
  witness   : List Bytes
structure RTx where
  inputs : List RIn
structure ExpConfig where
  enabled : Bool

def MAX_DEPTH_320   : Nat := 32
def MAX_WITNESS_320 : Nat := 33000

/-- l.300-308 then hand-off to post-commitment checks l.309-313 (`post`, abstract). -/
def commit320 (R : RustHash) (post : Bytes → Except Err Unit) (spk : Bytes) : List Bytes → Except Err Unit
  | [_sig, leaf, ctrl] =>
    match ctrl with
    | [] => .error .ControlBlockMalformed
    | c0 :: tl =>
      if tl.length % 40 ≠ 0 then .error .ControlBlockMalformed else
      if c0 ≠ LEAF_VERSION_320 then .error .UnknownLeafVersion else
      if tl.length / 40 > MAX_DEPTH_320 then .error .PathTooDeep else
      if (rustChunks tl).foldl (branchB R) (leafHash R c0 leaf).bytes ≠ spk.drop 2 then .error .CommitmentMismatch else
      post (leafHash R c0 leaf).bytes
  | _ => .error .WitnessItemCount

/-- verify_input_320_core (l.290-314) with ctxh = None (= verify_input_320, l.288). -/
def rustCore320 (R : RustHash) (post : RTx → List TxOut → Nat → Bytes → Except Err Unit)
    (cfg : ExpConfig) (tx : RTx) (spent : List TxOut) (idx : Nat) : Except Err Unit :=
  if spent.length ≠ tx.inputs.length then .error .SpentOutputsMismatch else
  match spent[idx]?, tx.inputs[idx]? with
  | some o, some inp =>
    if ¬ (o.script.length = 42 ∧ o.script[0]? = some OP_3 ∧ o.script[1]? = some 0x28) then .error .NotNativeOutput else
    if cfg.enabled = false then .error .ExperimentalDisabled else
    if inp.scriptSig ≠ [] then .error .ScriptSigNotEmpty else
    if (inp.witness.map List.length).sum > MAX_WITNESS_320 then .error .WitnessTooLarge else
    commit320 R (post tx spent idx) o.script inp.witness
  | _, _ => .error .InputIndex

/-- verify_input_any (l.316-323); `v256` abstracts the frozen BQS-256 rule. -/
def rustVerifyAny (R : RustHash) (post : RTx → List TxOut → Nat → Bytes → Except Err Unit)
    (v256 : RTx → List TxOut → Nat → Except Err Unit) (cfg : ExpConfig) (tx : RTx) (spent : List TxOut) (idx : Nat) :
    Except Err Unit :=
  if spent.length ≠ tx.inputs.length then .error .SpentOutputsMismatch else
  match spent[idx]? with
  | none => .error .InputIndex
  | some o =>
    if o.script.length ≥ 2 ∧ o.script[0]? = some OP_3 then
      if o.script.length = 34 ∧ o.script[1]? = some 0x20 then v256 tx spent idx
      else if o.script.length = 42 ∧ o.script[1]? = some 0x28 then rustCore320 R post cfg tx spent idx
      else .error .ProgramLength
    else .error .NotNativeOutput

/-! ### Representation invariants -/
theorem leafHash_len (R : RustHash) (v : Byte) (l : Bytes) : (leafHash R v l).bytes.length = 40 := (leafHash R v l).len40
theorem branchB_len (R : RustHash) (a b : Bytes) : (branchB R a b).length = 40 := (R.h320 _ _).len40
theorem fold_len40 (R : RustHash) (cs : List Bytes) (v : Bytes) (hv : v.length = 40) :
    (cs.foldl (branchB R) v).length = 40 := by
  induction cs generalizing v with
  | nil => simpa using hv
  | cons c cs ih => exact ih _ (branchB_len R v c)

/-! ### Substantive lemma: Rust slice::chunks(40) = specification chunking under exact divisibility -/
theorem chunksAux_eq : ∀ (m f : Nat) (b : Bytes), b.length = 40 * m → m ≤ f → chunksAux f b = chunks m b := by
  intro m; induction m with
  | zero =>
    intro f b hb _
    have : b = [] := List.eq_nil_of_length_eq_zero (by omega)
    subst this; cases f <;> simp [chunksAux, chunks]
  | succ m ih =>
    intro f b hb hf
    cases f with
    | zero => omega
    | succ f =>
      have hne : b ≠ [] := by intro h; subst h; simp only [List.length_nil] at hb; omega
      have e : chunksAux (f + 1) b = b.take 40 :: chunksAux f (b.drop 40) := by simp [chunksAux, hne]
      rw [e, ih f (b.drop 40) (by simp only [List.length_drop]; omega) (by omega)]
      rfl

theorem rustChunks_eq (tl : Bytes) (h : tl.length % 40 = 0) : rustChunks tl = chunks (tl.length / 40) tl :=
  chunksAux_eq _ _ _ (by omega) (by omega)

/-! ### Principal result: commitment-path refinement (model ⇒ accepted spec predicate) -/
theorem RustCommitmentPath_refines_spec (R : RustHash) (post : Bytes → Except Err Unit) (spk : Bytes) (w : List Bytes)
    (h : commit320 R post spk w = .ok ()) : coreCommitOK (toParams R) spk w = true := by
  rcases w with _ | ⟨s, _ | ⟨leaf, _ | ⟨ctrl, _ | ⟨x, rest⟩⟩⟩⟩
  · simp [commit320] at h
  · simp [commit320] at h
  · simp [commit320] at h
  · rcases ctrl with _ | ⟨c0, tl⟩
    · simp [commit320] at h
    · simp only [commit320] at h
      split at h
      · cases h
      · rename_i hmod
        split at h
        · cases h
        · rename_i hver
          split at h
          · cases h
          · rename_i hdep
            split at h
            · cases h
            · rename_i hroot
              have hmod' : tl.length % 40 = 0 := by omega
              have hver' : c0 = LEAF_VERSION_320 := Decidable.of_not_not hver
              have hroot' := Decidable.of_not_not hroot
              simp only [MAX_DEPTH_320] at hdep
              simp only [coreCommitOK, Bool.and_eq_true, beq_iff_eq, decide_eq_true_eq]
              refine ⟨⟨⟨hver', hmod'⟩, by omega⟩, ?_⟩
              rw [chain_eq_fold, ← rustChunks_eq tl hmod']
              exact hroot'
  · simp [commit320] at h

/-- Preliminary checks + commitment path of verify_input_320_core. -/
theorem rustCore320_commit (R : RustHash) (post : RTx → List TxOut → Nat → Bytes → Except Err Unit) (cfg : ExpConfig)
    (tx : RTx) (spent : List TxOut) (idx : Nat) (h : rustCore320 R post cfg tx spent idx = .ok ())
    (o : TxOut) (inp : RIn) (ho : spent[idx]? = some o) (hi : tx.inputs[idx]? = some inp) :
    o.script.length = 42 ∧ o.script[0]? = some OP_3 ∧ o.script[1]? = some 0x28 ∧
    coreCommitOK (toParams R) o.script inp.witness = true := by
  unfold rustCore320 at h
  split at h
  · cases h
  · rw [ho, hi] at h
    dsimp only at h
    split at h
    · cases h
    · rename_i hnat
      have hn := Decidable.of_not_not hnat
      split at h
      · cases h
      · split at h
        · cases h
        · split at h
          · cases h
          · exact ⟨hn.1, hn.2.1, hn.2.2, RustCommitmentPath_refines_spec R _ _ _ h⟩

/-- Dispatch: for a 42-byte OP_3 0x28 script, acceptance by verify_input_any is acceptance by the 320 core. -/
theorem rustVerifyAny_320 (R : RustHash) (post : RTx → List TxOut → Nat → Bytes → Except Err Unit)
    (v256 : RTx → List TxOut → Nat → Except Err Unit) (cfg : ExpConfig) (tx : RTx) (spent : List TxOut) (idx : Nat)
    (o : TxOut) (ho : spent[idx]? = some o) (h0 : o.script[0]? = some OP_3) (hl : o.script.length = 42)
    (h1 : o.script[1]? = some 0x28) (h : rustVerifyAny R post v256 cfg tx spent idx = .ok ()) :
    rustCore320 R post cfg tx spent idx = .ok () := by
  unfold rustVerifyAny at h
  split at h
  · cases h
  · rw [ho] at h
    dsimp only at h
    have c1 : o.script.length ≥ 2 ∧ o.script[0]? = some OP_3 := ⟨by omega, h0⟩
    have c2 : ¬ (o.script.length = 34 ∧ o.script[1]? = some 0x20) := by intro hc; omega
    have c3 : o.script.length = 42 ∧ o.script[1]? = some 0x28 := ⟨hl, h1⟩
    rw [if_pos c1, if_neg c2, if_pos c3] at h
    exact h

/-! ### Composition with the accepted A1-INC theorem (input-level acceptance only) -/
def toSpecTx (tx : RTx) : Tx := tx.inputs.map (fun i => ⟨i.prevout, i.witness⟩)

theorem RustAccept_canonical_implies_H320_opening (R : RustHash) (post : RTx → List TxOut → Nat → Bytes → Except Err Unit)
    (v256 : RTx → List TxOut → Nat → Except Err Unit) (cfg : ExpConfig) (t : Target) (tx : RTx)
    (spent : List TxOut) (j : Nat) (w : List Bytes)
    (hprev : (tx.inputs[j]?).map RIn.prevout = some t.outpoint)
    (hwit : (tx.inputs[j]?).map RIn.witness = some w)
    (hspent : spent[j]? = some ⟨canonicalSpk t.rho, t.value⟩)
    (hacc : rustVerifyAny R post v256 cfg tx spent j = .ok ()) :
    ∃ o, extract w = some o ∧ h320Accepts (toParams R) t.rho o := by
  have hlen : (canonicalSpk t.rho).length = 42 := by simp [canonicalSpk, t.hrho]
  have h0 : (canonicalSpk t.rho)[0]? = some OP_3 := by simp [canonicalSpk]
  have h1 : (canonicalSpk t.rho)[1]? = some 0x28 := by simp [canonicalSpk]
  have hcore := rustVerifyAny_320 R post v256 cfg tx spent j _ hspent h0 hlen h1 hacc
  cases hi : tx.inputs[j]? with
  | none => rw [hi] at hwit; simp at hwit
  | some inp =>
    rw [hi] at hwit hprev
    simp only [Option.map_some, Option.some.injEq] at hwit hprev
    obtain ⟨-, -, -, hc⟩ := rustCore320_commit R post cfg tx spent j hcore _ inp hspent hi
    have hc' : coreCommitOK (toParams R) (canonicalSpk t.rho) inp.witness = true := hc
    apply PO_A1_001_A1_INC (S := Unit) (toParams R) (fun _ _ _ _ => true) (fun _ _ _ => false) () t (toSpecTx tx) w spent
    refine ⟨j, ?_, ?_, hspent, ?_⟩
    · simp [toSpecTx, List.getElem?_map, hi, hprev]
    · simp [toSpecTx, List.getElem?_map, hi, hwit]
    · unfold verifyAny
      rw [hspent]
      simp only [toSpecTx, List.getElem?_map, hi, Option.map_some]
      have hcond : ((canonicalSpk t.rho).length == 42 && (canonicalSpk t.rho)[1]? == some 0x28) = true := by
        rw [hlen, h1]; rfl
      rw [if_pos hcond, hc']; rfl

/-- Decidable equality of verifier results (used only to evaluate the concrete demonstrations in the kernel). -/
instance : DecidableEq (Except Err Unit) := fun a b =>
  match a, b with
  | .ok (), .ok () => isTrue rfl
  | .error e1, .error e2 => if h : e1 = e2 then isTrue (by rw [h]) else isFalse (fun h' => h (by cases h'; rfl))
  | .ok _, .error _ => isFalse (fun h => by cases h)
  | .error _, .ok _ => isFalse (fun h => by cases h)

/-! ### Non-vacuity and rejection (demonstration stand-in hash; NOT a cryptographic primitive) -/
def Rdemo : RustHash :=
  { h320 := fun _ d => ⟨(d ++ List.replicate 40 0).take 40, by simp only [List.length_take, List.length_append, List.length_replicate]; omega⟩,
    compact := fun n => [n.toUInt8] }
def leafDemo : Bytes := [1, 2, 3]
def tailDemo : Bytes := List.replicate 40 9
def wDemo : List Bytes := [[], leafDemo, 0xb3 :: tailDemo]
def rhoDemo : Bytes := (rustChunks tailDemo).foldl (branchB Rdemo) (leafHash Rdemo 0xb3 leafDemo).bytes
theorem rhoDemo_len : rhoDemo.length = 40 := fold_len40 _ _ _ (leafHash_len _ _ _)
def tDemo : Target := ⟨(0, 0), rhoDemo, 1000, rhoDemo_len⟩
def mkTx (w : List Bytes) : RTx := ⟨[⟨(0, 0), [], w⟩]⟩
def spentWith (s : Bytes) : List TxOut := [⟨s, 1000⟩]
def postOK  : RTx → List TxOut → Nat → Bytes → Except Err Unit := fun _ _ _ _ => .ok ()
def postBad : RTx → List TxOut → Nat → Bytes → Except Err Unit := fun _ _ _ _ => .error .Post
def v256None : RTx → List TxOut → Nat → Except Err Unit := fun _ _ _ => .error .ProgramLength

theorem demo_accepts : rustVerifyAny Rdemo postOK v256None ⟨true⟩ (mkTx wDemo) (spentWith (canonicalSpk rhoDemo)) 0 = .ok () := by decide +kernel
theorem demo_rejects_wrong_root : rustVerifyAny Rdemo postOK v256None ⟨true⟩ (mkTx wDemo) (spentWith (canonicalSpk (List.replicate 40 0))) 0 = .error .CommitmentMismatch := by decide +kernel
theorem demo_rejects_leaf_version : rustVerifyAny Rdemo postOK v256None ⟨true⟩ (mkTx [[], leafDemo, 0xb4 :: tailDemo]) (spentWith (canonicalSpk rhoDemo)) 0 = .error .UnknownLeafVersion := by decide +kernel
theorem demo_rejects_malformed_ctrl : rustVerifyAny Rdemo postOK v256None ⟨true⟩ (mkTx [[], leafDemo, 0xb3 :: List.replicate 39 9]) (spentWith (canonicalSpk rhoDemo)) 0 = .error .ControlBlockMalformed := by decide +kernel
theorem demo_rejects_depth : rustVerifyAny Rdemo postOK v256None ⟨true⟩ (mkTx [[], leafDemo, 0xb3 :: List.replicate (33 * 40) 9]) (spentWith (canonicalSpk rhoDemo)) 0 = .error .PathTooDeep := by decide +kernel
theorem demo_rejects_arity : rustVerifyAny Rdemo postOK v256None ⟨true⟩ (mkTx [leafDemo, 0xb3 :: tailDemo]) (spentWith (canonicalSpk rhoDemo)) 0 = .error .WitnessItemCount := by decide +kernel
theorem demo_rejects_no_op3 : rustVerifyAny Rdemo postOK v256None ⟨true⟩ (mkTx wDemo) (spentWith (0x52 :: 0x28 :: rhoDemo)) 0 = .error .NotNativeOutput := rfl
theorem demo_rejects_disabled : rustVerifyAny Rdemo postOK v256None ⟨false⟩ (mkTx wDemo) (spentWith (canonicalSpk rhoDemo)) 0 = .error .ExperimentalDisabled := by decide +kernel
theorem demo_rejects_post : rustVerifyAny Rdemo postBad v256None ⟨true⟩ (mkTx wDemo) (spentWith (canonicalSpk rhoDemo)) 0 = .error .Post := by decide +kernel
/-- The composition corollary's premises are satisfiable. -/
theorem demo_composition : ∃ o, extract wDemo = some o ∧ h320Accepts (toParams Rdemo) tDemo.rho o :=
  RustAccept_canonical_implies_H320_opening Rdemo postOK v256None ⟨true⟩ tDemo (mkTx wDemo) (spentWith (canonicalSpk rhoDemo)) 0 wDemo rfl rfl rfl demo_accepts

end BQS.CP9.Rust
#print axioms BQS.CP9.Rust.RustCommitmentPath_refines_spec
#print axioms BQS.CP9.Rust.rustCore320_commit
#print axioms BQS.CP9.Rust.rustVerifyAny_320
#print axioms BQS.CP9.Rust.RustAccept_canonical_implies_H320_opening
#print axioms BQS.CP9.Rust.chunksAux_eq
#print axioms BQS.CP9.Rust.rustChunks_eq
#print axioms BQS.CP9.Rust.leafHash_len
#print axioms BQS.CP9.Rust.branchB_len
#print axioms BQS.CP9.Rust.fold_len40
#print axioms BQS.CP9.Rust.rhoDemo_len
#print axioms BQS.CP9.Rust.demo_accepts
#print axioms BQS.CP9.Rust.demo_rejects_wrong_root
#print axioms BQS.CP9.Rust.demo_rejects_leaf_version
#print axioms BQS.CP9.Rust.demo_rejects_malformed_ctrl
#print axioms BQS.CP9.Rust.demo_rejects_depth
#print axioms BQS.CP9.Rust.demo_rejects_arity
#print axioms BQS.CP9.Rust.demo_rejects_no_op3
#print axioms BQS.CP9.Rust.demo_rejects_disabled
#print axioms BQS.CP9.Rust.demo_rejects_post
#print axioms BQS.CP9.Rust.demo_composition
#check @BQS.CP9.Rust.RustCommitmentPath_refines_spec
#check @BQS.CP9.Rust.rustCore320_commit
#check @BQS.CP9.Rust.rustVerifyAny_320
#check @BQS.CP9.Rust.RustAccept_canonical_implies_H320_opening
