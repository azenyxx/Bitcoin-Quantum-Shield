# Contributing

- **Synthetic data only.** Never commit real wallet material, keys, credentials, node datadirs or chainstate.
- **Preserve history.** Historical checkpoint evidence, models (v1–v6) and documents are immutable. Corrections go in new versioned files.
- **Claims.** No claims of proven 128-bit security, quantum resistance, production readiness, stock-Bitcoin compatibility, full-node qualification or FIPS certification. Label evidence: Measured / Derived / Conditional / Estimated / Open.
- **Tests.** `cargo test --release --locked -p bqs-shield` must pass. Native suites and the v6 math reproduction must stay byte-identical where they currently are.
- **Licensing.** Contributions are accepted under the MIT license. Third-party material must be listed in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) with its terms.
