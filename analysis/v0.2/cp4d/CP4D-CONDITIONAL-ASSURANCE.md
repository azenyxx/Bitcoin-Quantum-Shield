# CP4D — Conditional assurance structure for A3 (abstract; no numerical values)

## 1. Adaptive events (one probability space: canonical A3 with history H)
- **E_OPEN:** the accepted opening for ρ_i is not an honest opening.
- **E_HID:** the accepted opening is an honest opening of a leaf not disclosed by H at output time.
- **E_SIG:** the accepted opening is an honest opening of a disclosed leaf, and the signature verifies under that leaf's honest key on a message ∉ Signed(H).
- **E_MSG:** the message ∈ Signed(H), but the transaction ∉ Auth(H) (depends on AMB-2/10/11).
- **δ_SIM:** hybrid distance to any idealized experiment, now including **signing simulation**.
- **E_IMPL:** a separate layer.

**L-COV-A3 (PROPOSED):** under A-SPEC-CONFORMANT, Win_A3 ⊆ E_OPEN ∪ E_HID ∪ E_SIG ∪ E_MSG, with "disclosed" determined by H. Required:
1. resolution of AMB-2, AMB-4, AMB-5, AMB-8, AMB-10, AMB-11 and AMB-14;
2. the CP4C honest-opening definition;
3. independent review of A1-INC.

**Union-bound conditions:** CP4C U1–U6 apply unchanged. No independence is assumed, and every term stays symbolic:
Adv_A3(Q, q_s) ≤ B_OPEN(H) + B_HID(H) + ε_sig(Q, q_s, U) + B_MSG(H) + δ_SIM.

## 2. Status of CP4C assumptions in A3
| Item | A3 status |
|---|---|
| A-RO-*, A-TRUNC, A-HONEST-TREE, A-NO-ADVICE, A-SPEC-CONFORMANT | Applicable unchanged |
| A-ENT (canonical) / A-SEED-IND (restricted) | Applicable, separated per F-V02-052 |
| O-CP4B-BIND1 | **Strengthen:** binding under adaptively accumulated disclosure |
| O-CP4C-HID1 | **Strengthen:** hidden-leaf conditions relative to H |
| O-CP4A-DS2 / DS3 | **Strengthen:** adaptive PRF_msg and ITSR under q_s queries |
| L-COV | **Adaptive formulation needed:** L-COV-A3 |
| Signing randomness | **New requirement** (AMB-13) |

## 3. A-SIG-A3 (unresolved)
| Field | Requirement |
|---|---|
| Experiment | Multi-key EUF-CMA (or stronger, if W-DEF is selected) over BQSAM v2 messages, adaptive classical signing |
| Interface | DEF signing oracle (target, tx, spent outputs, index); input domain AMB-16 |
| Keys | U keys under A-ENT (A-SEED-IND = RESTRICTED); U separate from T, L and UTXOs (F-V02-053) |
| Budgets | q_s per key; Q adversary queries; reduction overhead stated separately (R-QA1–3) |
| Auxiliary information | Roots, leaves, paths, all returned signatures, published, replaced and abandoned transactions |
| Shared oracle | Whole-message RO model (F-V02-055). Any compression-function or midstate argument (HMAC, multi-block T_l) is a separate applicability requirement: O-CP4D-RO1 |
| Message tracking | Signed(H) versus Auth(H) (AMB-2/10) |
| Evidence | Theorem with explicit constants in BQS units; ITSR(q_s) (PO-SIG-002, DS3); PRF and PRF_msg (PO-SIG-004, DS2); FIPS 205 applicability; multi-key statement |
| Status | **UNRESOLVED.** CP4B: every evaluated published bound vacuous at 2^128. No value assigned |

## 4. CP4C carry-over corrections (CP4C files not edited)
| Finding | CP4C wording | Corrected position |
|---|---|---|
| F-V02-053 | A-SIG "U ≤ T for A2" | No structural restriction; U, T, L and UTXOs are counted separately |
| F-V02-052 | A-SIG keys "under A-SEED-IND" | Canonical A-ENT; A-SEED-IND restricted |
| F-V02-055 | DS2 "shared compression oracle" | DS2 in the whole-message RO model; any compression-level dependency → O-CP4D-RO1 |
| F-V02-056 | Handoff "require established A2 results" | That is a roadmap dependency, not a logical one. No impossibility of proving A3 independently is claimed |
