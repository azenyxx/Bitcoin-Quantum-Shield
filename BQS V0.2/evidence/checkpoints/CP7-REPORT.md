# BQS-001 — CP7 Report: BQS Shield (Emergency Quantum Risk Assessment & Migration Engine)

## 1. Status
CP7 COMPLETE — research prototype implemented and validated on synthetic fixtures. Stopped for independent architectural review. CP8 has not been started.

## 2. Authorization and constraints
Owner answer: "Authorize as written".
- No mainnet tx, broadcast, real BTC, real secrets or network use: complied.
- Native crypto and consensus untouched: 0-line diff vs e7c9add in crates/bqs-native, crates/bqs-pqcrypto, scripts/native_harness and tests/native.
- Local commit only; no remote publication.

## 3. Baseline verification
- BQS-CP6-source.tar.gz SHA-256 0fb52534…0c86: OK
- HEAD e7c9add, clean tree
- CP6 manifest 296/296: OK

## 4. Implementation
- New crate: `crates/bqs-shield` (lib 499 lines, CLI 85, tests 89).
- Dependencies: serde 1.0.229, serde_json 1.0.154, sha2 0.11.3, ripemd 0.2.0, hex 0.4.3.
- No network crates (asserted by D01).
- Workspace member added. Cargo.lock updated.

## 5. Scanner
Classifies:
- P2PK, P2PKH, P2SH, P2WPKH, P2WSH, P2TR
- unknown witness versions
- BQS Native experimental (v3, 32 or 40 bytes)
- OP_RETURN, nonstandard

Inner-script recognition: single-key, m-of-n, P2SH-P2WPKH. The tokenizer is bounds-checked.

## 6. Evidence model
- Five statuses: CONFIRMED_EXPOSED, NOT_OBSERVED_EXPOSED, POSSIBLY_EXPOSED, UNKNOWN, UNSUPPORTED.
- Evidence sources: revealed pubkeys and scripts, known scripts, per-UTXO history, and a declared source.
- Contradictions are reported: a completeness claim without a source is downgraded; explicit exposure overrides a `none` history.
- Cross-type reuse detection covers P2PK↔PKH/WPKH/P2SH-WPKH.

## 7. Risk model
- Categories: CRITICAL, HIGH, CONDITIONAL, UNKNOWN, UNSUPPORTED.
- Confidence levels and five risk dimensions per UTXO.
- See research/shield/QUANTUM-RISK-MODEL-V0.1.md.
- On the classification fixture: CRITICAL 4, HIGH 1, CONDITIONAL 3, UNKNOWN 3, UNSUPPORTED 5.

## 8. Migration planner (dry-run)
- Checked u64 arithmetic; Σin = Σout + fee enforced on every plan.
- Core dust thresholds; change below dust folds into the fee.
- Destination and change policy rejects P2PK, P2TR, v2+, v3, OP_RETURN, nonstandard and reuse.
- Output carries `dry_run:true` and `is_transaction:false`. There is no signing path.
- Example (migration fixture @5 sat/vB): 4 inputs, 890,000 sat, 1,908 WU, 477 vB, fee 2,385, destination 500,000, change 387,615; conservation true; the witness-v2 input was excluded.

## 9. Key-exposure policy checker
Findings:
- REUSED_DESTINATION
- REUSED_PUBKEY
- EXPOSED_CLASSICAL_KEY
- TAPROOT_OUTPUT_KEY_EXPOSED
- REVEALED_SCRIPT
- UNKNOWN_SCRIPT_SEMANTICS
- UNSUPPORTED_DESTINATION_POLICY
- PRIVATE_MATERIAL_REJECTED
- XPUB_OR_DERIVATION_NOT_ACCEPTED
- UNKNOWN_DESCRIPTOR_SEMANTICS

Refused descriptor content is not echoed.

## 10. CLI and JSON
- Commands: `info`, `scan`, `plan`, `policy-check`, `bench`, `make-fixtures`.
- Versioned formats: bqs-shield-fixture/report/plan/policy/error v1.
- Unknown options exit 2. There is no broadcast or sign command and no key or RPC option.
- Output is deterministic.
- Examples are in docs/examples/.

## 11. Tests (A–D)
- 36 tests: A 11, B 7, C 12, D 6.
- Run 1: 35/36. c10 was a test-spec defect (change 686 ≥ dust 294 was correctly kept). Preserved.
- Run 2: 36/36.
- Run 3 (final, after a test-string hygiene change): 36/36.
- Details: CP7-TEST-RESULTS.txt.

## 12. Benchmarks (CP7-BENCHMARKS.txt)
| n | scan (ms) | plan (ms) |
|---|---|---|
| 10 | 0.03 | 0.04 |
| 100 | 0.29 | 0.43 |
| 1,000 | 2.36 | 4.79 |
| 10,000 | 35.4 | 68.2 |

- The 10,000-UTXO report is 12.5 MB; VmHWM is 66 MiB; output is deterministic.
- Historical retrieval: not applicable.

## 13. Historical regression (E)
| Check | Result |
|---|---|
| CP6 manifest | 296/296 |
| Native suite6 | 64/64 |
| CP5 suite | 118/118 |
| Core harness | 37/37 match |

## 14. Security invariants
- D01: no net/socket/HTTP/process code or dependencies.
- D02: the CLI refuses broadcast, sign, --privkey and --rpc.
- D03: no "quantum-safe" claims; a warning is present.
- D04: determinism.
- D05/D06: policy refusals.
- The non-synthetic fixture rejection is enforced in the loader.

## 15. Not implemented / limitations
- Regtest instance: NOT STARTED. There is no bitcoind binary and the RPC adapter is not implemented, so no process needs termination.
- Also not implemented: xpub derivation, descriptor checksums, Miniscript, Taproot script-path analysis, PSBT output, splitting of non-standard-weight plans.
- See docs/BQS-SHIELD-LIMITATIONS.md.

## 16. Pending items and observations (unnumbered — numbering is owner-reserved)
- Register created: research/native/PENDING-REMEDIATION-REGISTER.md.
- F-57 explanation recorded; the CP6 report is unchanged.
- **Gap:** the F-48…F-56 text is not present in the repository and was not reconstructed. The owner must transcribe it.
- Observations:
  - (a) c10 test defect, as in section 11.
  - (b) Segwit empty-witness over-count for P2SH-P2WPKH (+1 WU) was fixed during implementation, before run 2.
  - (c) The BIP-32 public test-vector string in the test was replaced with a synthetic one.
  - (d) The private-material detector is heuristic.
  - (e) Benchmark plans at n ≥ 1,000 exceed standard weight; Shield warns but does not split.

## 17. Artifacts and accounting
- Docs: BQS-SHIELD-ARCHITECTURE-V0.1, BQS-SHIELD-USER-GUIDE, BQS-SHIELD-LIMITATIONS.
- Research: research/shield/QUANTUM-RISK-MODEL-V0.1, research/shield/MIGRATION-SAFETY-ANALYSIS, research/native/PENDING-REMEDIATION-REGISTER.
- Evidence: CP7-TEST-RESULTS, CP7-BENCHMARKS, CP7-MANIFEST.sha256.
- Archive: BQS-CP7-source.tar.gz (hash in CP7-ARCHIVE.sha256, outside the archive).
- Tool calls: 1 pre-authorization question (excluded), 5 work calls (this report written in call 5), 1 delivery call. Total post-authorization: 6.
- STOP — awaiting independent architectural review.
