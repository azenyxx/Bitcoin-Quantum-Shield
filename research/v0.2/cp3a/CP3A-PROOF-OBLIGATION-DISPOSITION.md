# CP3A — Proposed proof-obligation disposition overlay

**PROPOSED ONLY.** Canonical statuses are unchanged. Nothing is MACHINE-CHECKED. Validator remediation is deferred to FV-001.

Abbreviations: 𝒜 is the CP3A shared assumption set. "Cand." means candidate, pending review.

| ID | Proposed disposition | Exact statement | Experiment |
|---|---|---|---|
| PO-A1-001 | Refined (cand.) | A1 win ⇒ accepted H320 opening for ρ_i (A1-INC). E_LEAK and E_OTHER lie outside the game | G_A1, conformant verifier, any lifecycle state |
| PO-A1-002 | Partially discharged (cand.) | Adv_{G_A1[𝒜]}(2^128) ≤ 6 × 10^-7 < ½ | G_A1[𝒜] = A1-R |
| PO-H320-001 | Unchanged (cited) | CFHL fixed-target bound | QROM |
| PO-H320-002 | Superseded by union bound (cand.) | T·(Q′√(10/M) + 1/√M)² | EXP-H320 |
| PO-H320-003…005 | Cand.-proved | CP2C T2-avg instances | EXP-H320 |
| PO-H320-006 | Resolved in ROM (cand.) | DS1–DS3 | EXP-H320 |
| PO-KEY-001 | Spend events subsumed; standalone open | Pr[E_KEY ∧ win] ≤ Pr[Win_EXP] | G_A1[𝒜] |
| PO-LEAK-001 | **Open** | Bound E_LEAK | Lifecycle model (unspecified) |
| PO-IMPL-001 | **Empirical, open** | Rust verifier = specification | L2 harness |
| PO-IMPL-002 | **Empirical, open** | FFI context identity | L2/FFI |
| PO-IMPL-003 | **Blocked** | Real-node integration | L4 |
| T1-ENT | Conditionally resolved | Pred_avg ≤ 2^-369.80 | A-SEED-IND |
| T2-DUP | **Open** | Reuse and shared subtrees | — |
| Seed obligations: A-SEED-IND enforcement, O-ENT-SRC, O-SEED-DRBG, O-SEED-DOM, O-SEED-STAT | **Open** | CP2F seed-policy specification and CP3A §2 | Production |

## Assumptions, evidence and remaining gaps

**PO-A1-001**
- Assumptions: specification conformance.
- Evidence: CP3A Theorem A1-INC; code facts C1–C3.
- Gaps: PO-IMPL-001.

**PO-A1-002**
- Assumptions: 𝒜.
- Evidence: CP3A A1-COND; CP2F; V7; cp3a_evidence.
- Gaps: other P; seed-correlated metadata; T2-DUP; ε_leak, ε_impl, ε_RO-gap and ε_consensus unbounded.

**PO-H320-001**
- Assumptions: A-RO-SHA512.
- Evidence: CFHL Thm 5.7, Thm 5.17, Ex 5.18.
- Gaps: not hash-pinned.

**PO-H320-002**
- Assumptions: A-RO.
- Evidence: CP2B P2.
- Gaps: review.

**PO-H320-003…005**
- Assumptions: R1–R4.
- Evidence: CP2A–CP2E.
- Gaps: T2-DUP; review.

**PO-H320-006**
- Assumptions: A-PKSEED.
- Evidence: CP2D.
- Gaps: real SHA-512; A2+ signing.

**PO-KEY-001**
- Assumptions: 𝒜.
- Evidence: A1-INC; CP2F.
- Gaps: standalone recovery; F-126.

**PO-LEAK-001**
- Assumptions: —
- Evidence: none.
- Gaps: the whole term.

**PO-IMPL-001**
- Assumptions: —
- Evidence: CP7/CP8 test vectors (historical).
- Gaps: not a proof.

**PO-IMPL-002**
- Assumptions: —
- Evidence: historical tests.
- Gaps: not a proof.

**PO-IMPL-003**
- Assumptions: —
- Evidence: —
- Gaps: no Core build (out of scope).

**T1-ENT**
- Assumptions: A-RO.
- Evidence: CP2E.
- Gaps: production seeds.

**T2-DUP**
- Assumptions: —
- Evidence: CP2E §7 (accidental duplicates only).
- Gaps: general proof.

**Seed obligations**
- Assumptions: —
- Evidence: —
- Gaps: all.
