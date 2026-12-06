# Bitcoin Quantum Shield (BQS) — Technical Research Report V0.2

**H320 research milestone · Cyberdyne Systems · December 2026 · EXPERIMENTAL RESEARCH — NOT FOR REAL FUNDS**

> **Restricted A1-R: conditional analytical qualification.**
> **Full BQS: QSEC128-NOT-ESTABLISHED.**
> Machine-checked BQS cryptographic proofs: **0**. Validator acceptance does not constitute mathematical proof.

## Evidence classes used in this report
| Class | Meaning in this report |
|---|---|
| Conditional analytical result | A paper proof, candidate pending independent review, valid only under the stated assumptions (for example random-oracle SHA-2 or A-SEED-IND) |
| Numerical verification | Exact rational or conservatively enclosed evaluation of an analytical bound (V7, CP2E, CP3A scripts). It does not establish the theorem itself |
| Empirical implementation test | Rust/Python tests of the experimental harness. Never a proof |
| Formal proof obligation | A registry entry in the Formal Verification Architecture, with canonical status unchanged by V0.2 |
| Machine-checked proof | **None.** No BQS cryptographic proof is machine-checked |
| Production security assurance | **None.** BQS is research-only. There is no qualified seed source, no consensus deployment and no post-disclosure qualification |

## 1. Abstract
V0.2 studies the commitment layer of BQS Native 320 (H320, a 320-bit truncation of domain-separated SHA-512) in the quantum random-oracle model (QROM).

Six analytical results are composed into one conditional theorem for an honest-forest experiment that uses the actual BQS leaf serialization and SLH-DSA-SHA2-256s key generation:
1. hidden-input transfer;
2. corrected multi-target composition;
3. dependent Merkle security;
4. shared-SHA-512 domain separation;
5. an averaged-predictability hybrid;
6. a higher-moment key-generation entropy lemma.

**Result.** Under random-oracle SHA-512/SHA-256, independent uniform seeds (A-SEED-IND), one preassigned key per leaf, disjoint non-reused trees, pre-disclosure (no key, leaf, authentication path, signature or internal node disclosed), seed-independent initial public/auxiliary data and topology (except data derived from the published roots), no oracle-dependent advice, and the specification-conformant verifier:
- the success bound is at most 6 × 10^-7 at Q = 2^128 total queries, for every scenario with up to 2^40 designated roots, depth 32 and 2^72 leaves (all within the ⅛ commitment budget);
- a target-designated reduction carries this bound to a restricted class of the canonical A1 game (A1-R).

**Formal Verification Architecture.** It was hardened (FV-001, FV-001-R1) against unsupported status promotion and stale authorization.

**What is not established.** The full BQS objective, post-disclosure security, production seeds, real-SHA-2 behaviour and consensus deployment.

## 2. Research objective and threat model
- **Metric.** QSEC-50 = log2 of the minimum total oracle-query count Q for which the best adversary succeeds with probability ≥ ½.
  - Acceptance condition: Adv_P(2^128) < ½, which is sufficient because Adv is non-decreasing in Q.
  - Query model (A-QUERY-MODEL): parallel queries are counted individually; precomputation and verification queries are included.
  - **Query bounds are not physical attack costs.**
- **Experiment.** BQS-UNAUTH-SPEND_P for lifecycle profiles A1–A4 (BQS-SECURITY-OBJECTIVE-V0.2.md).
  - A1 is pre-disclosure: no public key, leaf, path or signature of a target has been revealed.
  - The adversary has quantum access to the oracles, sees all T roots (any-target), receives no non-uniform advice, and wins by outputting a target-designated witness (i, tx, w) accepted for UTXO i.
- **Primary objective:** QSEC-50 ≥ 128. It is not lowered anywhere in V0.2.

## 3. V0.1 baseline
- **Commitment (BQS Native 320).**
  - Witness-v3 programs commit to a 40-byte root.
  - H320(tag, d) = SHA-512(len(tag) ‖ tag ‖ d)[0..40], with tags `BQS-320/leaf/v1` and `BQS-320/branch/v1`. Transaction context uses the separate `BQS-320/txctx/v1` tag and retains the full 64-byte SHA-512 result.
  - Branches hash sorted children; depth ≤ 32.
- **Leaves.** A 68-byte template carrying an SLH-DSA-SHA2-256s public key. Signatures are 29,792 bytes.
- **V0.1 status.** Research release with idealized search models, synthetic tests and QSEC128-NOT-ESTABLISHED (see `docs/report/BQS-TECHNICAL-REPORT.md`).
- **Consensus.** Real Bitcoin consensus does not define witness version 3; the rule runs only in the experimental harness.

## 4. Hidden-input and multi-target QROM results (CP2A, CP2B, CP2B-R1)
**Lemma T1** (single hidden-input target y = H(x), CP2A):

Pr[Win] ≤ ε_alt + ε_rec, with ε_alt = ((q+1)√(10k/M) + 1/√M)² and ε_rec = (1 + 4q√k)²·Pred.
- ε_alt reduces to CFHL Example 5.18.
- ε_rec is proved self-contained.
- CP2B tightens the recovery factor to (1 + 2q√k)².

**Theorem MT-K** (corrected multi-target, CP2B-R1):

Pr[Win] ≤ T·((Q+T)√(10/M) + 1/√M)² + (1 + 2Q)²·Π_K, with Π_K = E[max_u Pr[u ∈ U | r, K]].
- It corrects a duplicate-pattern flaw (finding F-V02-010) in the earlier recovery lemma.
- The fixed-set term is a **union bound** over single-target CFHL applications.

**Source caveat.** CFHL (arXiv:2010.11658) is cited through its theorem numbering and is **not hash-pinned** in the repository.

## 5. Dependent Merkle security (CP2C)
**Theorem T2.** For an honest forest of T disjoint trees with L leaf evaluations, B branch evaluations and N = L + B, under idealized independent leaf and branch oracles and restrictions R1–R4:

Pr[win] ≤ N(N−1)/(2M) + (√ε_ref + 2(Q+33)√π)², with:
- ε_ref = T·((Q+33)√(10/M) + 1/√M)²;
- π = L·2^-s + 2B/M².

The restrictions are R1 disjoint trees, R2 pairwise-distinct leaves, R3 no internal disclosure, and R4 leaf data independent of the commitment oracles.

The verifier's ≤ 33 queries are included, and any path topology with m ≤ 32 is allowed.

**Sufficient worst-case leaf min-entropy for the ⅛ budget:**

| Leaves | Required s |
|---|---|
| L = 1 | 262 |
| L = 2^40 | 302 |
| L = 2^72 | 334 |

## 6. Domain-separation analysis (CP2D)
- **DS1.** A uniform SHA-512 decomposes exactly into independent leaf and branch oracles, a 192-bit tail and the remainder.
- **DS2.** Full-width 512-bit quantum access, including superpositions across domain boundaries, is simulated exactly with Q + 1 commitment-oracle queries.
- **DS3.** Every SLH-DSA key-generation SHA-512 message begins with PK.seed. Overlap with a BQS domain is therefore a per-key event of probability ≤ 2^-128 + 2^-136 + 2^-144 (assumption A-PKSEED).
- **Transfer.** Pr[Win_REAL] ≤ Bound_CP2C(Q′ = Q + 34) + K·(2^-128 + 2^-136 + 2^-144).
- **Not covered:** signing-time domain separation (A2+).

## 7. Higher-moment leaf entropy (CP2E)
**What determines a leaf.** The leaf input is a bijection of (PK.seed, PK.root) plus constant bytes. SK.prf has no influence.

**Pointwise route is unattainable.** Over all oracle realizations, the worst-case pointwise min-entropy of actual leaves is exactly **256 bits**, below CP2C's 262. CP2E therefore proves an averaged extension:

**T2-avg:** π_avg ≤ Σ_i Pred_avg(ℓ_i | r) + 2B/M², with Pred_avg(X | R) = E_R[max_x Pr[X = x | R]]. Minkowski is applied over the joint experiment.

**Lemma K** (k-wise root collision; first reuse at the same address):

P_4coll ≤ (C+2)(2C+3)(3C+4)/2^768.

**Theorem E** (fourth moment with Jensen):

Pred_avg(leaf | R) ≤ ((C+2)(2C+3)(3C+4))^{1/4}/2^384.

**Inventory.** C = 274,943 message-level oracle evaluations per key generation (274,432 SHA-256 and 511 SHA-512). This was **derived statically** from the pinned crate's structure; **no instrumented execution** was performed.

**Result under A-SEED-IND:** −log2 Pred_avg ≥ **369.80 bits** (displayed), with **369 bits certified** in exact integer arithmetic.

**Not qualified.** A single 256-bit master seed is **not qualified** by this route: the bound becomes vacuous, which is an identified obstruction rather than an attack.

## 8. Integrated H320 theorem (CP2F)
**Experiment.** In EXP-H320 (actual serialization and key generation; random-oracle SHA-512 and SHA-256; A-SEED-IND; R1–R3; pre-disclosure; no oracle-dependent advice; Q total queries), **every adversary** satisfies:

**Pr[Win] ≤ ε_domain + ε_duplicate + ε_collision + (√ε_ref + 2Q′√π_avg)²**

| Term | Value | Game hop |
|---|---|---|
| ε_domain | K·(2^-128 + 2^-136 + 2^-144) | Key-generation domain-overlap coupling |
| ε_duplicate | L(L−1)/2^257 | Accidental duplicate PK.seed coupling (without-replacement sampling) |
| ε_collision | N(N−1)/(2M) | Honest node-label collision coupling |
| ε_ref | T·(Q′√(10/M) + 1/√M)², Q′ = Q + 34 | Fixed-target-set preimage |
| π_avg | ≤ L·Pred_avg + 2B/M² | Averaged programmed-input predictability |

- Each penalty is paid exactly once, at a distinct game hop.
- Q is one total budget over SHA-256 and SHA-512. Charging all of it to SHA-512 overcounts conservatively.

## 9. Mathematical Model V7
`research/v0.2/cp2f/bqs_qsec_models_v7.py` evaluates the theorem using only the standard library.

**Grid:** Q = 2^128; T ∈ {1, 2^10, 2^20, 2^30, 2^40}; d ∈ {0, 1, 8, 16, 32}; full forests L = T·2^d, which is the worst case because every term is monotone; K = L; C = 274,943 and the conservative C ≤ 2^20.

**Results.**
- **50/50 scenarios ≤ ⅛**, decided by exact rational comparison with upward-rounded roots.
- **107/107 checks** pass.
- Maximum values:

  | C | Maximum (display) |
  |---|---|
  | Actual C | ≈ 5.97624543 × 10^-7 |
  | C ≤ 2^20 | ≈ 5.98654574 × 10^-7 |

- CP3A certifies **≤ 6 × 10^-7** exactly.
- The limiting term everywhere is ε_ref.

**Display versus acceptance.** Displayed logarithms are for reading only; acceptance never uses them. See Figures 1–3.

![Figure 1](figures/fig1-integrated-h320-bound.svg)
![Figure 2](figures/fig2-leaf-entropy-thresholds.svg)
![Figure 3](figures/fig3-certified-entropy-vs-threshold.svg)

**Units.** Entropy bits (−log2 Pred_avg), the 320-bit commitment width, 128-bit quantum-query security and physical attack cost are **distinct quantities**.

**Envelope.** The 2^72-leaf stress envelope is theoretical. It is **not** a statement about actual Bitcoin network usage.

## 10. Restricted A1-R qualification (CP3A)
**Mapping.** Each canonical-game element is classified as IDENTICAL, CONSERVATIVE SUPERSET, ADDITIONAL ASSUMPTION, RESTRICTED or UNRESOLVED.

**Theorem A1-INC** (logical inclusion; static code facts):
- `verify_input_any` selects the BQS-320 rule from the challenger's own TxOut_i.
- `verify_input_320_core` checks the H320 opening against ρ_i **before** parsing the leaf and checking the signature.
- So every accepted target-designated spend (i, tx, w) contains an accepted H320 opening. The reduction reads it directly from w, with no extra queries.
- This holds in any lifecycle state for a specification-conformant verifier.

**Theorem A1-COND (candidate).** For the restricted canonical class G_A1[𝒜], where 𝒜 consists of:
- random-oracle SHA-512 and SHA-256;
- A-SEED-IND;
- one preassigned key per leaf (K = L);
- no key or subtree reuse;
- initial public/auxiliary data and topology independent of seeds and the commitment oracles, with additional data computable from roots and independent data;
- no advice;
- the specification verifier;

**Adv(2^128) ≤ Pr[Win_EXP-H320] ≤ 6 × 10^-7 < ⅛ < ½.** Hence the conditional 128-bit quantum-query objective holds for this class only.

**Event composition.**
- Spends obtained through alternative openings or key recovery are inside the bound.
- Standalone key recovery that never spends is **not bounded**.
- Leakage, implementation deviation, the random-oracle gap and consensus are **unknown terms, not zero**.

**Open canonical gaps:**
- other entropy policies;
- seed-correlated metadata;
- key reuse and shared subtrees (T2-DUP);
- an ambiguity in the canonical key-indexing text.

![Figure 4](figures/fig4-lifecycle-qualification-matrix.svg)

## 11. Formal Verification Architecture V0.2-R1 (FV-001, FV-001-R1)
**Validators.** The standard-library validators are in `research/formal-verification/v0.2/` and `v0.2-r1/`. The historical `tools/fvmap.py` and the V0.1 registries are unchanged.

| Feature | Detail |
|---|---|
| Strict JSON | Duplicate keys and NaN rejected |
| Evidence | Allowlisted types, SHA-256 digests, repository-confined paths with symlinks resolved |
| Registries | All three V0.1 registries pinned (27 obligations, 14 assumptions, 12 TCB components) |
| Historical records | Immutable without amendment authorization; legacy exemptions only for byte-equal historical evidence |
| Trust policy | Operator-supplied, outside the repository, pinned |
| Commands | No command execution |

**Proof Context Digest (`bqs-fv-proof-context/v1`).** It binds:
- the statement, experiment, target status and bound direction;
- the full assumption and TCB records;
- recursive dependency contexts;
- ordered acceptance criteria and gaps;
- evidence digests.

**Binding layers.** Reviews, promotions, checker contexts and machine-check authorizations bind the PCD in separate layers, so no digest is circular.

**Scope.** Synthetic authorizations cannot authorize real BQS obligations. Real-BQS authorization and MACHINE-CHECKED are disabled.

**Regression results.**

| Suite | Result |
|---|---|
| FV-001 | 87/87 |
| FV-001-R1 | 74/74 |

**Verification Map V0.2-R1 preview.** `research/formal-verification/v0.2-r1/preview/` keeps the canonical statuses, shows the CP2F/CP3A dispositions as **proposals only**, and reports 0 machine-checked proofs.

![Figure 5](figures/fig5-fv-architecture-pcd.svg)

## 12. Reproducibility
See [REPRODUCTION-GUIDE-V0.2.md](REPRODUCTION-GUIDE-V0.2.md). All Python runs with `-B` (no bytecode).

Results recorded at publication preparation: [publication/PUBLICATION-CLEARANCE-REPORT-V0.2.md](publication/PUBLICATION-CLEARANCE-REPORT-V0.2.md).

## 13. Assumptions and limitations
- Random-oracle idealization of SHA-512 and SHA-256. The gap to real SHA-2 is not addressed.
- A-SEED-IND is a mathematical assumption. It is **not enforced** by `keygen_from_seeds`, and there is no production entropy source.
- K = L with keys preassigned before generation; post-keygen selection is not covered.
- R1–R3 (no reuse, no shared subtrees, no internal disclosure) and pre-disclosure.
- CFHL is not hash-pinned; FIPS 205 page references were supervisor-verified, not pinned.
- The key-generation inventory is static, not instrumented.
- All theorems are candidates **pending independent review**.
- Witness v3 is not Bitcoin consensus. Inside Tapscript, byte 0xbb is OP_SUCCESS187; that is a separate issue.

## 14. Open research obligations
- Independent review of CP2A–CP3A.
- T2-DUP: intentional reuse and shared subtrees.
- Production seed generation: O-ENT-SRC, O-SEED-DRBG, O-SEED-DOM, O-SEED-STAT.
- F-126: key-search cost in query units; standalone E_KEY.
- PO-LEAK-001 (leakage).
- PO-IMPL-001/002 (conformance, empirical).
- PO-IMPL-003 / L4 (BLOCKED).
- Signing-time domain separation and SLH-DSA quantum EUF-CMA for A2–A4.
- Hash-pinned primary sources.
- The real-SHA-2 gap.

## 15. Next research phase
Owner-approved roadmap (2026-12-06): CP4A (SLH-DSA feasibility), CP4B (quantitative signature-security proof), CP4C (A2), CP4D (A3), CP4E (A4 / multi-user), CP5 (remaining A1, T2-DUP and seed policy), CP6 (transaction binding), CP7 (key generation), CP8 (Bitcoin Core L4), CP9 (machine-checking), CP10 (end-to-end composition), CP11 (independent audit), CP12 (final qualification and research release). External review of existing mathematical candidates remains welcome. No phase is deemed complete by this publication.

## 16. Primary references
- NIST FIPS 205, *Stateless Hash-Based Digital Signature Standard* (SLH-DSA), August 2024. Algorithm 18 (p. 34) and §11.2.2 (p. 46) were used; not hash-pinned here.
- K.-M. Chung, S. Fehr, Y.-H. Huang, T.-N. Liao, *On the Compressed-Oracle Technique, and Post-Quantum Security of Proofs of Sequential Work*, arXiv:2010.11658. Thm 5.7, Thm 5.17 and Ex. 5.18 (p. 17); not hash-pinned.
- M. Zhandry, *How to Record Quantum Queries, and Applications to Quantum Indifferentiability*, CRYPTO 2019.
- L. K. Grover, *A fast quantum mechanical algorithm for database search*, STOC 1996.
- BIP 341 / BIP 342 (Taproot / Tapscript; OP_SUCCESSx semantics).
- RustCrypto `slh-dsa` 0.1.0 (pinned crate; see THIRD_PARTY_NOTICES and research/v0.2/*/SOURCES.txt).
- The V0.2 research artifacts: `research/v0.2/` (CP1–CP3A, FV-001, FV-001-R1, including candidate results and their corrective addenda).
