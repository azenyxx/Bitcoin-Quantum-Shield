# BQS Shield — User Guide v0.2

> Research prototype, not a wallet. Use synthetic data only. The `synthetic: true` marker is a research-input gate, **not proof** that the supplied data is synthetic.

## Build and test
```
cargo build --release -p bqs-shield
cargo test --release -p bqs-shield --no-fail-fast   # cp8c: 15 tests; cp7 (historical): 36 tests, c03 deviates by design (F-60)
target/release/bqs-shield make-fixtures <dir>      # v0.2 example fixtures (valid synthetic keys)
target/release/bqs-shield make-scenarios <dir>     # CP8C differential scenarios (v1 schema)
python3 -I scripts/shield_cp8c_differential.py <v0.1-binary> <v0.2-binary> <dir>
```

## Commands
| Command | Notes |
|---|---|
| `scan --input F [--json]` | — |
| `plan --input F --fee-rate N [--json]` | Exit 4 on any planning error, including `PLAN_OVERWEIGHT`, `INVALID_DESTINATION` and `INVALID_CHANGE` |
| `policy-check --input F [--json]` | — |
| `bench`, `make-fixtures`, `make-scenarios` | — |

- Invalid input exits with code 3 and returns a JSON error object (`bqs-shield-error/v1`) whose `error_code` is one of the `ShieldError` codes.
- Unknown options exit with code 2. There are no signing, broadcast, key or network options.

## Destinations (allowlist)
- **P2WPKH / P2PKH.** An optional `pubkey` is verified against the hash; P2WPKH requires a compressed key. Without a key, `key_independence = NOT_ESTABLISHED_HASH_LEVEL_ONLY`.
- **P2SH.** `script` is required and must hash to the commitment. Allowed inner scripts: P2WPKH, single-key CHECKSIG, or m-of-n CHECKMULTISIG, all with valid keys.
- **P2WSH.** `script` is required (SHA-256 commitment). Allowed inner scripts: single-key or m-of-n.
- **Rejected:**
  - P2PK and P2TR
  - unknown and unactivated witness versions
  - BQS Native v3
  - OP_RETURN and nonstandard scripts
  - unknown or unconditional inner scripts
  - nested witness programs
  - commitment mismatches
  - any destination or change key that is exposed, already used in the dataset, or shared between destination and change (any encoding or script type)
