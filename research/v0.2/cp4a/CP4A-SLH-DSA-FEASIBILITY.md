# CP4A — SLH-DSA-SHA2-256s feasibility: experiment mapping and architecture

**Base:** `v0.2-research` @ `0e2d8d6`. **Status:** research analysis. No status promotion; canonical definitions unchanged.

## 1. Canonical experiment → signature experiment (G2)
The canonical objective (`BQS-SECURITY-OBJECTIVE-V0.2.md` §1–3) is unchanged. The signature layer enters only after disclosure.

| Element | Canonical BQS (A2–A4) | HK22 Thm 3 / EasyCrypt Thm 4 (SPHINCS+) | Gap |
|---|---|---|---|
| Hash access | H_512, H_256 quantum-accessible ROs; every party queries them | Quantum queries to tweakable hashes (q_i per function); PRF/PRF_msg as PRFs | Single shared H_512 serves H, T_l, H_msg/MGF1, PRF_msg (HMAC) **and** H320. HK22 treats them as independent functions → domain-separation obligation (§4) |
| Query budget | Q = every oracle query, incl. precomputation and verification | q_i = queries to the specific function (Lemma 3: reduction makes 2q) | Each q_i ≤ Q (each Th evaluation is one oracle query in the RO model). Conservative mapping: set every q_i = Q |
| Signing | A2: 1 owner-authorized signature; A3: q_s classical; A-CLASSICAL-SIGN | q_s classical signing queries | Matches; quantum signing excluded on both sides |
| Keys / targets | T ≤ 2^40 commitments, any-target win; A-SEED-IND (independent PK.seed, SK.seed) | Single key; **no multi-user theorem** (MULTI-USER-V0.5) | Multi-user requires the U·Adv hybrid (probability loss) |
| Disclosure | A2: leaf, pk, path, one signature | pk public from the start; signatures from oracle | A1 hiding no longer applies post-disclosure (NATIVE320 §A2) |
| Message tracking | Win iff the owner never authorized tx; message = BQSAM_v2(tx) | Win iff the message was never queried (EUF-CMA) | EUF-CMA suffices **only via** injective tx binding: PO-BIND-001 (CANDIDATE), PO-BIND-002/003 (OPEN, CP6) |
| Precomputation | Counted in Q, no non-uniform advice | Uniform adversary | Matches |
| Key reuse | A4: reuse moves all sharing UTXOs to A2 | n/a | Reuse removes the A1 hiding for every UTXO sharing the key |

**Notion hierarchy.** BQS does not need strong unforgeability. A second, different witness on an *authorized* tx is not a canonical win. EUF-CMA with message BQSAM_v2(tx), plus transaction binding, is necessary and sufficient for the signature term. Unauthorized transaction acceptance additionally depends on verifier conformance (E_OTHER / PO-IMPL-*), which is separate.

**Restricted experiment (labelled RESTRICTED, does not replace the objective).** The matrix in `cp4a_feasibility_output.txt` evaluates the single-key bound with the U-key hybrid. **Interpretation call:** one key per target under A-SEED-IND, so U = T.

## 2. Parameter reconciliation (G1)
Verified exactly by `cp4a_feasibility.py` P1: n = 32, h = 64 = d·h′ (8·8), a = 14, k = 22, w = 16, len = 67 (64 + 3), m = 47, |pk| = 64 B, |sig| = (1 + k(1+a) + h + d·len)·n = 29,792 B. The pinned implementation is `slh-dsa` 0.1.0 (Cargo.lock), using `Sha2_256s` (`crates/bqs-pqcrypto/src/lib.rs`, AlgId 0x02). The instantiation is from `SLH-DSA-THEOREM-MAPPING.md` (frozen, not re-derived): F and PRF use SHA-256; H, T_l, H_msg/MGF1 and PRF_msg use SHA-512.

## 3. Security dependencies and the FIPS 205 versus SPHINCS+ distinction
- **WOTS+ (len 67, w 16):** SM-UD, SM-TCR, SM-PRE and SM-DSPR of F. The w factor comes from HK22's WOTS-TW repair.
- **FORS (k 22, a 14):** ITSR of H_msg (conjectured), plus SM-TCR and SM-PRE of F and SM-TCR of T_k.
- **XMSS and hypertree (d 8, h′ 8):** SM-TCR of H and T_l.
- **Randomization:** PRF_msg (HMAC-SHA-512) and the R prefix of H_msg/MGF1.
- **Seed pseudorandomness:** PRF of SK.seed (SHA-256 keyed through its input; assumption).
- **SHA-256/SHA-512 interaction:** within each hash, the functions share one oracle, separated only by input format.

The proofs (HK22 2022/346, Barbosa et al. 2024/910) are for SPHINCS+ round 3 with simple tweakable hashes. FIPS 205 differs: compressed ADRS, the SHA-512 choice for categories 3 and 5, the M′ message-prefix formatting in the external interface, and padding layouts. **Transfer to FIPS 205 is an assumption (PO-SIG-004), not a theorem.** ePrint 2026/632 claims a FIPS 205-specific tight analysis without SM-DSPR. It is recorded from its abstract only, **not audited and not applied**.

## 4. Signing-time shared-oracle dependencies (§9)
CP2D's A1 domain-separation argument excludes signing-time SHA-512 calls (CP2D-DOMAIN-SEPARATION-PROOF l. 51). It does **not** transfer to A2–A4. New obligations, recorded here only (registry unchanged):
- **O-CP4A-DS1:** In the H_512 RO model, show that the H_msg/MGF1 input sets (R-prefixed), the ADRS-tweaked H/T_l inputs and the H320 leaf/branch inputs are pairwise disjoint or programmable independently, under adversarially chosen R in A2/A3.
- **O-CP4A-DS2:** PRF security of HMAC-SHA-512 keyed by SK.prf when its compression oracle is shared with the adversary (QROM, classical signing).
- **O-CP4A-DS3:** An adaptive-signing (A3) ITSR bound for H_msg with quantum H_512 access (PO-SIG-002).
