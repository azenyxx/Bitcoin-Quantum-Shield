/-
  BQS V0.2 — CP9.3 — BQSAM v2 deterministic serialization (PO-BIND-001 serialization component).
  Source model (MANUAL translation) of crates/bqs-native/src/lib.rs (sha256 e76f48d9…):
    Tx/TxIn/TxOut l.36-40 · txctx_ser l.253-264 · txctx_hash_320 l.265-271 ·
    auth_message_320_with_ctx l.272-276 · constants l.11-14, 217-219.
  Scope: canonical projection of BOUND fields only (F-95). Witness and scriptSig are excluded by design.
  SHA-512 is an ABSTRACT function here; nothing about its injectivity or security is assumed.
  No `sorry`, no `axiom`, no `native_decide`.
-/
namespace BQS.CP9.Ser

abbrev Bytes := List UInt8

/-! ### Fixed-width little-endian encoding (Rust `to_le_bytes`; a k-byte cast keeps x mod 256^k) -/
def le : Nat → Nat → Bytes
  | 0, _ => []
  | k + 1, x => UInt8.ofNat (x % 256) :: le k (x / 256)

def leVal : Bytes → Nat
  | [] => 0
  | b :: bs => b.toNat + 256 * leVal bs

theorem le_length (k x : Nat) : (le k x).length = k := by
  induction k generalizing x with
  | zero => rfl
  | succ k ih => simp [le, ih]

theorem leVal_le (k x : Nat) (h : x < 256 ^ k) : leVal (le k x) = x := by
  induction k generalizing x with
  | zero => simp only [Nat.pow_zero] at h; simp only [le, leVal]; omega
  | succ k ih =>
    simp only [le, leVal]
    rw [ih (x / 256) (by rw [Nat.pow_succ] at h; omega)]
    simp; omega

/-! ### Canonical bound-field projection (F-95): exactly the fields txctx_ser writes -/
structure InRec where
  txid     : Bytes   -- prev_txid [u8;32]
  vout     : Nat     -- prev_vout u32
  value    : Nat     -- spent value u64
  script   : Bytes   -- spent script (length cast to u32)
  sequence : Nat     -- sequence u32
  deriving DecidableEq, Repr

structure OutRec where
  value  : Nat       -- u64
  script : Bytes     -- (length cast to u32)
  deriving DecidableEq, Repr

/-- Input count and output count are the list lengths (cast to u32 by Rust). -/
structure Proj where
  version  : Nat     -- i32, as its 32-bit two's-complement pattern (u32)
  locktime : Nat     -- u32
  ins      : List InRec
  outs     : List OutRec
  deriving DecidableEq, Repr

/-! ### Serializer (field order and widths of txctx_ser l.253-264) -/
def serIn (r : InRec) : Bytes :=
  r.txid ++ (le 4 r.vout ++ (le 8 r.value ++ (le 4 r.script.length ++ (r.script ++ le 4 r.sequence))))
def serOut (o : OutRec) : Bytes := le 8 o.value ++ (le 4 o.script.length ++ o.script)
def serList {α : Type} (f : α → Bytes) : List α → Bytes
  | [] => []
  | x :: xs => f x ++ serList f xs
def ser (p : Proj) : Bytes :=
  le 4 p.version ++ (le 4 p.locktime ++ (le 4 p.ins.length ++ (serList serIn p.ins ++
    (le 4 p.outs.length ++ serList serOut p.outs))))

/-! ### Admissible domain (F-V02-108). 2^32 = 4294967296, 2^64 = 18446744073709551616 -/
def InOK (r : InRec) : Prop :=
  r.txid.length = 32 ∧ r.vout < 4294967296 ∧ r.value < 18446744073709551616 ∧
  r.script.length < 4294967296 ∧ r.sequence < 4294967296
def OutOK (o : OutRec) : Prop := o.value < 18446744073709551616 ∧ o.script.length < 4294967296
def Adm (p : Proj) : Prop :=
  p.version < 4294967296 ∧ p.locktime < 4294967296 ∧ p.ins.length < 4294967296 ∧
  p.outs.length < 4294967296 ∧ (∀ r ∈ p.ins, InOK r) ∧ (∀ o ∈ p.outs, OutOK o)
instance (r : InRec) : Decidable (InOK r) := by unfold InOK; infer_instance
instance (o : OutRec) : Decidable (OutOK o) := by unfold OutOK; infer_instance
instance (p : Proj) : Decidable (Adm p) := by unfold Adm; infer_instance

/-! ### Independent decoder (a parser; it is not defined as an inverse) -/
def takeN (n : Nat) (b : Bytes) : Option (Bytes × Bytes) :=
  if n ≤ b.length then some (b.take n, b.drop n) else none
def rdLE (k : Nat) (b : Bytes) : Option (Nat × Bytes) :=
  match takeN k b with
  | some (h, r) => some (leVal h, r)
  | none => none
def rdIn (b : Bytes) : Option (InRec × Bytes) :=
  match takeN 32 b with
  | none => none
  | some (txid, b) => match rdLE 4 b with
    | none => none
    | some (vout, b) => match rdLE 8 b with
      | none => none
      | some (value, b) => match rdLE 4 b with
        | none => none
        | some (sl, b) => match takeN sl b with
          | none => none
          | some (script, b) => match rdLE 4 b with
            | none => none
            | some (sq, b) => some (⟨txid, vout, value, script, sq⟩, b)
def rdOut (b : Bytes) : Option (OutRec × Bytes) :=
  match rdLE 8 b with
  | none => none
  | some (value, b) => match rdLE 4 b with
    | none => none
    | some (sl, b) => match takeN sl b with
      | none => none
      | some (script, b) => some (⟨value, script⟩, b)
def rdMany {α : Type} (rd : Bytes → Option (α × Bytes)) : Nat → Bytes → Option (List α × Bytes)
  | 0, b => some ([], b)
  | n + 1, b => match rd b with
    | none => none
    | some (x, b) => match rdMany rd n b with
      | none => none
      | some (xs, b) => some (x :: xs, b)
def decode (b : Bytes) : Option Proj :=
  match rdLE 4 b with
  | none => none
  | some (v, b) => match rdLE 4 b with
    | none => none
    | some (lt, b) => match rdLE 4 b with
      | none => none
      | some (ni, b) => match rdMany rdIn ni b with
        | none => none
        | some (ins, b) => match rdLE 4 b with
          | none => none
          | some (no, b) => match rdMany rdOut no b with
            | none => none
            | some (outs, b) => if b = [] then some ⟨v, lt, ins, outs⟩ else none

/-! ### Round-trip lemmas -/
theorem takeN_app (l r : Bytes) (n : Nat) (h : l.length = n) : takeN n (l ++ r) = some (l, r) := by
  subst h; simp [takeN]

theorem rdLE_app (k x : Nat) (r : Bytes) (h : x < 256 ^ k) : rdLE k (le k x ++ r) = some (x, r) := by
  simp only [rdLE, takeN_app _ _ _ (le_length k x), leVal_le k x h]

theorem rdIn_app (x : InRec) (hx : InOK x) (rest : Bytes) : rdIn (serIn x ++ rest) = some (x, rest) := by
  obtain ⟨h1, h2, h3, h4, h5⟩ := hx
  simp only [rdIn, serIn, List.append_assoc]
  rw [takeN_app _ _ _ h1]; simp only
  rw [rdLE_app 4 _ _ (by simpa using h2)]; simp only
  rw [rdLE_app 8 _ _ (by simpa using h3)]; simp only
  rw [rdLE_app 4 _ _ (by simpa using h4)]; simp only
  rw [takeN_app _ _ _ rfl]; simp only
  rw [rdLE_app 4 _ _ (by simpa using h5)]

theorem rdOut_app (x : OutRec) (hx : OutOK x) (rest : Bytes) : rdOut (serOut x ++ rest) = some (x, rest) := by
  obtain ⟨h1, h2⟩ := hx
  simp only [rdOut, serOut, List.append_assoc]
  rw [rdLE_app 8 _ _ (by simpa using h1)]; simp only
  rw [rdLE_app 4 _ _ (by simpa using h2)]; simp only
  rw [takeN_app _ _ _ rfl]

theorem rdMany_app {α : Type} (rd : Bytes → Option (α × Bytes)) (f : α → Bytes) (ok : α → Prop)
    (hrd : ∀ x rest, ok x → rd (f x ++ rest) = some (x, rest)) :
    ∀ (xs : List α) (rest : Bytes), (∀ x ∈ xs, ok x) → rdMany rd xs.length (serList f xs ++ rest) = some (xs, rest) := by
  intro xs; induction xs with
  | nil => intro rest _; rfl
  | cons x xs ih =>
    intro rest hall
    simp only [List.length_cons, rdMany, serList, List.append_assoc]
    rw [hrd x _ (hall x (List.mem_cons_self ..))]; simp only
    rw [ih rest (fun y hy => hall y (List.mem_cons_of_mem _ hy))]

/-- Round trip on the admissible domain. -/
theorem decode_ser (p : Proj) (hp : Adm p) : decode (ser p) = some p := by
  obtain ⟨v, lt, ins, outs⟩ := p
  obtain ⟨hv, hl, hni, hno, hins, houts⟩ := hp
  simp only [decode, ser]
  rw [rdLE_app 4 _ _ (by simpa using hv)]; simp only
  rw [rdLE_app 4 _ _ (by simpa using hl)]; simp only
  rw [rdLE_app 4 _ _ (by simpa using hni)]; simp only
  rw [rdMany_app rdIn serIn InOK (fun x rest hx => rdIn_app x hx rest) ins _ hins]; simp only
  rw [rdLE_app 4 _ _ (by simpa using hno)]; simp only
  rw [← List.append_nil (serList serOut outs), rdMany_app rdOut serOut OutOK (fun x rest hx => rdOut_app x hx rest) outs [] houts]
  simp

/-- PRINCIPAL: injectivity of the txctx pre-hash serialization over admissible bound-field projections. -/
theorem ser_injective (p q : Proj) (hp : Adm p) (hq : Adm q) (h : ser p = ser q) : p = q := by
  have e := decode_ser p hp
  rw [h, decode_ser q hq] at e
  exact (Option.some.inj e).symm

/-- Finite-width boundary: the 4-byte encoding keeps only x mod 2^32 (the Rust `as u32` cast). -/
theorem le4_wraps : le 4 (4294967296 + 5) = le 4 5 := by decide

/-! ### BQSAM v2 message structure (auth_message_320_with_ctx l.272-276) -/
def MAGIC  : Bytes := [66, 81, 83, 65, 77]
def DOMAIN : Bytes := [98, 113, 115, 45, 110, 97, 116, 105, 118, 101, 45, 120, 47, 51, 50, 48, 45, 104, 105, 103, 104]
def TXCTX_TAG : Bytes := [66, 81, 83, 45, 51, 50, 48, 47, 116, 120, 99, 116, 120, 47, 118, 49]
def AUTHMSG_VERSION_320 : UInt8 := 2
def BIND_ALL : UInt8 := 0x00
def authPrefix : Bytes := MAGIC ++ (AUTHMSG_VERSION_320 :: UInt8.ofNat DOMAIN.length :: DOMAIN)

structure AuthFields where
  alg  : UInt8   -- alg.to_byte()
  ctx  : Bytes   -- [u8; 64] txctx digest
  idx  : Nat     -- usize, cast to u32
  leaf : Bytes   -- [u8; 40] leaf hash
  deriving DecidableEq

def authMsg (a : AuthFields) : Bytes :=
  authPrefix ++ (a.alg :: BIND_ALL :: (a.ctx ++ (le 4 a.idx ++ a.leaf)))
def AuthOK (a : AuthFields) : Prop := a.ctx.length = 64 ∧ a.idx < 4294967296 ∧ a.leaf.length = 40

/-- Unique decomposition of the encoded BQSAM v2 tuple (structural; NOT transaction-to-digest injectivity). -/
theorem authMsg_injective (a b : AuthFields) (ha : AuthOK a) (hb : AuthOK b) (h : authMsg a = authMsg b) : a = b := by
  obtain ⟨alg, ctx, idx, leaf⟩ := a
  obtain ⟨alg', ctx', idx', leaf'⟩ := b
  obtain ⟨hc, hi, hl⟩ := ha
  obtain ⟨hc', hi', hl'⟩ := hb
  simp only [authMsg, List.append_cancel_left_eq, List.cons.injEq] at h
  obtain ⟨halg, -, h⟩ := h
  obtain ⟨hctx, h⟩ := List.append_inj h (by simp_all)
  obtain ⟨hle, hleaf⟩ := List.append_inj h (by simp [le_length])
  have hidx : idx = idx' := by
    have e1 := leVal_le 4 idx (by simpa using hi)
    have e2 := leVal_le 4 idx' (by simpa using hi')
    rw [← e1, ← e2, hle]
  subst halg hctx hidx hleaf; rfl

/-! ### Cryptographic boundary (SHA-512 abstract; deterministic statements only) -/
/-- Pre-hash input of txctx_hash_320 (l.269): u8(len tag) ‖ tag ‖ txctx_ser. -/
def txctxPre (p : Proj) : Bytes := (UInt8.ofNat TXCTX_TAG.length :: TXCTX_TAG) ++ ser p

theorem txctxPre_injective (p q : Proj) (hp : Adm p) (hq : Adm q) (h : txctxPre p = txctxPre q) : p = q :=
  ser_injective p q hp hq (List.append_cancel_left h)

/-- Equal context digests for DISTINCT admissible projections are a collision of the hash on distinct inputs. -/
theorem ctx_digest_equal_implies_hash_collision (H : Bytes → Bytes) (p q : Proj) (hp : Adm p) (hq : Adm q)
    (hne : p ≠ q) (heq : H (txctxPre p) = H (txctxPre q)) :
    txctxPre p ≠ txctxPre q ∧ H (txctxPre p) = H (txctxPre q) :=
  ⟨fun e => hne (txctxPre_injective p q hp hq e), heq⟩

/-- Composition: equal BQSAM v2 messages (same alg/idx/leaf data shape) over distinct admissible projections
    force an H-collision on distinct pre-hash inputs (given |H(·)| = 64). -/
theorem authMsg_equal_implies_hash_collision (H : Bytes → Bytes) (hH : ∀ m, (H m).length = 64)
    (p q : Proj) (hp : Adm p) (hq : Adm q) (hne : p ≠ q) (alg alg' : UInt8) (i i' : Nat) (lf lf' : Bytes)
    (hi : i < 4294967296) (hi' : i' < 4294967296) (hl : lf.length = 40) (hl' : lf'.length = 40)
    (h : authMsg ⟨alg, H (txctxPre p), i, lf⟩ = authMsg ⟨alg', H (txctxPre q), i', lf'⟩) :
    txctxPre p ≠ txctxPre q ∧ H (txctxPre p) = H (txctxPre q) := by
  have e := authMsg_injective _ _ ⟨hH _, hi, hl⟩ ⟨hH _, hi', hl'⟩ h
  simp only [AuthFields.mk.injEq] at e
  exact ctx_digest_equal_implies_hash_collision H p q hp hq hne e.2.1

/-! ### Non-vacuity and boundary checks (synthetic data) -/
def inA : InRec := ⟨List.replicate 32 1, 0, 5000, [0x53, 0x28], 0xffffffff⟩
def inB : InRec := ⟨List.replicate 32 2, 7, 6000, [], 0⟩
def outA : OutRec := ⟨4999, [0x51]⟩
def pA : Proj := ⟨2, 0, [inA, inB], [outA]⟩
def pSwap : Proj := ⟨2, 0, [inB, inA], [outA]⟩
def pScript : Proj := ⟨2, 0, [inA, inB], [⟨4999, [0x51, 0x00]⟩]⟩
def pBad : Proj := ⟨2, 0, [⟨List.replicate 31 1, 0, 0, [], 0⟩], []⟩

theorem ex_adm : Adm pA := by decide
theorem ex_roundtrip : decode (ser pA) = some pA := by decide +kernel
theorem ex_order_matters : ser pA ≠ ser pSwap := by decide +kernel
theorem ex_script_length_matters : ser pA ≠ ser pScript := by decide +kernel
theorem ex_len : (ser pA).length = 12 + 2 * 52 + 2 + 0 + 4 + 13 := by decide +kernel
theorem ex_inadmissible : ¬ Adm pBad := by decide
theorem ex_trailing_rejected : decode (ser pA ++ [0]) = none := by decide +kernel
theorem ex_auth_len : (authMsg ⟨0x0b, List.replicate 64 7, 1, List.replicate 40 9⟩).length = 5 + 1 + 1 + 21 + 1 + 1 + 64 + 4 + 40 := by decide +kernel

end BQS.CP9.Ser

#eval decide (BQS.CP9.Ser.MAGIC = "BQSAM".toUTF8.data.toList)
#eval decide (BQS.CP9.Ser.DOMAIN = "bqs-native-x/320-high".toUTF8.data.toList)
#eval decide (BQS.CP9.Ser.TXCTX_TAG = "BQS-320/txctx/v1".toUTF8.data.toList)
#print axioms BQS.CP9.Ser.le_length
#print axioms BQS.CP9.Ser.leVal_le
#print axioms BQS.CP9.Ser.takeN_app
#print axioms BQS.CP9.Ser.rdLE_app
#print axioms BQS.CP9.Ser.rdIn_app
#print axioms BQS.CP9.Ser.rdOut_app
#print axioms BQS.CP9.Ser.rdMany_app
#print axioms BQS.CP9.Ser.decode_ser
#print axioms BQS.CP9.Ser.ser_injective
#print axioms BQS.CP9.Ser.le4_wraps
#print axioms BQS.CP9.Ser.authMsg_injective
#print axioms BQS.CP9.Ser.txctxPre_injective
#print axioms BQS.CP9.Ser.ctx_digest_equal_implies_hash_collision
#print axioms BQS.CP9.Ser.authMsg_equal_implies_hash_collision
#print axioms BQS.CP9.Ser.ex_adm
#print axioms BQS.CP9.Ser.ex_roundtrip
#print axioms BQS.CP9.Ser.ex_order_matters
#print axioms BQS.CP9.Ser.ex_script_length_matters
#print axioms BQS.CP9.Ser.ex_len
#print axioms BQS.CP9.Ser.ex_inadmissible
#print axioms BQS.CP9.Ser.ex_trailing_rejected
#print axioms BQS.CP9.Ser.ex_auth_len
#check @BQS.CP9.Ser.ser_injective
#check @BQS.CP9.Ser.decode_ser
#check @BQS.CP9.Ser.authMsg_injective
#check @BQS.CP9.Ser.ctx_digest_equal_implies_hash_collision
#check @BQS.CP9.Ser.authMsg_equal_implies_hash_collision
