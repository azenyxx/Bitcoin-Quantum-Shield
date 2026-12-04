# Candidate matrix v0.3
Owner cost = v3 expected tests; $ ESTIMATED.

| ID | Status | QSEC_eff (nominal) | Owner E (p95) | Script / tx weight | Evidence | Next |
|---|---|---|---|---|---|---|
| C0 PQB | Reference | 64.05 | 2^47.20 (2^48.49), ~$3.06 | 4,696 B / 6,032 | CP2 Core-verified; model | — |
| F2-160 (r=2, t=8,8, n=268, m=4) | CONDITIONALLY FEASIBLE (marginal) | 64.85 | 2^47.01 (2^48.09) | ~9,994 B / ~5,756 | model; components verified | Real generator + Core run |
| F3-256 (r=3) | OPEN, impractical | 82.33 (84.18) | 2^67.2 | ~9,986 B | model | — |
| H05 tier 2 (s=8) | BLOCKED BY CURRENT CONSENSUS (legacy evaluation order, layout L) | — | — | — | MATHEMATICALLY DERIVED | — |
| H05 tier 3 (DHS, s≈4) | OPEN; known defects | ≤ 108 at 2× if defects fixed | setup n·2^45.4 | — | HYPOTHETICAL | Distinctness proof or refutation |
| H08 SHA-256 chain | CONDITIONALLY FEASIBLE (component EXPERIMENTALLY VERIFIED r=2,3) | removes the 160-bit cap; ≈ 124.5 per-secret bound | +12 B/entry | B: 5,077 B | Core harness | Full-stage integration |
| H08 separate same-hash tables | CRYPTOGRAPHICALLY UNSOUND | — | — | — | DERIVED | — |
| H09 / H10 / P2TR / multi-input / soft-fork | unchanged from v0.2 | | | | | |

**Verified negative result:** at measured opcode costs, no PQB-family configuration beats PQB's QSEC by more than 0.8 bits within 100× the owner work, and none reaches effective QSEC 128 inside 201 ops. **The global 128-bit objective remains OPEN** outside layout L.
