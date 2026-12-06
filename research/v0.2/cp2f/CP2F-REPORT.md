# BQS-V0.2-CP2F-001 — Report

**Overall: PASS (candidate, conditional; pending independent review).** QSEC128-NOT-ESTABLISHED is unchanged. No canonical status was changed.

## Verdicts
| Item | Verdict |
|---|---|
| Integrated H320 theorem | **Established (candidate)** under A-RO-SHA256/512, A-SEED-IND, R1–R3, pre-disclosure, A-NO-ADVICE and A-QUERY-MODEL. It bounds **every** Q-query adversary, not particular attacks. |
| Mathematical model V7 | **Pass.** 107/107 mandatory checks, with exact-rational decisions. |
| Commitment budget ⅛ | **Met** in all 50 cells. The maximum is 5.976 × 10^-7 (actual C) and 5.987 × 10^-7 (C ≤ 2^20), both at T = 2^40, d = 32. |
| Actual seed-policy applicability | **Not established.** A-SEED-IND is specified but not enforced, and the obligations O-ENT-SRC, O-SEED-DRBG and O-SEED-DOM are open. |
| Restricted A1 bridge | **Established for A1-R** (specification harness, pre-disclosure): E_spend ⊆ E_open. **It does not apply on real Bitcoin.** |
| T2-DUP | **Open.** |
| Full BQS qualification | **Not established.** |

## Theorem
Pr[Win] ≤ ε_domain + ε_duplicate + ε_collision + (√ε_ref + 2Q′√π_avg)², with π_avg ≤ L·Pred_avg + 2B/M² and Pred_avg ≤ 2^-369.80 (369 bits certified).

The proof is a single game sequence with each penalty paid once:
1. G0 → G1: duplicate PK.seeds, coupled away (ε_duplicate).
2. G1 → G2: keygen domain overlap, coupled away (ε_domain).
3. G2 → G3: exact DS2 simulation, at no cost.
4. Within CP2C: the node-label collision coupling (ε_collision), then the averaged hybrid.

The proof also checks that each lemma's preconditions hold in the shared experiment.

Q is one total budget. Charging all of it to SHA-512 overcounts conservatively. The limiting term everywhere is ε_ref; entropy has a margin of at least 35 bits.

## A1 bridge
The verifier checks the H320 opening before the signature. So any accepted unauthorized spend contains an accepted opening, and no separate key-recovery term is needed for spend events.

**It fails for:**
- disclosure or sibling spends;
- key or subtree reuse;
- nonconformant verifiers or other spend paths;
- non-independent seeds;
- the real-SHA-2 gap;
- real consensus, where witness version 3 is undefined and 0xbb is OP_SUCCESS187.

PO-A1-001 and PO-A1-002 remain **open** (proposed refinements only).

## CP2E addendum
| Finding | Disposition |
|---|---|
| F-V02-026 | The correct count is **25** checks; my earlier "33" was an error. |
| F-V02-027 | Addressed by the seed-policy specification. |
| F-V02-028 | The enumeration was static; no instrumented Rust run was performed. |
| F-V02-029 | Q defined as one total budget; overcount explained. |
| F-V02-030 | T2-DUP open. |
| F-V02-031 | This report stays under 600 words. |

## Proof-obligation overlay
The overlay is proposed only and not approved; the canonical registry is untouched. Validator remediation is deferred.

## Interpretation calls
1. K = L (one key per committed leaf).
2. A1-R is defined explicitly; its mapping to the canonical A1 game was not re-reviewed.
3. The cumulative archive is the full tree at head: the CP1 baseline plus every V0.2 addition and addendum.
4. "L up to T·2^d" is evaluated at full forests, which is valid by monotonicity (also checked).
