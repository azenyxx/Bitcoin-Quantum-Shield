# CP3A — Canonical A1 mapping

## Experiments compared
| Name | Source |
|---|---|
| **G_A1** | research/mathematics/A1-SECURITY-GAME-V0.1.md (canonical) |
| **UNAUTH_A1** | BQS-UNAUTH-SPEND_A1, BQS-SECURITY-OBJECTIVE-V0.2.md §1–2 |
| **EXP-H320** | CP2F integrated theorem |
| **A1-R** | CP2F bridge |

## Relationship classes
| Class | Meaning |
|---|---|
| IDENTICAL | Same element |
| SUPERSET | The CP2F side gives the adversary at least as much (conservative superset) |
| ADD-ASSUMP | CP2F adds an assumption the canonical game does not state |
| RESTRICTED | CP2F covers only part of the canonical cases |
| UNRESOLVED | The canonical text is ambiguous or not covered |

"Canonical restriction" marks exclusions already in G_A1. "**NEW**" marks restrictions introduced by CP2A–CP2F.

## Mapping
| Element | G_A1 / UNAUTH_A1 | EXP-H320 / A1-R | Class |
|---|---|---|---|
| Oracle access | H = SHA-512 (QROM); A-DS assumed | SHA-512 and SHA-256 independent ROs; A-DS **derived** (CP2D DS1–DS3) | SUPERSET (extra SHA-256 access) + ADD-ASSUMP (A-RO-SHA256, NEW, needed for Lemma K). A-DS: discharged in ROM |
| Honest key generation | Keys from entropy policy P (any P in KEY-ENTROPY-ANALYSIS) | P = A-SEED-IND only, one preassigned key per leaf (K = L) | RESTRICTED (NEW). Other P open; model B not qualified (CP2E §6) |
| Key indexing | Keys indexed i = 1..T, while trees have L_i ≥ 1 leaves; the content of leaves beyond one per target is unspecified | Every leaf is an actual SLH-DSA-SHA2-256s key leaf with its own A-SEED-IND key | **UNRESOLVED** in the canonical text. CP3A reads it as one key per leaf (interpretation call) |
| Commitment construction | H320 leaf and branch, `merkle_320`, d_i ≤ 32, all nodes honest | Same functions and serialization | IDENTICAL |
| Target population | T roots, reused roots excluded (case 4) | T disjoint trees (R1), pairwise-distinct leaves (R2) | Root reuse: canonical restriction. **Key or leaf reuse across targets, shared subtrees: RESTRICTED (NEW; T2-DUP)** |
| Forest topology | L_i ≥ 1, d_i ≤ 32; T ≤ 2^40 (stress envelope) | Any topology; numbers at full forests L ≤ T·2^d (monotone) | IDENTICAL (envelope); evaluated worst case |
| Public information | Roots, amounts, outpoints, algorithms, tags, P (Kerckhoffs) | Class (i) r₀, topology, roots, class (ii) root-derived data | IDENTICAL, given ADD-ASSUMP F-V02-022: public data depend on the seeds only through the roots |
| Funding transactions and outpoints | Public | Class (ii): computed from roots plus seed-independent data | IDENTICAL under the same condition |
| Wallet metadata | Included via H∞(· \| metadata) (case 6) | Must be seed-independent (SP-4); no derivation exists under A-SEED-IND | RESTRICTED (NEW): seed-correlated metadata not covered |
| Adversarial precomputation | Counted in q; no non-uniform advice; oracle fixed before targets | A-NO-ADVICE; Q total including precomputation | IDENTICAL |
| Quantum-query accounting | G_A1: q queries to H. UNAUTH: Q counts every oracle query, parallel queries individually | Q total over SHA-256 and SHA-512, charged to SHA-512 (overcount); Q′ = Q + 34 includes simulation and verifier | SUPERSET (conservative) |
| Target selection | Any-target, all roots visible | Any-target win over τ | IDENTICAL |
| Unauthorized-spend acceptance | (i, tx, w) passes the BQS v3 rules for UTXO i on BQSAM_v2(tx) | Accepted H320 opening for ρ_τ | Related by Theorem A1-INC (CP3A-A1-SECURITY-THEOREM) |
| Lifecycle exclusions | No signatures or disclosures (case 5); no multi-party nodes | R3 plus pre-disclosure; SP-6 | Canonical restrictions. Plus **NEW**: R1/R2 (no key or subtree reuse) |
| Verifier | Specification-conformant (exhaustive lemma; E_OTHER = deviation) | Specification rule as implemented in `verify_input_320_core` | IDENTICAL for the specification. Implementation conformance is a separate layer (PO-IMPL-001) |

Excluded or restricted cases are **not** proven secure. They are open.
