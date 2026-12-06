# BQS-V0.2-CP3A-001 — Report

**Overall: PARTIAL (candidate, pending independent review).** All gates G1–G9 are addressed. Canonical A1 is qualified only for a precisely defined restricted class. QSEC128-NOT-ESTABLISHED is unchanged for full BQS, and no canonical status was changed.

## Verdicts
| Item | Verdict |
|---|---|
| Restricted A1-R theorem | **Established (candidate)**: Adv_{A1-R}(2^128) ≤ 6 × 10^-7 < ½ |
| Canonical A1 conditional qualification | **Established for G_A1[𝒜]** only |
| Canonical A1 remaining gaps | **Open** |
| Actual implementation applicability | **Not established** |
| Post-disclosure qualification | **Not qualified** |
| Full BQS security objective | **QSEC128-NOT-ESTABLISHED** |

- **A1-R theorem.** Q = 2^128 total queries, T ≤ 2^40, d ≤ 32, L ≤ T·2^d, K = L. The bound is certified in exact arithmetic; the worst cell is ≈ 5.98654574 × 10^-7.
- **G_A1[𝒜].** This is the canonical game with the entropy policy fixed to A-SEED-IND, one preassigned key per leaf, no key or subtree reuse, seed-independent public data, A-RO-SHA256 added, and the specification verifier. For this class, QSEC-50 ≥ 128 holds in the random-oracle model.
- **Remaining gaps.** Other entropy policies (including a 256-bit master seed), seed-correlated metadata, T2-DUP, real SHA-2, and the canonical text's ambiguity about key indexing.
- **Implementation.** A-SEED-IND is not enforced, the seed obligations are open, conformance evidence is empirical only, and ε_leak and ε_consensus are unbounded.
- **Post-disclosure.** Inclusion still holds after disclosure, but the bound does not apply.

## Mapping (G2)
Each of the 14 elements is classified. Classes found: IDENTICAL, conservative SUPERSET (oracle access, query accounting), ADD-ASSUMP, RESTRICTED (key generation, reuse, metadata) and UNRESOLVED (key indexing). Restrictions already in the canonical game are separated from new ones.

## Reduction (G3; F-V02-032, F-V02-035)
The adversary outputs the target-designated (i, tx, w). The challenger supplies TxOut_i. `verify_input_any` selects the BQS-320 rule from that scriptPubKey, and the core checks the H320 opening against ρ_i before `parse_leaf` and `pq::verify`. These facts were checked statically.

B extracts the opening directly from w. It makes no extra queries: the 33 verification queries are already inside Q′ = Q + 34. Hence Pr[Win_A1] ≤ Pr[Win_EXP-H320] on a shared probability space under 𝒜.

## Events (G4)
| Event | Treatment |
|---|---|
| E_OPEN and spend-producing E_KEY | Inside Win_EXP-H320, not added again |
| Standalone key recovery | **Not bounded** |
| E_LEAK | Unknown, **not zero** |
| E_OTHER | Unknown, **not zero** |

The five assurance layers are kept separate: ideal-experiment security, seed source, leakage, verifier conformance, and deployment/consensus.

## Seeds and lifecycle (G5)
- The primary model is K = L, preassigned.
- Post-keygen selection is excluded.
- Joint statistical distance is distinguished from bitwise statistics.
- 512 bits of assessed source entropy does not imply uniform outputs.
- All seed obligations, T2-DUP and F-126 remain open.

## CP2F addendum (G8)
F-V02-032 to 036 are all dispositioned. V7 is unmodified. The float-based reproduction check is classified as display only, and the maximum is re-certified exactly.

## Interpretation calls
1. The canonical game indexes keys by target while trees hold L_i leaves; CP3A reads this as one key per leaf. Flagged UNRESOLVED.
2. If several inputs reference outpoint_i, one passing input suffices for inclusion.
3. "Specification-conformant" means the rule as implemented in `verify_input_320_core`.
