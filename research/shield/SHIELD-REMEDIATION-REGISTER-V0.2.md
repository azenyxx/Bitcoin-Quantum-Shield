# Shield Remediation Register v0.2 (CP8C)

Evidence sources:
- **D** = differential run, v0.1 baseline binary vs v0.2 on the same synthetic scenario (evidence/checkpoints/cp8c/differential.txt). The baseline was built from unchanged Shield source at afcd102 (sha256 9732849…aed5).
- **T** = v0.2 regression test (crates/bqs-shield/tests/cp8c.rs).

| ID | Original defect (established by) | Correction | Positive / negative tests | Status |
|---|---|---|---|---|
| F-59 | Key in a revealed script reused as P2WPKH → v0.1 CONDITIONAL (D s01); compressed vs uncompressed → CONDITIONAL (D s02); x-only/negation → CONDITIONAL (D s03); private known script reuse not seen (D s05) | Provenance-tagged exposure index; x-identity; 4-encoding hashes; private metadata ≠ exposure | T f59_* (4 tests); D s01–s03, s05 → CRITICAL/HIGH | RESOLVED — EXPERIMENTALLY VERIFIED |
| F-60 | Unknown/unconditional/mismatched P2WSH destinations planned (D s07, s08, s16) | Allowlist with verified inner script and valid keys | T f60 (8 assertions); D s07/s08/s16 rejected | RESOLVED |
| F-61 | Destination and change sharing a key across types planned (D s09) | Identity-based reuse checks (dataset, exposure, destination↔change, cross-encoding) | T f61 (5 cases) | RESOLVED |
| F-62 | Unknown-key P2PKH weight 760 WU vs 888 WU true upper bound (D s10) | Template table; unknown P2PKH key = 65 B; CompactSize, marker and empty-witness terms | T f62 (exact values) | RESOLVED |
| F-63 | Invalid point accepted as exposure evidence (D s04); CP7 fixtures contain off-curve placeholder keys | libsecp256k1 validation everywhere; synth keys regenerated (first valid candidate); CP7 fixtures preserved and now rejected | T f63 | RESOLVED |
| F-64 | 409,674 WU plan generated with only a warning (D s12) | `PLAN_OVERWEIGHT` rejection (safe rejection; no splitting) | T f64 boundary 1,464 / 1,465 | RESOLVED |
| F-65 | Schema error echoed secret-shaped input (D s14); WIF-shaped descriptor not recognised (D s15) | Strict allowlist; `deny_unknown_fields`; content-free errors; recognised private formats refused | T f65 | RESOLVED (not exhaustive by design) |
| F-66 | Public API accepted any `Fixture` value (static source review: pub fields, no gate in scan/plan) | Private-field `Fixture`, built only via `Fixture::validate` | T f66 (runtime gate); type-level by construction (STATIC) | RESOLVED |
| F-67 | Partial multisig reported as EXPOSED_CLASSICAL_KEY CRITICAL (D s06) | `MultisigInfo`; slot semantics; PARTIAL vs THRESHOLD findings | T f67 (4 cases incl. duplicate keys) | RESOLVED |
| F-68 | Dataset of 3×10^15 sat (> MAX_MONEY) planned (D s11) | MoneyRange on every amount and aggregate | T f68 | RESOLVED |
| F-69 | 16 MiB+1 JSON accepted (D s13; file regenerable with make-scenarios) | Pre-read and pre-parse size limits; collection limits | T f69 (exact boundaries) | RESOLVED |
| F-70 | CP7 statement "plans at n ≥ 1,000 exceed 400k" was wrong | Correction recorded; 10k plan now rejected | bench: 1k READY 310,055 WU; 10k REJECTED 3,096,356 WU | RESOLVED |

## Behavioural deviation from the historical CP7 suite
- `cp7.rs::c03_partial_with_change` plans a P2WSH change output without its witness script.
- Under F-60 this is correctly rejected (`INVALID_CHANGE`). The test file is preserved unchanged, and the deviation is intended.
- The other 35 CP7 tests pass on v0.2.
