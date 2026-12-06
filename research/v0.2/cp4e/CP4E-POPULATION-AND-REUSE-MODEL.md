# CP4E — Population model, reuse configurations, disclosure and signing accounting (F-V02-053, F-V02-057/058/060)

## 1. Population quantities (local descriptive notation; canonical T unchanged)
| Symbol | Quantity | Identity notion |
|---|---|---|
| U_obj | Distinct key **objects** generated | Object identity |
| U_val | Distinct public-key **values** | Value equality |
| L_occ | Leaf occurrences across all trees | Occurrence |
| L_enc | Distinct leaf encodings | Value equality |
| N_tree | Trees | Object |
| R_val | Distinct root values | Value equality |
| T | Canonical commitments, T ≤ 2^40 (referent: AMB-22) | Canonical |
| N_utxo | Protected UTXOs | Object |
| D_tgt, D_key, D_node | Disclosed targets, keys, tree nodes | State |
| S_tot, S_k | Total signing requests; requests per key object k | History |

**Relations that hold by definition only:**
- L_enc ≤ L_occ
- R_val ≤ N_tree
- U_val ≤ U_obj
- D_key ≤ U_obj
- S_tot = Σ_k S_k
- S_k ≤ q_s (canonical budget)

**Not assumed:** U = T, U ≤ T, one key per leaf, one root per UTXO, key independence under reuse, or L_enc = L_occ.

## 2. Reuse configurations (formal categories)
| # | Configuration | Applicable canonical assumptions | Restricted historical results | Disclosure bookkeeping | Signing scope | Counting | Unresolved obligations | Policy |
|---|---|---|---|---|---|---|---|---|
| 1 | Independent keys and roots | A-ENT, A-RO-*, A-HONEST-TREE | CP2F, CP2B-R1, A1-R (pre-disclosure, R1–R3, A-SEED-IND) | Per key = per UTXO | q_s per key | U_obj = N_utxo only by configuration | A-SIG-A4, O-CP4B-BIND1, O-CP4C-HID1 | Compatible (POL 1–2) |
| 2 | Repeated key references across leaves | As 1 | **None** (CP2F R2 needs distinct leaves; L_enc < L_occ) | Key disclosure covers all its leaves | Aggregated per key | L_occ versus L_enc | T2-DUP, AMB-20 | Prohibited (POL 11) |
| 3 | Reused key across UTXOs | As 1 | None | Key-level state spans UTXOs (AMB-18) | Aggregated across UTXOs | U_obj < N_utxo | A-SIG-A4 reuse, AMB-12/18 | Prohibited |
| 4 | Shared root across UTXOs | As 1 | None (CP2F R1 needs disjoint trees per target) | Root-level state; "one target" per POL 2 | Per key in the shared tree | R_val < N_utxo | AMB-17/19, O-CP4E-BIND2 | Deliberate sharing = one target (POL 2); otherwise prohibited |
| 5 | Combined key and root reuse | As 1 | None | Both | Both | Both | All of the above | Prohibited |

## 3. Disclosure-state objects
- **K-state** (per key object): undisclosed or disclosed.
- **Leaf-state** (per occurrence).
- **Node-state** (per tree node).
- **Root/commitment identity:** object versus value (AMB-17).
- **UTXO-state** (per UTXO).
- **Global history H.**

**POL defines stage transitions** (F-V02-060, policy only):
- The transition A1 → A2 happens at first exposure of a signature, leaf/pk, path/sibling or seed/label outside the trusted boundary.
- A disclosed key is **never relabelled A1**: not after an abandoned transaction, RBF, a failed broadcast or a reorg.
- A replacement is a new signature (q rises).
- A shared root moves all its UTXOs together.

**These are policy labels, not game semantics.** Authorization status of replaced or abandoned transactions remains AMB-11, and disclosure propagation in the game remains AMB-18. No policy rule proves a security result.

## 4. Typed history sets (F-V02-057, F-V02-058)
- **OA events:** owner authorizations, a distinct event type in H, with source = owner. **Auth_tx(H)** = transactions with an OA event.
- **SR events:** signing requests. **Signed_tuple(H)** = (S, spent, index, leaf) tuples signed. **Signed_msg(H)** = BQSAM v2 messages signed.
- **No identification** between OA and SR, or between the typed sets, is assumed. The optional assumption **A-AUTH-SIGN** ("every SR is preceded by an OA for the same transaction") is named and **not adopted** (AMB-10).

## 5. Multi-user signing accounting (CP7 enforcement record only)
- q_s per key object is canonical. Shared keys aggregate requests across UTXOs. The global count S_tot is recorded.
- **Requirements for CP7:**
  - multiple devices or coordinators: a shared monotonic counter or a single designated signer (POL 9);
  - counter persistence across backup and restore (POL 8);
  - retirement after uncertain rollback (POL 10).
- Evaluation points (1, 2^8, 2^16, 2^64) and q_policy ≤ 2^16 are **not** production restrictions.
