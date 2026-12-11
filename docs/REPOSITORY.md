# BQS — Repository Guide

Bitcoin Quantum Shield (BQS) V0.2 is a research prototype for post-quantum Bitcoin protection. The current public source update covers the frozen CP12.5 native mathematics baseline and CP14–CP14.2 formal models, with research status through CP14.4.

**Status:** `KEEP-CONDITIONAL` · `QSEC128-NOT-ESTABLISHED` · Research/regtest only. No independent human audit or production qualification is claimed.

## Repository structure

| Directory | Purpose |
| --- | --- |
| [`crates/`](../crates/) | Active Rust workspace: native protocol, shield, post-quantum interfaces and exact diagnostic mathematics. |
| [`formal/`](../formal/) | Current CP14–CP14.2 Lean 4 models and isolated verification entry point. |
| [`research/`](../research/) | Recent research sources, C++17 probability reference and targeted research tests. |
| [`analysis/`](../analysis/) | Earlier mathematical models, frozen CP9 formal dependencies and checkpoint research. Historical paths remain stable. |
| [`docs/`](../docs/) | Technical reports, figures, policies, reproduction guides and snapshot manifests. |
| [`evidence/`](../evidence/) | Checkpoint evidence, experimental results and supporting data. |
| [`reference/python/`](../reference/python/) | Historical Python reference models, retained for reproducibility. |
| [`scripts/`](../scripts/) | Test harnesses, reproduction and release utilities. |
| [`tests/`](../tests/) | Shared test vectors and native test data. |

## Native workspace

- [`bqs-native`](../crates/bqs-native/) — experimental native protocol implementation.
- [`bqs-pqcrypto`](../crates/bqs-pqcrypto/) — post-quantum cryptographic interfaces.
- [`bqs-shield`](../crates/bqs-shield/) — shield research prototype.
- [`bqs-math`](../crates/bqs-math/) — exact rational and finite-probability diagnostics.

Rust is the primary language for new implementation work; C++ supports independent native correspondence and Bitcoin Core research; Lean 4 supports formal proofs. Historical Python material is preserved, not an active development target.

## Research and verification

| Resource | Location |
| --- | --- |
| Technical overview | [Main README](../README.md) |
| V0.2 technical report | [Research report](v0.2/BQS-TECHNICAL-RESEARCH-REPORT-V0.2.md) |
| Mathematical register | [Consolidated theorem register](../analysis/v0.2/math-finalization-008/BQS-CONSTRUCTIVE-THEOREM-REGISTER.md) |
| Latest public source update and reproduction commands | [CP14 research update](../research/v0.2/cp14/PUBLIC-RESEARCH-UPDATE.md) |
| CP9 formal dependencies | [Lean sources](../analysis/v0.2/cp9/formal/) |
| CP14 coverage | [CanonicalCoverage](../formal/CanonicalCoverage.lean) |
| CP14.1 semantics | [CanonicalSemanticClosure](../formal/CanonicalSemanticClosure.lean) |
| CP14.2 correspondence | [CanonicalImplementationCorrespondence](../formal/CanonicalImplementationCorrespondence.lean) |
| CP12.5 independent reference | [C++17 probability reference](../research/v0.2/cp12/probability-correspondence-001/cpp/probability_reference.cpp) |

The reported frozen baseline contains 177 Rust tests (95 mathematical tests), 30 shared Rust/C++ probability fixtures and a cumulative inventory of 133 machine-checked Lean declarations (including 25 from CP14–CP14.2, based on owner-provided execution evidence). These results do not establish canonical quantitative security or machine-checked refinement of the complete Rust implementation.

## Build and reproduce

From the repository root, with the required Rust and Lean 4.24.0 toolchains installed:

```sh
cargo test --workspace --locked
cargo test -p bqs-math --locked
bash formal/verify.sh
```

For C++17 reproduction, use the commands in the [CP14 research update](../research/v0.2/cp14/PUBLIC-RESEARCH-UPDATE.md). The five current Lean source/check files were relocated without changing their contents. Their previous paths remain available at [the pre-reorganization revision](https://github.com/azenyxx/Bitcoin-Quantum-Shield/tree/e4e973c4a4ea7038e1ca03a6a72654b7fc600760). Historical manifests and reproduction paths apply to their respective snapshots; do not treat an older manifest as a complete inventory of the latest public tree.

## Project policies

[Contributing](CONTRIBUTING.md) · [Security policy](SECURITY.md) · [License](../LICENSE) · [Third-party notices](THIRD_PARTY_NOTICES.md) · [Historical repository layout](REPOSITORY-LAYOUT.md)

Use synthetic data only. Do not use real funds, private keys or production wallets with this research prototype. Stock Bitcoin does not enforce the experimental BQS witness rules. The 128-bit quantum-security objective remains unproven.
