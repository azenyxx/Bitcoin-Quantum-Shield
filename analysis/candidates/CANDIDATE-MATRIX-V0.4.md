# Candidate matrix v0.4
QSEC is always an attack-cost estimate (never a proven bound). QRES is symbolic (QRES-REFERENCES). Trust: none for authorisation unless stated.

| ID | Novelty vs PQB | Consensus | QSEC | Setup | Auth (tests) | Script / weight / ops | After disclosure | Evidence | Blockers | Status |
|---|---|---|---|---|---|---|---|---|---|---|
| C0 PQB | — | legacy, nonstandard | 64.05 | ≤ 2^13 | 2^47.2 | 4,696 B / 6,032 / 199 | 44.94 (2 witnesses) | Core-verified (CP2) | — | reference |
| L-best (r=2, n=268) | parameters | same | 64.85 eff | ≤ 2^13 | 2^47.0 | ~9,994 B / ~5,756 / 192 | similar | model | unbuilt | CONDITIONALLY FEASIBLE (marginal) |
| L-3R/256 | H08 chain | same | 82.3 eff | ≤ 2^13 | 2^67.2 | ~9,986 B / — / 198 | — | model + component | owner cost | COMPUTATIONALLY IMPRACTICAL |
| H08 chain component | commitment | same | removes the 160-bit cap | — | — | +12 B/entry | rounds forced (tested) | Core-verified (CP3) | full stages | CONDITIONALLY FEASIBLE (component) |
| H12a branch table | new primitive | legacy | n/a | — | — | 2 ops, 0 stack | — | Core-verified (CP4) | needs gating | OPEN (primitive) |
| H12b scriptSig CMS operands | layout | legacy | ≈ 0 asymmetry | — | — | minimal | — | DERIVED | ungated | CRYPTOGRAPHICALLY UNSOUND |
| DHS (H12c) | gating | legacy | ≈ 73 nom (HEURISTIC) | ≈ 2^54–55 | ≈ 2^47.5 | est. | subset-amplified | experiment (CP4) | distinctness, setup | NOT QUALIFIED — CURRENT CONSTRUCTION |
| Ideal s ≲ 2 gating | hypothetical | legacy | ≥ 128 eff (model) | ≤ 2^13 | ≈ 2^48.2–48.8 | ~10 kB / ~16.4k / 200 | — | model only | no mechanism | INSUFFICIENT EVIDENCE |
| H14 hash OTS over z | different | — | — | — | — | — | — | L1 lemma | no digit extraction | BLOCKED BY CURRENT CONSENSUS |
| H15 Merkle aggregation | different | — | — | — | — | — | — | — | OP_CAT | BLOCKED BY CURRENT CONSENSUS |
| P2WSH / CODESEP | execution | v0 | ≈ 7.6-bit dial | — | — | — | — | DERIVED | no FindAndDelete | BLOCKED BY CURRENT CONSENSUS |
| Tapscript | execution | v1 | 0 vs A_q | — | — | — | — | DERIVED | key path | CRYPTOGRAPHICALLY UNSOUND |

**Down-selection:** no primary candidate qualifies. The one quantified open requirement is a gating mechanism costing ≲ 2 ops per selection, which preserves membership and distinctness and isolates rounds. No mechanism for it is known; the heuristic lower bound for hash gating is ≈ 3–4.
