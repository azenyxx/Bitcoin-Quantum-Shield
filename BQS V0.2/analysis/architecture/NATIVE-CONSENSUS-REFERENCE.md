# H19 native consensus reference (comparison only; no fork work)
| Item | Kind | Capability | Notes |
|---|---|---|---|
| BIP-360 (P2MR) | Bitcoin proposal (not activated) | output type without a key path (Merkle root of scripts) | **adds no PQ signature verification itself**; removes Shor exposure of the key path |
| BIP-361 | Bitcoin proposal (not activated) | migration / sunset of quantum-vulnerable outputs | details UNVERIFIED in CP4 |
| OP_CAT (BIP-347) | Bitcoin proposal | concatenation: enables Merkle paths, Lamport/WOTS digit handling, CAT-based introspection | in P2MR leaves, OP_CAT + introspection would allow a hash-based OTS over the transaction (HYPOTHETICAL composition, unverified) |
| Native hash-based signature opcode | hypothetical extension | verify an SLH-DSA or stateful HBS signature directly | the most direct route |
| SLH-DSA (FIPS 205) | NIST standard | stateless hash-based signatures | e.g. SHA2-128s: 7,856 B signature, 32 B pk (recalled; re-check) |
| ML-DSA (FIPS 204) | NIST standard | lattice signatures | ML-DSA-44: 2,420 B signature, 1,312 B pk (recalled; re-check) |
| SHRINCS | research proposal | compact stateful hash-based signatures for Bitcoin | parameters UNVERIFIED |

NIST categories ≠ QSEC (Grover-query bits).

**Minimal capability set for a BQS-class 128-bit design (HYPOTHETICAL):**
- either **(i)** a key-path-free output (BIP-360-like) plus OP_CAT-class data handling, which enables a WOTS/Lamport leaf whose QSEC would be bounded by SHA-256 multi-target (≈ 124–128 per target, by parameter choice);
- or **(ii)** a single native signature-verification opcode for a standardised hash-based scheme.
