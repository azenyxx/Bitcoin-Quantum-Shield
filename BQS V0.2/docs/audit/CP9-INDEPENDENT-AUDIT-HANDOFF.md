# CP9 Independent Audit Handoff (for GPT-6.2 Astra; CP9 is NOT executed in CP8E)

## Frozen baseline identity
- **Input baseline:** CP8D-A-R3 archive 5d55c15b1a9bb72cde4e0e438b3d14fd62571506940cb0bf73cd9401d6c9c5a0 (commit ae86f27).
- **RC1:** archive BQS-V0.1-RESEARCH-RC1-source.tar.gz with the SHA-256 recorded in evidence/checkpoints/CP8E-ARCHIVE.sha256 and the delivery message.
- **Manifest:** evidence/checkpoints/CP8E-MANIFEST.sha256.

## Source map
| Area | Paths |
|---|---|
| PQ crypto | crates/bqs-pqcrypto/src/lib.rs (`keygen_from_seeds`, sign, verify wrappers) |
| Native L1/L2 | crates/bqs-native/src/lib.rs (H320 l.224–233, witness rules, MAX_DEPTH_320, BQSAM v2, context), cp6.rs, cp8a.rs, main.rs |
| L3 harness | scripts/native_harness/* |
| Shield | crates/bqs-shield/src/{lib,main}.rs |
| Mathematics | research/mathematics/bqs_qsec_models{,_v2…_v6}.py and the documents |
| Release / indices | scripts/release/*, docs/release/*, docs/audit/* |

## Test map (CP8E re-execution: evidence/checkpoints/CP8E-TEST-RESULTS.txt)
- CP5: 118, including 56 ACVP sigVer.
- CP6: 64, plus byte-identical fixtures.
- CP8A: 24, plus identical jobs.
- CP8B: 10 (F-71/F-72).
- Shield: 57 (36 + 15 + 6).
- Math v6: 8, with v1–v5 recursively byte-identical.
- C++ harness: not re-run.
- Suites overlap; counts are not unique properties.

## Audit priorities
**P0**
- Source integrity (manifests, archive chain).
- Cryptographic authorization correctness (witness parsing, H320 path, BQSAM v2 binding, verify call).
- Consensus-bypass possibilities (v3 program-length handling; anyone-can-spend on stock nodes).
- FFI and context identity (context ↔ transaction binding, lifetime, thread safety).
- Mathematical claim validity (register v0.5, F-117/F-123/F-124, F-54).
- Shield migration safety (F-83…F-88, c03/c12).
- Native L4 qualification gap.

**P1**
- Key lifecycle (PQ-KEY-LIFECYCLE-POLICY-V0.2).
- Entropy (F-116/F-125/F-126).
- Message binding (F-113/F-118).
- Cross-domain replay (F-96/F-104).
- Dependency security (unaudited slh-dsa; pre-release signature crate).
- Resource exhaustion (per-input caps; no network budget).
- Reproducibility.
- Documentation accuracy.

## Known proof obligations
- Quantum EUF-CMA bound for SLH-DSA-SHA2-256s reaching ½ at ≥ 2^128 queries (ITSR/DSPR proofs; quantum lifting of 2024/910).
- Transfer of the CFHL fixed-target bound to hidden-input, multi-target and Merkle targets, with exact (q+1) rational handling (F-127).
- Reversible key-generation cost for seed search (F-126).
- Qualified entropy-source specification.
- QRES model.
- LEAKAGE and OTHER terms.

## Known implementation limitations
See docs/release/RESEARCH-LIMITATIONS.md.

## L4 acceptance gates
See docs/release/LEVEL4-RECOVERY-HANDOFF.md. **Source-level audit ≠ node-level qualification.**
