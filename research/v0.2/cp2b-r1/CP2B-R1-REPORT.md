# BQS-V0.2-CP2B-R1-001 — Report

**Overall: PASS (remediation complete as a candidate pending independent review). QSEC128-NOT-ESTABLISHED (unchanged).**

## Gates
| Gate | Result |
|---|---|
| G1 | Baseline 5e92ec3 verified. CP2B delta sha256 051ef227…d446 matches. CP1, CP2A and CP2B manifests OK. Earlier artifacts unchanged |
| G2 | Counterexample reproduced: exact P_rec = 1 − 1/(2M) > Π = ½, for M = 2, 3, 4, 8 |
| G3 | Invalid step identified: CP2B §4 step 1. World-0 targets y_i = c_{j(i)} reveal the equality partition K, so ψ_t is not independent of U unless K is determined by r |
| G4 | Pairwise-distinct (or fixed-pattern) formulation: the CP2B bound (1+2Q)²·Π is **valid**. Condition: K is a function of r |
| G5 | General formulation: **proved** (candidate) Pr[E_rec] ≤ (1+2Q)²·Π_K, by conditioning on (r, K), one uniform value per class, and collisions allowed |
| G6 | Thresholds 260/262 (T = 1) and 300/302 (T = 2^40) **remain valid** with s conditioned on (r, K). Proved entropy-loss bound Π_K ≤ Π + Pr[K ≠ κ*]; for independent inputs with chance duplicates this gives a pessimistic 339/341 at T = 2^40 |
| G7 | No transfer to BQS leaves or Merkle roots |
| G8 | No status promotion |
| G9 | Reproduction script r1_checks.py: all 8 regression cases PASS (exact rationals, Q = 0 enumeration) |

## Verdicts
- **Pairwise-distinct recovery lemma:** valid (candidate).
- **General duplicate-pattern recovery lemma:** proved with Π_K (candidate).
- **Corrected combined theorem MT-K:** valid (candidate). The alternative-preimage reduction is unaffected. The claimed equivalence with a direct Thm 5.17 application is withdrawn as unverified.
- **Numerical qualification:** thresholds confirmed under the corrected entropy definitions. Decisions are exact; displayed logs are approximations.
- **F-V02-010:** remediated (candidate, pending review).

## Remaining obligations
- Independent review of R_K and MT-K.
- A tighter chance-duplicate entropy bound.
- Hash-pinned CFHL.
- T2, PO-H320-006 and T1-ENT.
- Keygen query units (F-126).

## Notes
- Numerical checks cover Q = 0 only. The quantum-query cases rest on the written proof.
- Resources: percentage unavailable; about 44 s of commands; 2 shell calls + 1 delivery = 3 of 8; $0 spend.

**Interpretation call:** the designated-partition entropy-loss bound is offered as a sufficient route, not as the tightest one.
