# BQS-V0.2-CP4A-001 — Delivery report

**Base:** `0e2d8d6` (`v0.2-research`). New files only, under `research/v0.2/cp4a/`. Hashes and the head revision are in the delivery message. QSEC128-NOT-ESTABLISHED is unchanged.

## Verdicts
| Item | Verdict |
|---|---|
| Existing SLH-DSA-SHA2-256s feasibility | **Not certifiable** at Adv(2^128) < ½ with published results. Zero exponent margin at n = 256 |
| SM-UD proof gap | **Characterized**: HK22 Lemma 3 (12q/√2^n) × w = 16 → ½ at 2^119.415 (exact). Causes A + B, with E for the remaining terms and D setting the ceiling. Not C. Not the security level of BQS |
| Known attack constraints | Generic quantum search of order 2^128 at n = 256 (boundary). No published sub-generic attack. Constants OPEN (F-126) |
| Published proof applicability | **PARTIAL**: SPHINCS+ proofs; FIPS 205 transfer assumed; 2026/632 not audited |
| A2 feasibility | NOT ESTABLISHED (bound sum ≥ 192) |
| A3 feasibility | NOT ESTABLISHED (inherits A2; ITSR conjectured; FORS conditional) |
| A4 feasibility | NOT ESTABLISHED (U-factor hybrid loss; reuse collapses to A2) |
| Architecture recommendation | **ARCHITECTURE-CHANGE-CANDIDATE**. Option W (wider n) is the only hash-based route, and it needs the Owner to relax a stated requirement |
| CP4B readiness | **READY**: T-CP4B with explicit success and failure criteria |

## Gates
G1 PASS · G2 PASS · G3 PASS (TCR/PRE constants absent from the source; recorded) · G4 PASS · G5 PASS · G6 PASS · G7 PASS (script: all checks passed) · G8 PASS · G9 PASS · G10 PASS.

**Overall: PASS**. The feasibility assessment is complete. This is not a proof of 128-bit signature security.

## Interpretation calls
1. U = T (one key per target under A-SEED-IND) in the restricted matrix.
2. Every reduction q_i is set to Q (conservative).
3. ePrint 2026/632 was recorded from its abstract only and not applied.
4. The attack boundary is limited to published generic results. No strategy-specific success probability was computed.
5. The verdict ARCHITECTURE-CHANGE-CANDIDATE rests on generic optimality, not on an attack.

## Carried minor findings
- F-108 (EasyCrypt terms beyond line 28).
- Unpinned FIPS 205 / HK22 hashes.
- ML-DSA sizes not re-fetched.
- New obligations O-CP4A-DS1–3 (recorded, not registered).
- F-126 open.
