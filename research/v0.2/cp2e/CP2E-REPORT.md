# BQS-V0.2-CP2E-001 — Report

**Overall: PASS (candidate, pending independent review).** The result for actual leaves is conditional on the independent-seed assumption A-SEED-IND. **QSEC128-NOT-ESTABLISHED is unchanged**; no status is promoted.

## Verdicts
| Item | Verdict |
|---|---|
| Average-predictability transfer | **Established** (candidate). |
| Independent-seed leaf entropy (model A) | **Established** in the random-oracle idealization. |
| Single-master-seed model (B) | **Not qualified.** Obstruction identified; no counterexample. |
| Higher-moment keygen lemma | **Established, in a sharper form.** |
| T1-ENT | **Resolved conditionally** for model A. **Open** for the implementation. |
| Commitment-layer applicability | **⅛ budget met** across the stress envelope under model A. |
| Need for architectural changes | **No format change** under model A. A seed-generation policy is required. |

Details for each verdict:
- **Average-predictability transfer.** Pr[win] ≤ N(N−1)/2M + (√ε_ref + 2Q′√π_avg)², with π_avg ≤ Σ_i Pred_avg(ℓ_i | r) + 2B/M². The supervisor's conjecture is proved, using joint Minkowski in place of Jensen.
- **Model A.** Pred_avg(ℓ | R) ≤ 2^-369.80; 369 bits are certified exactly.
- **Model B.** The bound is vacuous (≥ 4) for any 256-bit master. Closing it needs a cost-aware argument (F-126).
- **Higher-moment lemma.** P_4coll ≤ (C+2)(2C+3)(3C+4)/2^768. The supervisor's 6(1+C²)³/2^768 follows from it for C ≥ 2.
- **T1-ENT.** It stays open for the implementation because no production entropy source exists (F-116/F-125) and model B fails.

## Findings
1. **The pointwise route is unattainable (F-V02-023 confirmed).** Over all realizations R, the worst-case conditional min-entropy of a real leaf is exactly **256 bits**, which is below the 262 bits CP2C needs for even one leaf. The averaged transfer is therefore required, not optional.
2. **Leaf dependencies.**
   - The leaf input is a bijection of (PK.seed, PK.root) plus six constant bytes.
   - SK.prf has no influence on it.
   - SK.seed enters only through 17,152 PRF gates.
3. **Key-generation inventory.**
   - C = 274,943 message-level oracle evaluations: 274,432 SHA-256 and 511 SHA-512. So **C ≤ 2^20 is valid**.
   - All addresses are distinct within one execution; this was enumerated.
   - Compression counts are reported separately. F-126 is **not** closed.
4. **The supervisor's 353.35 estimate is confirmed for its form at C = 2^20, and revised to 369.80** using Lemma K with the actual C. Lemma K is proved by first reuse at the same address, which requires a seed duplicate or an output match at the corresponding predecessor gate. Its bound holds for every prior transcript, including transcripts with equal roots.

## Stress envelope
Q = 2^128, M = 2^320, d = 32, Q′ = Q + 34. The totals include the domain term K·2^-128 and the duplicate-coupling term. All arithmetic is exact rational.

| T | L | Required s_avg | Model-A total (log₂) |
|---|---|---|---|
| 1 | 2^32 | 294 | −60.67 |
| 2^10 | 2^42 | 304 | −50.67 |
| 2^20 | 2^52 | 314 | −40.67 |
| 2^30 | 2^62 | 324 | −30.67 |
| 2^40 | 2^72 | 334 | −20.67 |

All rows meet ⅛, with a margin of at least 35 bits at 2^72 leaves. ε_ref dominates. The 262/302/334 thresholds are reproduced.

## Lifecycle (G7)
- Accidental duplicates are handled by a without-replacement coupling on PK.seed: cost ≤ 2^-113 at L = 2^72, with each marginal's predictability unchanged.
- Intentional reuse, shared subtrees and cross-UTXO reuse remain **T2-DUP (open)**.
- Alternatives that need Owner authorization (not implemented):
  - a seed policy (no format change);
  - a master seed of at least 334 bits plus a Lemma K extension;
  - a per-leaf secret salt (changes the format).

## CP2D addendum (G8)
| Finding | Disposition |
|---|---|
| F-V02-021 | A simpler conditional-cancellation construction for DS2, still at Q + 1 |
| F-V02-022 | Independence and retry requirements stated |
| F-V02-023 | Addressed by the averaged transfer |
| F-V02-024 | 2Q-wise independence remark withdrawn |
| F-V02-025 | Query units defined. CP2D's Q′ = Q + 1 + 33 is verified, with no double counting |

## Remaining obligations
- Independent review.
- An entropy source and seed policy for the implementation.
- Model B and F-126.
- T2-DUP.
- Signing-time domain separation (A2 onward).
- Hash-pinned FIPS 205 and CFHL.
- The gap between real SHA-512 and its random-oracle idealization.

## Interpretation calls
1. R is the complete set of non-commitment oracles plus h*; this is conservative.
2. Leaf predictability is taken as the predictability of (PK.seed, PK.root).
3. C counts slh_keygen_internal evaluations only.
4. The without-replacement sampling is a proof device, not a lifecycle mechanism.
5. The stress envelope uses full forests, L = T·2^32 ≤ 2^72.
6. Model B means all three seeds are derived from one 256-bit value.
