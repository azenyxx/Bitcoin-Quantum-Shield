# CP4B — Reduction and query-unit reconciliation (F-V02-043; G3)

| Quantity | Symbol / source | Unit | Role |
|---|---|---|---|
| Challenge targets per notion | q1…q8 (HK22 Thm 3 / Cor. 10) | instances (structural counts) | Index the multi-target games; **not** adversary queries |
| Revealed targets | q9 ≤ q_s·k (Cor. 10, openPRE) | FORS secrets exposed | Enters openPRE; p′ unresolved |
| Adversary hash queries | Q (BQS objective §2) | H_256 / H_512 oracle queries, including precomputation and final verification | Canonical budget |
| Tweakable-hash queries | q in HK22 L3, 2026/632 §2.2, §3.1 | quantum queries to Th | Argument of the per-notion bounds |
| Reduction-oracle queries | 2q (L3, Lemma 7); q + p − c (Prop. 8) | queries of the reduction B | Internal to the stated per-notion bounds |
| Classical signing queries | q_s | signing oracle calls | Separate budget; enter PRF_msg, ITSR, openPRE |
| Honest setup | C = 274,943 oracle evaluations (CP2E inventory) | oracle evaluations | Simulated by the reduction |
| Signing simulation | q_s·C_sign; **C_sign not inventoried (OPEN)** | oracle evaluations | Simulated by the reduction |

**Mapping rule (corrects CP4A).** CP4A set "every q_i := Q". That conflates target counts with queries. The correct mapping: a per-notion bound evaluated at the *query* argument q ≥ Q_eff = Q + C + q_s·C_sign (plus final verification, already in Q). Each published per-notion bound used here is non-decreasing in q, and none of the stated forms for UD, TCR or PRE depends on the target count. Hence:
1. Vacuity at q = Q implies vacuity at Q_eff (it holds without bounding C_sign).
2. A ceiling computed at q is an upper bound on any admissible Q.

**Not used anywhere in CP4B:** Grover iterations and reversible evaluations. **F-126 remains OPEN.**

**Assumptions:** |P| = 2^256 (PK.seed space); n = 256 bits.
