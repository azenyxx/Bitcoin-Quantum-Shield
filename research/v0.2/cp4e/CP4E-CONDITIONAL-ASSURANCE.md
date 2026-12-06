# CP4E — Conditional assurance for A4 (abstract; no numerical values; no independence assumed)

## 1. Proposed requirements (all PROPOSED)
| Requirement | A4 formulation |
|---|---|
| Honest-opening coverage | **L-COV-A4:** Win_A4 ⊆ E_OPEN ∪ E_HID ∪ E_SIG ∪ E_MSG. Here an honest opening is relative to the root **object** or **value** (AMB-17) and disclosure is relative to global state |
| Shared commitment binding | **O-CP4E-BIND2:** binding of openings for roots shared across UTXOs, under disclosure on any sharing UTXO (extends O-CP4B-BIND1) |
| Hidden-leaf conditions | O-CP4C-HID1 relative to global K-, leaf- and node-state. Duplicate encodings (configuration 2) need T2-DUP |
| Signature assurance | A-SIG-A4 (§2) |
| Authorization-message consistency | Typed-set reconciliation (Auth_tx versus Signed_tuple versus Signed_msg) and the input-index/outpoint binding of BQSAM v2 across UTXOs sharing a key: PO-BIND-001…003, CP6 |
| Shared-oracle simulation | δ_SIM including keygen and signing simulation for every key object (R-QA1–3, O-CP4D-RO1, O-CP4A-DS1–3) |
| Implementation conformance | Separate layer (E_IMPL) |

**Composition (symbolic only):** Adv_A4(Q, q_s) ≤ B_OPEN + B_HID + ε_sig,A4 + B_MSG + δ_SIM, valid only under CP4C conditions U1–U6 and L-COV-A4.

**A1-R bounds do not transfer to A4.** CP2F and A1-R require R1 (disjoint trees), R2 (no reuse) and R3 (pre-disclosure).

## 2. A-SIG-A4 (unresolved)
| Field | Requirement |
|---|---|
| Experiment | Multi-key EUF-CMA over BQSAM v2 messages, adaptive classical signing, with a **joint** key distribution allowing reuse |
| Key reuse | A reused key is one key object with aggregated requests S_k ≤ q_s across all its leaves and UTXOs |
| Budgets | q_s per key object; global Q; overhead stated separately (R-QA1–3) |
| Auxiliary information | Global disclosure state and H, including all UTXOs sharing keys or roots |
| Shared oracle | Whole-message RO; compression-level dependence → O-CP4D-RO1 |
| Tracking | Typed sets (F-V02-058) |
| Frameworks | The **standard U-key guessing hybrid** (Adv_MU ≤ U·Adv_SU; MULTI-USER-V0.5) is a generic framework that requires independent keys. It does not cover reused keys and is **not** a BQS-specific result. Single-user security does not automatically give the required multi-user bound |
| Literature (F-V02-061) | **Among the sources evaluated** (HK22 extract, 2024/910 frozen record, 2026/632 extraction), no multi-user theorem was found. Exhaustiveness is not claimed. This corrects the CP4B and CP4D wording |
| Status | **UNRESOLVED.** CP4B negative qualification preserved; no value assigned |

## 3. P-REL conditions (F-V02-059)
P-REL remains **PROPOSED**. Required conditions:
- (i) setup-distribution compatibility;
- (ii) disclosure realizability by A3 queries;
- (iii) per-key budget sufficiency: q_s ≥ the A2 signatures attributable to each key object, which under reuse may span several targets;
- (iv) compatible query accounting;
- (v) identical win predicate (AMB-2).
