# Bitcoin Quantum Shield — V0.4

**Cyberdyne Systems | Research and engineering release**

## 1. Research objectives

$$
\mathrm{QSEC}_{50}\geq128,\qquad \mathrm{Adv}_{A_2}(2^{128})<\frac12
$$

These are research objectives, not established security guarantees. The complete serialized witness target is below 2,000 bytes, with safe stateless recovery and no trusted intermediary.

## 2. Engineering results

| Metric | Result |
|---|---:|
| Rust assurance version | 0.4.3 |
| Rust tests (previously reported, debug and release) | 51/51 |
| Lean structural declarations (local verification) | 15/15 |
| Historical cross-language conformance | 40/40 |
| Historical Bitcoin Core format decoding | 3/3 |
| Open scientific obligations | 11 |

This release contains the standalone, non-cryptographic Rust assurance crate, its tests and required register fixture. It validates documentary consistency, dependencies, evidence metadata and review provenance. It does not implement transaction authorization or establish cryptographic security. Lean and C++ results refer to separate historical artifacts, not code shipped here.

## 3. Experimental compactness

| Reference | Serialized witness |
|---|---:|
| V0.2 | 31,141 B |
| Forest-80 | 24,793 B |
| Frozen c2 | 3,069 B |
| Research target | < 2,000 B |

For the frozen reference transaction, weight is 3,479 WU and virtual size is 870 vB. Witness reduction versus V0.2 is 90.14%; this is not a comparison at equivalent security.

## 4. Scientific status

c2 remains an experimental comparison baseline. No replacement architecture has been selected. The joint security and compactness objectives remain unproved; no universal impossibility has been established. Structural proofs do not establish cryptographic security. Current Bitcoin consensus does not enforce the proposed authorization rules. Do not fund experimental outputs.

## 5. Reproduce Rust checks

```sh
cd rust/bqs-assurance
cargo test --locked --offline
cargo test --locked --offline --release
```

The canonical register fixture is preserved unchanged from ASSURANCE-004. Its historical descriptions are not a current project status register. The crate uses only the standard library. The original Cargo metadata is preserved (UNLICENSED, publish=false); no new license grant is implied.

## 6. Support the research

[Cyberdyne Systems](https://cyberdynesystem.cc/) · [Bitcoin Quantum Shield](https://github.com/azenyxx/Bitcoin-Quantum-Shield)
