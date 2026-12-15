# CP2E — Leaf entropy of actual BQS leaves (T1-ENT) and the higher-moment key-generation lemma

Status: candidate, pending independent review. Nothing here promotes a verification status. QSEC128-NOT-ESTABLISHED is unchanged.

## 1. Exact dependence of the leaf input (G2)

Source: `crates/bqs-native/src/lib.rs` (`leaf_script` l.159, `leaf_hash_320` l.228, `compact` l.58); `crates/bqs-pqcrypto/src/lib.rs` (`keygen_from_seeds` l.66); slh-dsa 0.1.0 (`signing_key.rs` `from_seed`, `verifying_key.rs` `to_bytes`).

The leaf-domain message after the tag is:

ℓ = 0xb3 ‖ 0x44 ‖ 0x01 ‖ 0x02 ‖ 0x40 ‖ PK.seed (32 B) ‖ PK.root (32 B) ‖ 0xbb (70 bytes)

| Input | Influence on ℓ |
|---|---|
| PK.seed | Copied directly. It is also the tweak prefix of every key-generation hash input. |
| SK.seed | Only through PK.root, via the PRF inputs. |
| SK.prf | **None.** `from_seed` stores it; key generation never reads it (it is used only by PRF_msg at signing time). It is not counted. |
| PK.root | Copied directly. PK.root = f_R(PK.seed, SK.seed). |
| SHA-256 (F, PRF) and SHA-512 (H, T_l) | Through f_R only. |
| Public metadata | Six constant bytes (leaf version, length, template bytes, algorithm id). These carry no entropy. |
| Seed policy | External. `keygen_from_seeds` generates no randomness, and no production entropy source exists (F-116/F-125). |

Since the metadata is constant, ℓ ↔ (PK.seed, PK.root) is a bijection. Hence Pred(ℓ | ·) = Pred(PK | ·).

Three quantities are kept distinct:
- the serialized length (512 bits);
- the security strength of an RBG (a computational notion);
- the information-theoretic conditional predictability Pred_avg (used below).

**R** (interpretation call) denotes the full realization of every non-commitment oracle that key generation can touch: all of SHA-256, SHA-512 outside the BQS domains, and the ideal function h* of the CP2D coupling. Conditioning on the full functions is conservative: it can only increase Pred_avg compared with what Q queries reveal.

## 2. Seed models

- **A (assumption A-SEED-IND):** for every key, PK.seed and SK.seed are independent and uniform on {0,1}^256. They are jointly independent of the oracles, of r₀ and of the other keys. This is a mathematical assumption, **not** a property of the current implementation.
- **B:** (SK.seed, SK.prf, PK.seed) = KDF(m), where m is a single 256-bit master seed.
- **C:** a wider master seed of s_m bits with a domain-separated KDF. It is analyzed only as far as it bears on the obstruction in §6.

## 3. Key-generation circuit (see the query inventory)

For fixed p = PK.seed, slh_keygen_internal is a **fixed straight-line program** of C = 274,943 oracle gates. Its addresses do not depend on data; only the values flowing between gates do.

- Every gate input has the form p ‖ 0^k ‖ ADRSc ‖ data.
- Within one execution, the ADRSc values are pairwise distinct, so every gate input is distinct. This was enumerated by script. PRF and F messages are both 118 bytes but differ in the type byte ADRSc[9] (5 vs 0). H and T_l messages have different lengths and types.
- SK.seed enters only as the data of the 17,152 PRF gates.

Two gates of different executions (same p) can have equal inputs only if they occupy the **same position** in the circuit (same address) and carry equal data.

## 4. Lemma K (k-wise root collision)

Fix p. Let a₁, …, a_k be iid uniform 256-bit SK.seeds. Let R be a uniform random function on all key-generation inputs; outputs truncated to n = 32 bytes are uniform on {0,1}^256. Then:

**P_k(p) := Pr_{R,a}[f_R(p,a₁) = … = f_R(p,a_k)] ≤ ∏_{j=2}^{k} ((j−1)(C+1) + 1) / 2^{256(k−1)}.**

For k = 4:

**P_4coll ≤ (C+2)(2C+3)(3C+4) / 2^768.**

*Proof.*
1. Run the executions sequentially, sampling R lazily. Call a gate input **fresh** if no earlier gate (of any execution) has queried it. A fresh query's output is uniform and independent of the whole history.
2. Fix j ≥ 2 and condition on an arbitrary transcript h of executions 1..j−1. This includes transcripts in which earlier roots are equal, and transcripts with adaptively determined values. Let E_j be the event root_j = root_1. A **reuse** is a gate of execution j whose input equals an earlier execution's input. By §3, a reuse can only be with the same gate in some execution i < j.
3. Consider the first reuse, at gate g.
   - If g is a PRF gate, then a_j = a_i. Since a_j is independent of h, this has probability ≤ (j−1)·2^-256 (one event covers all PRF gates).
   - Otherwise g has a predecessor gate e (in execution order). Gate e was not a reuse, so it was fresh, and its output must equal the fixed value out(e, i) for some i < j: probability 2^-256 per pair (e, i).
   - Summing over the ≤ C predecessors e and the j−1 earlier executions: Pr[some reuse | h] ≤ (j−1)(1+C)·2^-256.
4. If the top gate is not a reuse, its input is fresh and its output equals the fixed value root_1 with probability 2^-256. Hence **Pr[E_j | h] ≤ ((j−1)(C+1) + 1)·2^-256 for every h.**
5. Multiply the conditional bounds: P_k = Pr[E_2 ∧ … ∧ E_k] = ∏_j Pr[E_j | E_2..E_{j−1}], and each factor is bounded by step 4 (the bound holds for every h). ∎

Duplicate seeds, internal dependencies, adaptivity and equal-root histories are all covered by step 4 holding for **every** history.

**Relation to the supervisor candidate.** 6(1+C²)³ ≥ (C+2)(2C+3)(3C+4) for every integer C ≥ 2 (checked exactly at the actual C). So the candidate **P_4coll ≤ 6(1+C²)³/2^768 is valid** at the actual C, but it is weaker. The candidate's extra factor C³ corresponds to pairing every fresh output with every earlier value (a birthday-style count). Matching at the same address removes it.

## 5. Theorem E (model A: average predictability)

Pred_avg(ℓ | R) = E_R[max_{p,v} Pr[PK.seed = p]·P_{R,p}(v)] = 2^-256·E_R[max_{p,v} P_{R,p}(v)], where P_{R,p}(v) = Pr_a[f_R(p,a) = v].

1. For each R, max_{p,v} P ≤ (Σ_{p,v} P⁴)^{1/4}, since the maximum of nonnegative terms is at most their ℓ⁴ norm.
2. x ↦ x^{1/4} is concave on [0, ∞), so by Jensen E_R[(·)^{1/4}] ≤ (E_R[·])^{1/4}.
3. All sums are finite and nonnegative, so they exchange with E_R (Tonelli).
4. For iid a₁..a₄ given R, E_R Σ_v P_{R,p}(v)⁴ = P_4coll(p).

Hence:

**Pred_avg(ℓ | R) ≤ 2^-256·(2^256·max_p P_4coll(p))^{1/4} = 2^-192·P_4coll^{1/4}.**

| C | Lemma | −log₂ bound |
|---|---|---|
| 274,943 (actual) | Lemma K | **≥ 369.80**; 369 bits certified exactly |
| ≤ 2^20 | Lemma K | ≥ 368.35 |
| 2^20 | Supervisor form | **353.35** (the supervisor's estimate is confirmed for that form) |

Higher moments, using the same lemma, give stronger values; see the script output. They are not used for acceptance.

**Worst case versus average (F-V02-023).** For every R, Pr[ℓ = z | R] ≤ Pr[PK.seed = z_seed] = 2^-256. For the realizations R where f_R(p, ·) is constant (each has positive probability), equality holds. So the pointwise worst-case conditional min-entropy is **exactly 256 bits**. That is below CP2C's 262-bit requirement for even one leaf. **The CP2C pointwise route is therefore unattainable for actual leaves**, and the averaged transfer (CP2E-AVERAGE-PREDICTABILITY-TRANSFER.md) is necessary. The two notions are never interchanged: the averaged quantity is s_avg := −log₂ Pred_avg.

## 6. Model B (single 256-bit master seed): obstruction, not a counterexample

ℓ is a function of (m, R, KDF), so Pred_avg(ℓ | R, KDF) ≥ 2^-256. In the CP2C-avg bound,

(√ε_ref + 2Q′√π_avg)² ≥ 4Q′²·L·2^-256 ≥ 4·2^256·2^-256 = 4 > 1.

The bound is **vacuous** for every L ≥ 1.

**Exact obstruction.** The hybrid charges query mass on the programmed set at full rate. It does not credit the ≥ C oracle evaluations needed to turn a guessed master seed into a leaf. Closing that gap needs a cost-aware argument, which is F-126 (adversarial key-search units). That argument is not attempted here, so model B is **not qualified**. No attack is claimed either.

**Model C.** Pred_avg ≥ 2^-s_m, so this route **needs** s_m ≥ 334 at L = 2^72 under the ⅛ budget (s_m ≥ 262 + log₂L roughly). Sufficiency would need Lemma K re-proved with the KDF in the circuit; it is **not** established here. This requirement concerns the commitment term π. It is distinct from the E_KEY seed-search thresholds in KEY-ENTROPY-ANALYSIS-V0.1.

## 7. Lifecycle (Section 8 of the spec; G7)

**Coupling (accidental duplicates, model A).** Let REAL′ draw the L PK.seeds without replacement, keeping everything else identical.
- The statistical distance from REAL is ≤ L(L−1)/2^257, which is ≤ 2^-113 at L = 2^72.
- In REAL′, the PK.seeds are distinct, so the leaf inputs are pairwise distinct **with probability 1**. This gives CP2C (R2).
- By symmetry, each p_i is still exactly uniform and independent of (a_i, R, r₀). So each **marginal** Pred_avg(ℓ_i | r) is unchanged. CP2C needs only marginals (the union bound in Step 3) and distinctness (Step 1).
- More generally, rejection sampling conditioned on an event of probability ≥ 1 − δ can multiply Pred by at most 1/(1 − δ). Rejection that depends on the oracles is excluded (F-V02-022).

| Case | Status |
|---|---|
| Accidental duplicate keys | Covered by the coupling above (proof device only; no registry is implemented) |
| Intentional key reuse within a forest | Violates R2: **T2-DUP, open** |
| Shared subtrees | Violates R1: **open** |
| Cross-UTXO reuse of a leaf key under different roots | Violates R1/R2: **open** |
| Reuse of an identical root | One target (ρ⃗ is a set); not a new case |

A bound on accidental duplicates does **not** resolve T2-DUP.

## 8. Architectural alternatives (not implemented; separate Owner authorization)

1. **Seed policy only, with no format change:** an independent uniform PK.seed and SK.seed per key from qualified entropy (model A), independent of the oracles. This is a lifecycle and policy requirement.
2. **Wider master seed (s_m ≥ 334) plus an ideal KDF:** needs a Lemma K extension.
3. **Fallback:** independently generated secret commitment material, such as a per-leaf secret salt inside the leaf. This **changes the leaf format**.
