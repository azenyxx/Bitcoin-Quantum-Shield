# Shield Release Remediation v0.3 (CP8D-B)

Evidence sources:
- **D**: differential run of v0.2 (CP8C baseline binary) vs v0.3 on synthetic scenarios s17–s21 (evidence/checkpoints/cp8d-b/differential.txt).
- **T**: active suite crates/bqs-shield/tests/cp8d_b.rs (6 tests) plus cp8c.rs (15 tests).

Output schemas move to `report/v3`, `plan/v3` and `policy/v3`. Input schema v2 is unchanged (v1 is still accepted).

| ID | Reproduced defect (D) | Correction | Tests | Status |
|---|---|---|---|---|
| F-83 | s17: a 16-of-16 P2SH destination (547-byte redeemScript, unspendable) was planned | P2SH redeemScript ≤ 520 bytes (**consensus**, stack-element limit), checked for destinations and for inputs (oversized known scripts are UNSUPPORTED and INELIGIBLE). P2WSH witnessScript ≤ 3,600 bytes (**relay policy**). P2SH multisig scriptSig ≤ 1,650 bytes (**relay policy**). Unknown spending conditions are rejected | T f83: 35-byte and 513-byte (15-of-15) accepted; 547-byte rejected; hash-matching unspendable input; CHECKSIGVERIFY template rejected; 3,601-byte witnessScript rejected; legacy P2SH with uncompressed keys accepted | RESOLVED, EXPERIMENTALLY VERIFIED |
| F-84 | s18: P2WSH with an uncompressed key was planned | Uncompressed keys in SegWit v0 destinations (P2WPKH, P2SH-P2WPKH, P2WSH single/multisig) are rejected and labelled **relay policy WITNESS_PUBKEYTYPE, not consensus**. SegWit v0 inputs with known uncompressed keys are INELIGIBLE (non-standard spend). Legacy P2SH/P2PKH keep uncompressed keys | T f84 (7 assertions) | RESOLVED |
| F-85 | s19: a key exposed by a bare multisig output was missed (CONDITIONAL); s21: an arbitrary push in an unrecognized revealed script was over-claimed as exposure | Recognized templates only: bare CHECKMULTISIG keys are indexed (provenance `bare_multisig_output`), while the spending policy stays UNSUPPORTED. Revealed scripts expose keys only from recognized templates. Valid points in unrecognized scripts become `POSSIBLE_KEY_IN_UNRECOGNIZED_SCRIPT` (REVIEW), not exposure. Invalid points are never indexed | T f85 | RESOLVED |
| F-86 | The combined test command exited 101 (CP8C) | `tests/cp7.rs` moved byte-identically (sha256 03aa8000…67e7) to `historical/cp7_tests.rs`, outside cargo test discovery. The active gate covers missing witnessScript, wrong commitment, valid witnessScript and exact conservation | `cargo test --release -p bqs-shield` exits **0**. Historical copy run separately: 35/36 (c03) | RESOLVED |
| F-87 | s20: the free-form evidence `source` was echoed in every assessment | The source is reported only as `declared source (sha256:<16 hex>)`. The CLI read error no longer echoes the path. Content-free error categories retained | T f87 (JSON and CLI) | RESOLVED (scoped) |
| F-88 | The typed `FixtureInput` path had no aggregate bound | `aggregate_input_bytes` (checked sum of every variable-length field) ≤ 16 MiB is enforced in `Fixture::validate`. Exact boundary accepted; +2 bytes rejected | T f88 | RESOLVED. Bounds data **after** the caller has allocated it |

## Intentionally retained public metadata (F-87 scope)
- Retained: outpoints, script_pubkeys, key-identity labels (x-coordinates / hash160), amounts, the input SHA-256, and error field paths such as `utxos[3].script_pubkey`.
- Never echoed: rejected descriptor content, free-form source text, schema-error content.
- No claim of complete secret detection.
