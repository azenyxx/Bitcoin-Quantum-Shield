# Migration Safety Analysis (BQS Shield, CP7)

## What a classical migration can and cannot do
Moving funds from an exposed output (P2PK, P2TR, or a revealed key) to a fresh hash-hidden output (P2WPKH or P2WSH) changes the **at-rest** exposure from "key public indefinitely" to "key public only during a future spend". It does **not** remove exposure:

1. **Publication window.** The migration transaction reveals every input key before confirmation. An A_q that can derive a key within roughly the confirmation time could double-spend with a higher fee. No classical construction prevents this. Shield therefore states that once practical key recovery exists, migration of exposed outputs cannot be promised safe.
2. **Consolidation.** Spending many inputs together reveals all of their keys at once and links them. Shield warns about this and does not optimise privacy.
3. **Destination lifetime.** The new output is protected only until it is spent. Reusing its key or script re-exposes it, so the destination policy rejects any script or key-hash present in the dataset.
4. **Reorg or stuck transactions.** Rebroadcast the *identical* transaction. Re-signing a variant with different inputs exposes additional keys.
5. **Hash-hidden is not post-quantum.** HASH160/SHA-256 hiding resists Shor only while the preimage stays unrevealed. BQS Native/PQB are research constructs that are not activated, and they are explicitly excluded.

## Planner safety properties (verified)
| Property | Test |
|---|---|
| Σin = Σout + fee on every success; checked arithmetic; overflow fails closed | C01, C06, C12 (300-case property) |
| Insufficient funds, fee ≥ value, dust, invalid change, empty selection all error | C04, C05, C08, C09, C11 |
| Invalid destinations rejected: P2PK, P2TR, OP_RETURN, nonstandard, v2, v3/32, v3/40, reused key | C07 |
| Unsupported inputs excluded with a reason, never silently spent | C11 |
| Exact weight on a known case (439 WU) | C02 |
| Output is an estimate (`dry_run:true`, `is_transaction:false`); no signing path exists | D01–D03 |

## Fee/policy notes
- Dust threshold: Core `GetDustThreshold` at 3000 sat/kvB. For P2WPKH this is 294 sat; for P2PKH it is 546 sat.
- Weights above 400,000 WU produce a relay-policy warning. The benchmark plan at n=1000 is 310,055 WU; at n=10,000 it is 3,096,356 WU, which is non-standard and would have to be split.
