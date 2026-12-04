# Quantum Risk Model v0.2 (Shield, CP8C)

The adversary model (A_q, Shor-type key recovery from any public key) and the five risk categories are unchanged from v0.1. What changed is how exposure is established.

## Key identity (MATHEMATICALLY DERIVED)
- If P is exposed, so is −P, since d(−P) = n − d(P).
- Both share the x-coordinate, and the compressed and uncompressed encodings of P and −P are four serialisations of two related points.
- Shield therefore treats one validated x-coordinate as one key identity, and indexes the HASH160 of all four encodings.
- This is conservative: it can only increase the reported exposure.

## Exposure sources (provenance kept per output)
| Source | Public? | Effect |
|---|---|---|
| `revealed_pubkeys` | yes | exposed |
| keys pushed by `revealed_scripts` | yes | exposed (a disclosed script discloses its keys) |
| P2PK outputs in the dataset | yes (on-chain) | exposed |
| P2TR output keys | yes (on-chain) | exposed |
| `known_scripts`, descriptors | **no** (private metadata) | known only. Used for identity and reuse, and to resolve weights. **Never** treated as exposure |

## Multisig (F-67)
- Slots are counted the way CHECKMULTISIG uses them: a duplicate key can satisfy several slots.
- If exposed slots ≥ m, the spending authorization is derivable under A_q: CRITICAL, finding `MULTISIG_THRESHOLD_EXPOSED`.
- If 0 < exposed slots < m: HIGH, finding `MULTISIG_PARTIAL_EXPOSURE`. This does **not** mean the UTXO is compromised.
- A script with any invalid key, or with unsupported conditions, is UNSUPPORTED.

## Point validity (F-63)
An output whose locking key is not a valid point (P2PK, or a P2TR x-coordinate not on the curve) cannot be spent through that key. Shield marks it UNSUPPORTED and INELIGIBLE rather than CRITICAL.
