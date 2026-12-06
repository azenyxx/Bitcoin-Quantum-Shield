# Active Regression Coverage v0.3.1 (F-99)

The historical file `crates/bqs-shield/historical/cp7_tests.rs` is preserved byte-identically (sha256 03aa8000…67e7). Active suite: `crates/bqs-shield/tests/cp7_regression_v3.rs` (36 tests), plus cp8c.rs (15) and cp8d_b.rs (6). `cargo test --release -p bqs-shield` exits 0 with 57/57.

**Method.** 34 historical tests are ported **verbatim**: same function name, same fixtures, same assertions, now executed against v0.3. A verbatim port is the most direct demonstration of preserved coverage. No existing cp8c/cp8d_b test asserts the same properties one-to-one, so none were cited in place of a port. Two tests are behavioural replacements.

| Historical ID | Active test | Coverage |
|---|---|---|
| a01_p2pk … a11_malformed_and_unsupported (11) | cp7_regression_v3, same names | Script classification; unknown / unsupported / malformed / BQS-native-experimental types; invalid hex |
| b01_missing_history_never_safe … b06_unsupported_never_low (6) | same names | Exposure and evidence handling, contradictions, cross-type and key reuse, unsupported never low |
| b07_rejects_non_synthetic_and_duplicates | same name | Synthetic-only enforcement; duplicate outpoints |
| c01_valid_sweep_and_conservation | same name | Sweep conservation; fee = vsize × rate |
| c02_known_weight_p2wpkh | same name | Transaction-weight accounting (439 WU / 110 vB) |
| **c03_partial_with_change** | **c03_partial_with_change_v3** (also cp8d_b::f86) | **Intentional replacement** (F-60 behaviour). Asserts: (1) missing witnessScript → InvalidChange; (2) wrong commitment → SCRIPT_COMMITMENT_MISMATCH; (3) valid witnessScript accepted, 2 outputs, change > 0; (4) dest + change + fee = inputs = 250,000 |
| c04_insufficient_funds | same name | Insufficient funds |
| c05_fee_exceeds_value | same name | Fee exceeds available value |
| c06_overflow | same name | Checked arithmetic (u64::MAX fee rate; > MAX_MONEY) |
| c07_invalid_destinations | same name | Invalid destinations (8 classes) |
| c08_dust_output | same name | Dust handling |
| c09_invalid_change | same name | Invalid change (P2TR, missing) |
| c10_change_below_dust_dropped_to_fee | same name | Sub-dust change dropped to fee, conservation |
| c11_empty_selection_and_unsupported_input | same name | Empty selection; unsupported inputs excluded |
| **c12_conservation_property** | **c12_conservation_property_nonvacuous** | **Strengthened.** The historical change spec (P2WSH without witnessScript) is now rejected under v0.3, so every partial-with-change case would fail before conservation is reached. The new test supplies a valid witnessScript, counts outcomes and requires ≥ 100 accepted and ≥ 20 partial-with-change plans. Observed: accepted=274 partial_with_change=79 rejected=26 |
| d01_no_network_or_broadcast_code | same name | No networking functionality |
| d02_cli_has_no_broadcast_or_key_options | same name | CLI signing / broadcasting refusal |
| d03_no_full_protection_claim | same name | No unsupported post-quantum claims |
| d04_deterministic_reports | same name | Deterministic reporting (API and CLI) |
| d05_policy_check_refuses_private_material_and_xpubs | same name | Private material and extended-key refusal, no echo |
| d06_policy_check_dataset_findings | same name | Dataset policy findings |

All 36 IDs are mapped: 34 verbatim, 1 intentional replacement (c03), 1 strengthened replacement (c12). The historical c03 remains only in the archival file.
