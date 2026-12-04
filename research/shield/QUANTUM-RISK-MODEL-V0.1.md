# Quantum Risk Model v0.1 (BQS Shield, CP7)

Evidence class: the classification rules below are a design choice, labelled **HEURISTIC/HYPOTHETICAL**. The script-structure facts they rest on (which bytes are public on chain) are **MATHEMATICALLY DERIVED** from consensus serialisation. The rules' implementation is **EXPERIMENTALLY VERIFIED** by tests A01–A11 and B01–B07 (CP7 run 2: 36/36).

## Adversary
A_q can compute secp256k1 discrete logarithms (Shor) for any public key it sees. The model makes **no assumption** about A_q's speed or arrival date. Grover-type attacks on HASH160/SHA-256 preimages are outside the threat that matters here; the CP1–CP4 QSEC analysis remains authoritative for those.

## Exposure statuses
| Status | Meaning |
|---|---|
| CONFIRMED_EXPOSED | The public key or script is public: in the locking script (P2PK, P2TR), in `revealed_pubkeys`, through cross-type reuse with a P2PK, or as a multisig key that is exposed |
| POSSIBLY_EXPOSED | Key-hash or script reuse, or a revealed script, without a direct key reveal |
| NOT_OBSERVED_EXPOSED | Hash-hidden, with history claimed complete and a declared source. **Not proof** |
| UNKNOWN | History incomplete or absent, or the script is unknown |
| UNSUPPORTED | Unknown witness version, BQS Native v3, OP_RETURN, nonstandard, or unanalysable inner script |

## Mapping to risk
- CRITICAL means exposure is confirmed and A_q needs only the on-chain data. For multisig this means ≥ m keys are exposed.
- HIGH means reuse, a revealed script, or 0 < exposed < m multisig keys.
- CONDITIONAL means NOT_OBSERVED_EXPOSED.
- UNKNOWN means no adequate evidence.
- UNSUPPORTED is never downgraded to a lower risk (test B06).

## Risk dimensions (reported per UTXO)
- Long exposure (at rest)
- Short exposure (the publication window of any spend)
- Post-disclosure (sibling outputs after a spend)
- Migration (the migration spend itself reveals the key)
- Recovery/reorg (stuck transactions or reorgs widen the window)

Unsupported types report NOT_ASSESSABLE on all five dimensions.

## Taproot
- The P2TR output key Q is in the scriptPubKey, so a key-path spend needs only dlog(Q).
- A NUMS internal key prevents the *holder* from key-path spending. It does not stop an A_q that solves dlog(Q) directly. Taproot is therefore CRITICAL regardless of script tree.
- This is MATHEMATICALLY DERIVED from BIP-341 tweak construction, since spending needs only a valid signature for Q.

## Non-goals
The model gives no probabilities, no CRQC dates and no economic prioritisation beyond amount summaries.
