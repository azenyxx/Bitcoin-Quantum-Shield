# BQS-V0.2-CP4B-001 — Delivery report
**Base:** CP4A head `0e88662`. New files only, under `research/v0.2/cp4b/`. Defensive upper-bound evaluation only: no attack-side or lower-bound analysis. Hashes and the head revision are in the delivery message. QSEC128-NOT-ESTABLISHED is unchanged.

| Item | Verdict |
|---|---|
| ePrint 2026/632 applicability | CONDITIONAL: removes the SM-DSPR conjecture; retains w·SM-UD, ITSR and PRF; FIPS 205 exactness unclear; no source hash |
| SM-UD proof gap | CONFIRMED as the limiting published term (proof-specific; not shown necessary) |
| Explicit-constant bound | Stated; vacuous at 2^128; unknown terms remain |
| Single-user qualification | NOT ESTABLISHED (½ and ⅛) |
| Adaptive signing | NOT ESTABLISHED (ITSR, PRF_msg, openPRE q_s dependence OPEN) |
| Multi-user | NOT ESTABLISHED (no MU theorem; hybrid vacuous) |
| Existing architecture | KEEP-CONDITIONAL (insufficient evidence, not a proven limitation) |
| CP4C readiness | CONDITIONAL (signature term as an explicit open assumption) |

**Gates:** G1–G10 PASS. G2 has limitations documented (hashes, garbled table, 2024/910 and FIPS 205 not re-fetched).

**Overall: PASS** (research complete). **Cryptographic qualification: NOT ESTABLISHED.**

**Interpretation calls:**
1. n = 256 bits.
2. |P| = 2^256.
3. The TCR constant is taken from a secondary citation.
4. openPRE ≥ PRE because e·p′ ≥ 1.
5. Monotonicity is used instead of a C_sign value.
