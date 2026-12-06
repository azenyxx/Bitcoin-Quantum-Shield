# CP2F — Proposed proof-obligation disposition overlay

**PROPOSED ONLY.** This overlay is not approved and not machine-checked. The canonical registry (`research/formal-verification/*.json`) is **unmodified**. Validator remediation (CP1 integrity findings) is deferred to a separate checkpoint.

| ID | Canonical status | Proposed disposition |
|---|---|---|
| PO-H320-001 | CITED-THEOREM | Unchanged (cited) |
| PO-H320-002 | CANDIDATE | Superseded in the integrated route by the union-bound form |
| PO-H320-003 | OPEN | Candidate-proved (T = 1, d = 0 instance) |
| PO-H320-004 | OPEN | Candidate-proved under R1–R4 |
| PO-H320-005 | OPEN | Candidate-proved for T ≤ 2^40 under R1–R4 |
| PO-H320-006 | CANDIDATE | Resolved within the random-oracle model (A1, keygen) |
| T1-ENT | open | Conditionally resolved (model A) |
| T2-DUP | open | **Open** |
| A-SEED-IND | assumption | Specified (CP2F seed policy); **not enforced** |
| O-ENT-SRC (new, proposed) | — | **Open** |
| F-126 | open | **Open** |
| PO-KEY-001 | OPEN | Subsumed for spend events in A1-R only |
| PO-A1-001 | CANDIDATE | Proposed refinement: E_spend ⊆ E_open in A1-R |
| PO-A1-002 | OPEN | Partial proposal: Adv_{A1-R}(2^128) ≤ ≈ 5.98 × 10^-7 |

## Assumptions, evidence and remaining gaps

**PO-H320-001**
- Assumptions: A-RO-SHA512.
- Evidence: CFHL Thm 5.7, Thm 5.17, Ex 5.18.
- Gaps: CFHL not hash-pinned.

**PO-H320-002**
- Assumptions: A-RO.
- Evidence: CP2B Lemma P2, T·(Q′√(10/M) + 1/√M)².
- Gaps: the tighter candidate is not needed. Review.

**PO-H320-003**
- Assumptions: A-RO; averaged predictability.
- Evidence: CP2A T1, CP2B-R1, CP2C, CP2E T2-avg.
- Gaps: independent review.

**PO-H320-004**
- Assumptions: R1–R4, I-DOM → DS1.
- Evidence: CP2C T2, CP2E.
- Gaps: T2-DUP; review.

**PO-H320-005**
- Assumptions: as for PO-H320-004.
- Evidence: CP2C, CP2F theorem.
- Gaps: T2-DUP; review.

**PO-H320-006**
- Assumptions: A-RO-SHA512, A-PKSEED.
- Evidence: CP2D DS1–DS3, CP2D addendum.
- Gaps: real SHA-512; signing-time separation (A2+); hash-pinned FIPS 205.

**T1-ENT**
- Assumptions: A-SEED-IND, A-RO.
- Evidence: CP2E Lemma K and Theorem E (s_avg ≥ 369).
- Gaps: production seeds (O-ENT-SRC, O-SEED-DRBG, O-SEED-DOM); model B.

**T2-DUP**
- Assumptions: —
- Evidence: CP2E §7 covers accidental duplicates only.
- Gaps: intentional reuse, shared subtrees, cross-UTXO reuse.

**A-SEED-IND**
- Assumptions: —
- Evidence: CP2F-SEED-POLICY-REQUIREMENTS.
- Gaps: implementation; F-V02-027.

**O-ENT-SRC**
- Assumptions: —
- Evidence: —
- Gaps: a qualified entropy source with ≥ 512 bits per key, or a computational reduction.

**F-126**
- Assumptions: —
- Evidence: the CP2E inventory supports it (C = 274,943).
- Gaps: key-search cost in query units; needed for model B, DRBG and standalone E_KEY.

**PO-KEY-001**
- Assumptions: A1-R preconditions.
- Evidence: CP2F bridge.
- Gaps: standalone E_KEY.

**PO-A1-001**
- Assumptions: specification conformance, pre-disclosure, R1–R3.
- Evidence: CP2F bridge; verifier code.
- Gaps: mapping to the canonical A1 game (A1-SECURITY-GAME-V0.1) not re-reviewed; PO-IMPL-001.

**PO-A1-002**
- Assumptions: all EXP-H320 assumptions.
- Evidence: CP2F theorem and V7.
- Gaps: E_LEAK (excluded, not bounded); conformance; seeds; real SHA-2; canonical game mapping.
