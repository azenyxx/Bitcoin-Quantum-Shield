# CP4D — Authorization history and signing policy

## 1. Abstract history objects (A3)
| Object | Definition (abstract) | Source |
|---|---|---|
| Signing request | Adversary query (target, tx, spent outputs, index) to the signing oracle | DEF |
| Owner authorization | Owner approval of a transaction (OBJ, W-OBJ); relation to signing requests: AMB-10 | OBJ |
| Generated signature | Oracle output: an honest BQSAM v2 signature over the request tuple | DEF |
| Published transaction | Transaction made public, with its witness | DEF "all previously published" |
| Replacement transaction | Later signed transaction conflicting with an earlier one (RBF) | OBJ A3, DEF S3 |
| Abandoned transaction | Signed transaction that is never confirmed | OBJ A3, DEF S3 |
| Accepted transaction | Transaction whose witness passes specification-level validation | SPEC |

The history **H** is the ordered sequence of requests, signatures, publications, replacements and abandonments. The authorized set **Auth(H)** and the signed set **Signed(H)** are distinct objects: W-OBJ uses Auth(H) and W-DEF uses Signed(H).

## 2. Carried ambiguities
AMB-1 … AMB-9 (CP4C spec §8) are carried unchanged.

## 3. New A3 ambiguities
| ID | Ambiguity |
|---|---|
| AMB-10 | Whether every signing request constitutes an owner authorization, i.e. whether Auth(H) = Signed(H) projected to transactions |
| AMB-11 | Authorization status of replaced and abandoned transactions. No revocation semantics exist in OBJ or DEF |
| AMB-12 | Budget scope: DEF counts q_s per key; per-leaf, per-target and per-UTXO counts are undefined when keys are shared (A4 overlap) |
| AMB-13 | Signing randomness (FIPS 205 hedged or deterministic opt_rand) is not specified canonically; honest randomness is **not** assumed uniform or independent |
| AMB-14 | Whether returned signatures and published witnesses count as A2-style disclosure of the leaf, pk and path |
| AMB-15 | Whether reorgs and recovery (DEF S3) are inside A3 (OBJ lists replacements and abandonment only) |
| AMB-16 | Domain of signing-oracle inputs: whether the spent-output data in a request must equal the challenger's canonical UTXO data |

**CP6 / Owner consistency requirements:** fix Auth(H) versus Signed(H) (AMB-2, AMB-10, AMB-11), budget scope (AMB-12), disclosure semantics (AMB-14) and the oracle input domain (AMB-16).

## 4. Signing-policy specification
| Budget scope | Canonical status | Mathematical assumption or enforcement |
|---|---|---|
| Per key | **q_s per key**: the canonical experiment parameter (DEF, OBJ). No value is fixed | Theorem parameter; enforcement via counters (CP7) |
| Per leaf | Undefined (AMB-12) | — |
| Per target | Undefined (AMB-12) | — |
| Per UTXO | Undefined (AMB-12) | — |
| Global | Not defined | Relevant to multi-user accounting (CP4E) |

**Existing values:**
- q_policy ≤ 2^16 per key is **documentation only**: not a proven threshold, not enforced (POL).
- The research evaluation points 1, 2^8, 2^16 and 2^64 are **not** authorized production restrictions.
- PO-FORS-001 numerics at q = 2^16 and 2^64 are conditional covering figures, not a proof of ITSR.

**Implementation-enforcement requirements (CP7, recorded only):** monotonic signing counters; a backup or restore that never resets counters; one designated signer or a shared counter; key retirement if rollback cannot be excluded (POL items 8–10).
