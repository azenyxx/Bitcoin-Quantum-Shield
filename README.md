# Bitcoin Quantum Shield (BQS) — V0.1 Research Release

**Publisher:** Cyberdyne Systems · **Target tag:** `v0.1.0-research` · **License:** [MIT](LICENSE) for BQS-owned material ([Owner attestation](docs/public/OWNER-ATTESTATION-B2.md)); third-party terms in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)

> **RESEARCH ONLY.** This is not production software. It has not been independently audited. It is not an activated Bitcoin consensus rule.
>
> - **Never fund experimental BQS witness-v3 outputs on any stock Bitcoin network.** Unmodified nodes do not enforce BQS authorization.
> - Do not use real funds or real wallet secrets.

**Research direction: QSEC-50 ≥ 128.** The H320 commitment model provides a promising mathematical margin toward this objective. Full-protocol security proof and actual-node qualification are ongoing research; the model is not a certified 128-bit security guarantee.
- Native: isolated Bitcoin Core interpreter integration (L3); full-node qualification is future work.
- Shield: synthetic-fixture research prototype.
- Independent cryptographic review is planned for a subsequent research phase.

## What is here
- **Research question:** can Bitcoin authorization reach QSEC-50 ≥ 128 (2^128 quantum queries at success ≥ ½)? The Fireblocks PQB baseline was reproduced, and a bounded study of current-consensus alternatives informed the Native architecture. Current-consensus and consensus-change designs remain distinct research tracks.
- **BQS Native 320** (`crates/bqs-native`, `crates/bqs-pqcrypto`, `scripts/native_harness`). An experimental **consensus-change** authorization design:
  - the standardized FIPS 205 SLH-DSA-SHA2-256s (not a BQS invention);
  - 320-bit H320 Merkle commitments (Trunc320 SHA-512);
  - the BQSAM v2 transaction-binding message and a shared transaction context.
  - Implemented in Rust (L1/L2) and exercised in an isolated patched copy of the Bitcoin Core v32.1 interpreter (L3). The node-path patch is available for future full-node qualification.
- **BQS Shield V0.3.1** (`crates/bqs-shield`). An offline exposure scanner, migration planner and policy checker for **synthetic fixtures only**, with no signing, broadcast or networking.

## Experimental results (isolated; see the technical report)
- SLH-DSA-256s: sign median 594.7 ms; verify 0.666 ms (historical).
- Shared-context verification: 0.60–0.62 ms per input.
- Spend size: 7,591 vB, versus PQB's 1,508 vB.
- Suites in CP8E: CP5 118, CP6 64, CP8A 24, CP8B 10, Shield 57, mathematics v6 8/8. The suites overlap; these are not unique proven properties.

## Mathematical progress

The idealized H320 preimage-search model at 50% success gives a log₂ iteration count of **158.65** for one target and **138.65** for 2^40 targets in a common search domain. The latter exceeds the numerical 128-bit research threshold by 10.65 bits for this specific model. These are commitment-layer estimates, not a proof of full BQS authorization security.

## Technical report
[docs/report/BQS-TECHNICAL-REPORT.md](docs/report/BQS-TECHNICAL-REPORT.md) (charts: [docs/report/assets/charts/](docs/report/assets/charts/); generator: [generate_charts.py](docs/report/generate_charts.py)). Claim corrections to the RC1 documents: [CLAIMS-ERRATA-V0.1](docs/public/CLAIMS-ERRATA-V0.1.md). Findings: [overlay](docs/audit/FINDINGS-DISPOSITION-OVERLAY-V0.1.md), [evidence index v3](docs/audit/RESEARCH-EVIDENCE-INDEX-V3.md).

## Build and reproduce (offline, research only)
```sh
sha256sum -c --quiet PUBLIC-RELEASE-MANIFEST.sha256
cargo build --release --workspace --locked          # requires the crates in Cargo.lock to be available
cargo test  --release --locked -p bqs-shield
python3 -I research/mathematics/bqs_qsec_models_v6.py /tmp/v6.json /tmp/v6.md evidence/checkpoints research/mathematics
python3 -I scripts/release/build_evidence_index_v3.py . /tmp/idx.json /tmp/idx.md          # portable, deterministic (no .git needed)
python3 -I scripts/release/build_findings_register_v2.py . /tmp/reg.md /tmp/reg.json
```
Native suite commands: [REPRODUCIBILITY-GUIDE](docs/release/REPRODUCIBILITY-GUIDE.md).

## Roadmap
[ROADMAP.md](ROADMAP.md): the A1 QROM transfer proof, L4 regtest qualification, an entropy and key-lifecycle specification, chain-domain binding, and independent audit.

## Contributing and security
See [CONTRIBUTING.md](CONTRIBUTING.md) and [SECURITY.md](SECURITY.md). Report vulnerabilities privately, not in public issues. History: [CHANGELOG.md](CHANGELOG.md). The original CP1 README is preserved at [docs/archive/README-CP1.md](docs/archive/README-CP1.md).

## Release scope
This package is cleared for open-source research distribution, not production use. Licensing and release provenance are documented in the [publication clearance report](docs/public/PUBLICATION-CLEARANCE-REPORT.md). GitHub private vulnerability reporting is to be enabled by the repository owner.

## Support the research

Bitcoin Quantum Shield is an open-source research initiative by Cyberdyne Systems. If you find this work valuable and would like to support continued development, mathematical research, reproducibility and independent security review, voluntary contributions are welcome.

**BTC mainnet:** `bc1qrxegtdynmn2rnhnu24gqvljlsxn83h5jhhwkk9`

Contributions are entirely optional and do not grant equity, tokens or any financial entitlement. This is a conventional Bitcoin donation address, separate from the experimental BQS authorization system. Do not fund experimental BQS outputs.
