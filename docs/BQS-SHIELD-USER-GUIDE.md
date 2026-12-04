# BQS Shield — User Guide (CP7 prototype)

> RESEARCH PROTOTYPE. This is not a wallet. Use synthetic fixtures only: the loader rejects `"synthetic": false`. Do not enter real wallet data, seeds, private keys or xpubs.

## Build
```
cargo build --release -p bqs-shield
target/release/bqs-shield info
```

## Commands
| Command | Purpose | Exit codes |
|---|---|---|
| `scan --input F [--json]` | Classifies each UTXO: exposure, risk, confidence, dimensions, eligibility | 0 ok, 3 invalid input |
| `plan --input F --fee-rate N [--json]` | Dry-run migration estimate (NOT a transaction) | 0 ok, 4 planning error (JSON error object) |
| `policy-check --input F [--json]` | Findings on key/script reuse, exposed keys, Taproot, unsupported scripts and destination policy | 0 / 3 |
| `make-fixtures DIR` | Writes the synthetic `classification.json` and `migration.json` | 0 |
| `bench` | Offline synthetic benchmark | 0 |

Any unknown option exits with code 2. There is no broadcast, signing, key or RPC option.

## Fixture format (`bqs-shield-fixture/v1`)
```json
{"format":"bqs-shield-fixture/v1","synthetic":true,
 "evidence":{"source":"...","revealed_pubkeys":["02.."],"revealed_scripts":[],"known_scripts":["5221.."]},
 "utxos":[{"txid":"<64 hex>","vout":0,"amount_sat":100000,"script_pubkey":"0014..","history":"complete|incomplete|none"}],
 "destination":{"script_pubkey":"0014..","amount_sat":500000},
 "change":{"script_pubkey":"0020.."},
 "descriptors":["wpkh(02..)"]}
```
- If `destination.amount_sat` is omitted, the plan sweeps all eligible inputs.
- A partial amount requires `change`.

## Reading results
- **CRITICAL**: the key is exposed now (P2PK, P2TR, a revealed key, or cross-type reuse).
- **HIGH**: reuse, a revealed script, or a partially exposed multisig.
- **CONDITIONAL**: no exposure observed in history claimed to be complete. This is **not proof**.
- **UNKNOWN**: insufficient evidence; treat it as potentially exposed.
- **UNSUPPORTED**: outside scope. This includes witness v2+ and BQS Native v3.

## Destination policy
- Accepted destinations are fresh P2WPKH, P2WSH, P2PKH or P2SH that are not reused anywhere in the dataset.
- Rejected destinations are P2PK, P2TR, unknown witness versions, BQS Native v3, OP_RETURN and nonstandard scripts.
- See `docs/examples/` for real outputs on the two synthetic fixtures.
