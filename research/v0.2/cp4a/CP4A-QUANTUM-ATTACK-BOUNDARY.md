# CP4A — Generic quantum-attack boundary (post-disclosure; theoretical only)

**Scope:** published generic results only. No attack was constructed, implemented or run. Units follow objective §2: Grover iterations, oracle queries and reversible evaluations are kept distinct. **F-126 remains OPEN.**

## 1. Governing generic facts
- **Unstructured search optimality (BBBV 1997; Zalka 1999):** any q-query quantum algorithm finds a marked element of a random function on 2^n points with probability O(q²/2^n). Grover search reaches constant success at Θ(2^{n/2}) iterations, and each iteration costs ≥ 1 oracle query (marking typically needs computation and uncomputation).
- **Consequence at n = 256:** generic success against any single 256-bit tweaked-hash target is Θ(1) at Q = 2^128. The canonical target Adv(2^128) < ½ therefore lies **on** the generic boundary for this parameter set. Whether it holds is a matter of constants and query accounting, not exponents. This is a parameter-level limitation (category D). It is **not** a demonstrated attack, and CP4A does not evaluate the success probability of any specific forgery strategy.

## 2. Attack classes (A2–A4)
| Class | Oracle-query order | Extra computation / targets / disclosures | Applicability to BQS | Status |
|---|---|---|---|---|
| Secret-seed recovery | Per candidate: ≈ C = 274,943 oracle evaluations (CP2E inventory) × ≈ 2^{s/2} candidates, with s ≥ 256 under A-SEED-IND | Needs only pk | Applies A2+; cost in query units well above 2^128 if seeds are independent | NOT BINDING (CONDITIONAL on A-SEED-IND; F-126 open) |
| Alternative-key generation | — | A different pk fails the committed/disclosed pk binding | Excluded by A1 commitment and witness rules | NOT APPLICABLE |
| Generic forgery via 256-bit tweaked-hash targets (WOTS+ chains, tree nodes) | Θ(2^128) generic | Targets become available on disclosure (pk, path, signature) | Applies A2+ | **BINDING: on the boundary; constant-level evaluation OPEN** |
| FORS covering / H_msg | Depends on ITSR; PO-FORS-001 conditional covering ≤ 2^-336 at q = 2^16 | Grows with q_s | A3 | NOT BINDING at q_s ≤ 2^16 (CONDITIONAL) |
| Multi-target | Distinct tweaks and independent PK.seed give disjoint effective domains | No automatic √T speedup (HK22 §6/§8) | A4 | Generic: unchanged by T. Reduction: U-factor loss |
| Shared keys / repeated signing | — | Reuse collapses UTXOs to A2; q_s grows FORS exposure | A3/A4 | Covered by A2 and FORS rows |

No column above adds component exponents, and none applies a population speedup across independent seeds.
