/-
  BQS V0.2 — CP9.1 — PO-A1-001 / A1-INC (logical event inclusion)
  Source statements: research/v0.2/cp3a/CP3A-A1-SECURITY-THEOREM.md (canonical acceptance
  predicate F-V02-032, static facts C1–C3, Theorem A1-INC) and research/v0.2/cp2c/
  CP2C-DEPENDENT-MERKLE-PROOF.md (accepted opening language).
  Hash functions are ABSTRACT parameters: nothing here says anything about SHA-512/SHA-256.
  No `sorry`, no `axiom`, no `native_decide`.
-/
namespace BQS.CP9

abbrev Byte  := UInt8
abbrev Bytes := List Byte

/-- Abstract hash interface: leaf_hash_320(ver, leaf) and one branch step (incl. its
    canonical child ordering). Arbitrary functions; no properties are assumed. -/
structure Params where
  HL : Byte → Bytes → Bytes
  HB : Bytes → Bytes → Bytes

def LEAF_VERSION_320 : Byte := 0xb3
def OP_3 : Byte := 0x53

/-! ### CP2C / EXP-H320 accepted opening language (independent of the implementation model) -/
structure Opening where
  ver  : Byte
  leaf : Bytes
  path : List Bytes

def openingRoot (P : Params) (o : Opening) : Bytes :=
  o.path.foldl P.HB (P.HL o.ver o.leaf)

/-- CP2C: ver = LEAF_VERSION_320, any leaf ℓ, 0 ≤ m ≤ 32 chunks c_i ∈ Y (40 bytes), v_m = ρ. -/
def h320Accepts (P : Params) (rho : Bytes) (o : Opening) : Prop :=
  o.ver = LEAF_VERSION_320 ∧ o.path.length ≤ 32 ∧ (∀ c ∈ o.path, c.length = 40) ∧ openingRoot P o = rho

/-! ### Specification of the verifier (C1–C3), modelled on raw witness/ctrl bytes -/
/-- Branch chain over the raw control-block tail, 40 bytes per step (C3). -/
def chain (P : Params) : Nat → Bytes → Bytes → Bytes
  | 0,     v, _ => v
  | n + 1, v, b => chain P n (P.HB v (b.take 40)) (b.drop 40)

/-- C3: commitment check of `verify_input_320_core` (performed before parse_leaf / pq::verify).
    Witness layout [sig, leaf, ctrl]; ctrl = ver ‖ c_1 ‖ … ‖ c_m. -/
def coreCommitOK (P : Params) (spk : Bytes) : List Bytes → Bool
  | [_sig, leaf, c0 :: rest] =>
      c0 == LEAF_VERSION_320 && rest.length % 40 == 0 && decide (rest.length / 40 ≤ 32) &&
      chain P (rest.length / 40) (P.HL c0 leaf) rest == spk.drop 2
  | _ => false

structure TxIn  where
  prevout : Nat × Nat
  witness : List Bytes
structure TxOut where
  script : Bytes
  value  : Nat
abbrev Tx := List TxIn

/-- `verify_input_any`: C1 dispatch on spent[j].script (len 42, byte 0x28), C2 spk := spent[j].script,
    C3 commitment check, then an ARBITRARY post-commitment check `post` (leaf parsing, signature
    verification, lifecycle-dependent behaviour), and an ARBITRARY rule `other` for other scripts. -/
def verifyAny {S : Type} (P : Params) (post : S → Tx → List TxOut → Nat → Bool)
    (other : Tx → List TxOut → Nat → Bool) (s : S) (tx : Tx) (spent : List TxOut) (j : Nat) : Bool :=
  match spent[j]?, tx[j]? with
  | some o, some inp =>
      if o.script.length == 42 && o.script[1]? == some 0x28 then
        coreCommitOK P o.script inp.witness && post s tx spent j
      else other tx spent j
  | _, _ => false

/-! ### Canonical A1 win predicate (F-V02-032) -/
def canonicalSpk (rho : Bytes) : Bytes := OP_3 :: 0x28 :: rho

/-- Challenger-designated target i: canonical outpoint, commitment ρ_i (40 bytes) and amount. -/
structure Target where
  outpoint : Nat × Nat
  rho      : Bytes
  value    : Nat
  hrho     : rho.length = 40

def A1Win {S : Type} (P : Params) (post : S → Tx → List TxOut → Nat → Bool)
    (other : Tx → List TxOut → Nat → Bool) (s : S) (t : Target) (tx : Tx) (w : List Bytes)
    (spent : List TxOut) : Prop :=
  ∃ j, (tx[j]?).map TxIn.prevout = some t.outpoint ∧ (tx[j]?).map TxIn.witness = some w ∧
       spent[j]? = some ⟨canonicalSpk t.rho, t.value⟩ ∧ verifyAny P post other s tx spent j = true

/-! ### Extraction (B reads w directly): (w[2][0], w[1], w[2][1..] split into 40-byte chunks) -/
def chunks : Nat → Bytes → List Bytes
  | 0,     _ => []
  | n + 1, b => b.take 40 :: chunks n (b.drop 40)

def extract : List Bytes → Option Opening
  | [_sig, leaf, c0 :: rest] => some ⟨c0, leaf, chunks (rest.length / 40) rest⟩
  | _ => none

/-! ### Lemmas -/
theorem chain_eq_fold (P : Params) : ∀ (n : Nat) (v b : Bytes), chain P n v b = (chunks n b).foldl P.HB v := by
  intro n; induction n with
  | zero => intro v b; rfl
  | succ n ih => intro v b; simp [chain, chunks, ih]

theorem length_chunks : ∀ (n : Nat) (b : Bytes), (chunks n b).length = n := by
  intro n; induction n with
  | zero => intro b; rfl
  | succ n ih => intro b; simp [chunks, ih]

theorem chunks_len40 : ∀ (n : Nat) (b : Bytes), b.length = 40 * n → ∀ c ∈ chunks n b, c.length = 40 := by
  intro n; induction n with
  | zero => intro b _ c hc; simp [chunks] at hc
  | succ n ih =>
    intro b hb c hc
    simp only [chunks, List.mem_cons] at hc
    rcases hc with rfl | hc
    · simp [List.length_take]; omega
    · exact ih (b.drop 40) (by simp [List.length_drop]; omega) c hc

/-! ### Main theorem: PO-A1-001 refinement A1-INC (logical event inclusion) -/
theorem PO_A1_001_A1_INC {S : Type} (P : Params) (post : S → Tx → List TxOut → Nat → Bool)
    (other : Tx → List TxOut → Nat → Bool) (s : S) (t : Target) (tx : Tx) (w : List Bytes)
    (spent : List TxOut) (hwin : A1Win P post other s t tx w spent) :
    ∃ o, extract w = some o ∧ h320Accepts P t.rho o := by
  obtain ⟨j, _hp, hw, hs, hv⟩ := hwin
  unfold verifyAny at hv
  rw [hs] at hv
  cases htx : tx[j]? with
  | none => rw [htx] at hw; simp at hw
  | some inp =>
    rw [htx] at hw hv
    simp only [Option.map_some, Option.some.injEq] at hw
    have hlen : (canonicalSpk t.rho).length = 42 := by simp [canonicalSpk, t.hrho]
    have hb1 : (canonicalSpk t.rho)[1]? = some 0x28 := by simp [canonicalSpk]
    simp only [hlen, hb1, beq_self_eq_true, Bool.and_self, ite_true, Bool.and_eq_true] at hv
    have hcore := hv.1
    rw [hw] at hcore
    match w, hcore with
    | [sig, leaf, c0 :: rest], hcore =>
      simp only [coreCommitOK, Bool.and_eq_true, beq_iff_eq, decide_eq_true_eq] at hcore
      obtain ⟨⟨⟨h0, hmod⟩, hle⟩, hch⟩ := hcore
      refine ⟨_, rfl, h0, ?_, ?_, ?_⟩
      · simp [length_chunks]; exact hle
      · exact chunks_len40 _ _ (by omega)
      · simp only [openingRoot]
        rw [← chain_eq_fold]
        simpa [canonicalSpk] using hch

/-! ### Non-vacuity witnesses (concrete abstract instance) -/
def Pdemo : Params := { HL := fun _ _ => List.replicate 40 0, HB := fun _ c => c }
def rhoDemo : Bytes := List.replicate 40 7
def tDemo : Target := ⟨(0, 0), rhoDemo, 1000, by decide⟩
def wDemo : List Bytes := [[], [1, 2, 3], 0xb3 :: List.replicate 40 7]
def txDemo : Tx := [⟨(0, 0), wDemo⟩]
def spentDemo : List TxOut := [⟨canonicalSpk rhoDemo, 1000⟩]

/-- The premises are satisfiable: a concrete winning instance exists. -/
theorem nonvacuous_win : A1Win (S := Unit) Pdemo (fun _ _ _ _ => true) (fun _ _ _ => false) () tDemo txDemo wDemo spentDemo :=
  ⟨0, rfl, rfl, rfl, by decide⟩

/-- The verifier is not universally accepting: one flipped chunk byte is rejected. -/
theorem verifier_rejects_mutation :
    verifyAny (S := Unit) Pdemo (fun _ _ _ _ => true) (fun _ _ _ => false) ()
      [⟨(0, 0), [[], [1, 2, 3], 0xb3 :: 8 :: List.replicate 39 7]⟩] spentDemo 0 = false := by decide

/-- The opening language is not universal: a wrong leaf version is rejected for every P, ρ. -/
theorem h320_rejects_wrong_version (P : Params) (rho : Bytes) (l : Bytes) (cs : List Bytes) :
    ¬ h320Accepts P rho ⟨0x00, l, cs⟩ := by
  intro h
  have h1 := h.1
  dsimp only at h1
  exact absurd h1 (by decide)

/-- A failing post-commitment check (e.g. signature) blocks the win even with a valid opening. -/
theorem post_check_matters :
    ¬ A1Win (S := Unit) Pdemo (fun _ _ _ _ => false) (fun _ _ _ => false) () tDemo txDemo wDemo spentDemo := by
  rintro ⟨j, _, _, hs, hv⟩
  cases j with
  | zero => revert hv; decide
  | succ k => simp [spentDemo] at hs

end BQS.CP9

#print axioms BQS.CP9.PO_A1_001_A1_INC
#print axioms BQS.CP9.nonvacuous_win
#print axioms BQS.CP9.verifier_rejects_mutation
#print axioms BQS.CP9.post_check_matters

-- CP9.1-R2 (F-V02-102): complete axiom audit and statement record for all eight declarations
#print axioms BQS.CP9.chain_eq_fold
#print axioms BQS.CP9.length_chunks
#print axioms BQS.CP9.chunks_len40
#print axioms BQS.CP9.h320_rejects_wrong_version
#check @BQS.CP9.PO_A1_001_A1_INC
#check @BQS.CP9.chain_eq_fold
#check @BQS.CP9.length_chunks
#check @BQS.CP9.chunks_len40
#check @BQS.CP9.nonvacuous_win
#check @BQS.CP9.verifier_rejects_mutation
#check @BQS.CP9.h320_rejects_wrong_version
#check @BQS.CP9.post_check_matters
