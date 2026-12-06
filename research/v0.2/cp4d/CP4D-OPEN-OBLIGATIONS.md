# CP4D-local obligation register (the canonical registry is unchanged)
| ID | Source | Required evidence | Status | Checkpoint |
|---|---|---|---|---|
| PO-A3-001 | Canonical registry | Adv_A3(2^128) < ½ under q_s per key | OPEN | A3 |
| PO-A2-001 | Canonical registry | Adv_A2(2^128) < ½ | OPEN | A2 |
| PO-A4-001 | Canonical registry | Adv_A4(2^128) < ½ under specified reuse | OPEN | CP4E |
| PO-SIG-001…004 | Canonical registry | Quantum EUF-CMA; ITSR; DSPR; SHA-2 instantiation | OPEN | — |
| PO-SIG-005 | Canonical registry | Classical machine-checked SPHINCS+ reduction | CITED-THEOREM | — |
| PO-FORS-001 | Canonical registry | Conditional covering numerics (q = 2^16, 2^64) | CERTIFIED-NUMERIC (conditional; not ITSR) | — |
| PO-KEY-001, PO-LEAK-001 | Canonical registry | Key-search bound; leakage model | OPEN | CP5 / CP7 |
| O-CP4A-DS1 | CP4A | Shared H_512 input-set separation | OPEN | A2/A3 |
| O-CP4A-DS2 | CP4A (restated, F-055) | PRF_msg security in the whole-message RO model, adaptive | OPEN | A3 |
| O-CP4A-DS3 | CP4A | Adaptive ITSR(H_msg) with q_s | OPEN | A3 |
| O-CP4B-BIND1 | CP4B | Post-disclosure opening binding, adaptive | OPEN | A2/A3 |
| O-CP4C-HID1 | CP4C | Hidden-leaf conditions relative to disclosures/H | OPEN | A2/A3, CP5 |
| L-COV | CP4C | A2 event coverage | PROPOSED | — |
| L-COV-A3 | CP4D | Adaptive event coverage | PROPOSED (new) | — |
| P-REL | CP4D | Adv_A2 ≤ Adv_A3(q_s ≥ 1) under (a)–(d) | PROPOSED (new) | — |
| A-SIG / A-SIG-A3 | CP4C / CP4D | Signature assumption | UNRESOLVED | — |
| O-CP4D-RO1 | CP4D (new) | Relate any compression-level argument to the whole-message RO model | OPEN | A3 |
| R-QA1–3 | CP4D (new) | Reduction-overhead statement and inventory | OPEN | All |
| F-126 | Earlier findings | Iterations versus queries versus reversible evaluations | OPEN | All |
| F-V02-047…051 | Supervisor | Query conversion; proof expression ≠ success; \|P\|; computed tests; serialization ≠ hash injectivity | OPEN, carried | All / CP6 |
| F-V02-052 | Supervisor | A-ENT versus A-SEED-IND | Addressed (spec §7; corrections table) | — |
| F-V02-053 | Supervisor | Separate population counts | Addressed (spec §6) | — |
| F-V02-054 | Supervisor | Adversary Q versus reduction costs | Addressed at spec level (R-QA1–3 OPEN) | — |
| F-V02-055 | Supervisor | Whole-message RO model preserved | Addressed (O-CP4D-RO1 OPEN) | — |
| F-V02-056 | Supervisor | Roadmap versus logical dependency | Addressed (spec §8) | — |
| AMB-1…9 | CP4C | Carried ambiguities | OPEN | Owner / CP6 |
| AMB-10…16 | CP4D (new) | A3 ambiguities | OPEN | Owner / CP6 / CP7 |
