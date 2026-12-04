# Bitcoin Quantum Shield (BQS) — V0.1 Research Release

**Cyberdyne Systems — Technical research report**  
**Public research release v0.1.0-research | December 2026 | Publication status: see [PUBLICATION-CLEARANCE-REPORT](docs/public/PUBLICATION-CLEARANCE-REPORT.md)**  
**Research objective: QSEC-50 ≥ 128 | Full-protocol proof qualification in progress.**

> **Research only. Not production software, not independently audited, not an activated Bitcoin consensus rule. Never fund experimental BQS witness-v3 outputs on stock Bitcoin networks. Unmodified nodes do not enforce BQS authorization. Do not use real funds or real wallet secrets with these prototypes.**

**Open-source research by Cyberdyne Systems · Rust / C++ / Python · [MIT](LICENSE)**

[Technical report](docs/report/BQS-TECHNICAL-REPORT.md) · [Architecture](docs/release/MASTER-ARCHITECTURE-V0.1.md) · [Evidence index](docs/audit/RESEARCH-EVIDENCE-INDEX-V3.md) · [Roadmap](docs/ROADMAP.md) · [Security](docs/SECURITY.md) · [Support the research](#support-the-research)

## Research highlights

| Research metric | V0.1 result |
|---|---:|
| Primary quantum-query research objective | 128 bits |
| H320 idealized search exponent, one target | 158.65 bits |
| H320 idealized search exponent, 2^40 targets in a common domain | 138.65 bits |
| SLH-DSA-SHA2-256s signature | 29,792 bytes |
| Historical CPU signing median (CP6) | 540 ms |
| Native 320 synthetic spending example | 7,591 vB |
| Shield active regression tests (CP8E) | 57/57 |

The H320 figures describe an idealized commitment-layer search model, not a full-authorization security guarantee. Native requires an experimental consensus change; Shield remains a synthetic-data research prototype.

## 1. Abstract

BQS investigates whether Bitcoin authorization can withstand quantum adversaries at a target of 128 bits of quantum query complexity. We reproduced a published Fireblocks PQB baseline, explored a bounded family of current-consensus alternatives, and built two research prototypes: BQS Native 320, an experimental consensus-change authorization architecture using standardized SLH-DSA-SHA2-256s, and BQS Shield V0.3.1, an offline synthetic-fixture risk assessment and migration-planning tool. Native is integrated into an isolated patched copy of the Bitcoin Core interpreter, not a running node. Six versions of numerical models support reproducible analysis. In the idealized common-domain H320 search model, the 50%-success iteration exponent is 158.65 for one target and 138.65 for 2^40 targets, providing a promising component-level margin toward the 128-bit objective. Ongoing work addresses full-authorization proof qualification and the separate current-consensus research objective. These figures are not a full-protocol security guarantee.

## 2. Research objectives and evidence convention

The principal objective is $QSEC_{50}\ge128$, with adversarial success probability at least 1/2 and a precisely specified oracle. We distinguish nominal exponents, query counts, Grover iterations, reversible primitive evaluations and quantum resources (QRES). Owner computation and miner fees are separate. A low-cost owner workflow is a design objective, not a demonstrated economic guarantee. The project uses Rust, C++ and Python. Labels in this report: **Measured** (isolated experiment), **Derived** (mathematical calculation), **Conditional** (assumptions required), **Estimated**, **Open**. Historical execution logs are not independent retests.

At equal success probability and resource units, the ratio of 128-bit to 64-bit attack work is

$$\frac{2^{128}}{2^{64}}=2^{64}=18,446,744,073,709,551,616.$$

This ratio is not an established BQS-versus-PQB security improvement.

## 3. Threat model

A quantum adversary may use Shor-type attacks against conventional elliptic-curve authorization and quantum search against hash-based constructions. The BQS mathematical model considers specified classical signing queries and quantum oracle access; assumptions differ by profile. Conventional Bitcoin outputs are not protected by BQS Native. The A1–A4 lifecycle distinguishes undisclosed authorization, disclosed authorization, repeated signing, and key/root reuse. Honest tree generation is assumed in the supported V0.1 research model; adversarial multi-party tree construction is excluded. See [`research/threat-model/`](research/threat-model/) and [`research/mathematics/SECURITY-DEFINITIONS-V0.7.md`](research/mathematics/SECURITY-DEFINITIONS-V0.7.md).

## 4. Fireblocks PQB baseline and current-consensus research

The baseline is Fireblocks PQB at commit [`e99da3d2ed5d7e248bfdadb6f935ca837214572d`](https://github.com/fireblocks-labs/pqb/tree/e99da3d2ed5d7e248bfdadb6f935ca837214572d). CP1 reproduced its strict-DER probability and security arithmetic, and CP2 tested selected inputs using an isolated Bitcoin Core interpreter. This is not an independent full-node or mainnet validation.

The baseline model gives $p\approx2^{-45.4259}$ (repository precision; research/baseline/BASELINE.md), with three rounds and multiplicities 6, 12, 4:

$$SEC=3(-\log_2 p)-\log_2(6\cdot12\cdot4)\approx128.10765,$$

$$QSEC_{nominal}=SEC/2\approx64.05383.$$

The modeled baseline assumes independent puzzle trials and other protocol assumptions. CP3 derived a sequential-renewal owner-work estimate of $2^{47.198}$ candidate tests; the roughly USD 3.06 GPU cost is an estimate, not a reproduced GPU benchmark. CP2 accounted for 199 of 201 counted operations in the examined fixture. CP3–CP4 explored script compression, hash-chain tables, direct hash selection and alternative layouts. The bounded search identified configurations reaching approximately 64.85 modeled quantum bits within 100× baseline owner work at measured costs. These findings informed the transition to a dedicated experimental Native authorization design; the current-consensus research track remains open. The conclusions apply only to the investigated family. See [`research/baseline/BASELINE.md`](research/baseline/BASELINE.md), [`evidence/checkpoints/CP2-REPORT.md`](evidence/checkpoints/CP2-REPORT.md), `CP3-REPORT.md` and `CP4-REPORT.md` (latter two in the same directory).

## 5. BQS Native 320 architecture

BQS Native is an experimental consensus-change proposal, not a new signature algorithm. The primary profile uses SLH-DSA-SHA2-256s (FIPS 205), 40-byte commitments, an experimental witness-v3 program, and BQSAM v2. It has no internal elliptic-curve key path. The historical 256-bit reference profile is not the primary consensus candidate.

```mermaid
flowchart TD
    A[Transaction + spent outputs] --> B[Canonical bound-field projection]
    B --> C[Shared SHA-512 transaction context]
    D[Witness leaf and Merkle path] --> E[H320 commitment check]
    C --> F[BQSAM v2 authorization message]
    E --> F
    G[SLH-DSA signature] --> H[Experimental signature verification]
    F --> H
    H --> I[Isolated interpreter result]
```

The H320 primitive in the implementation is

$$H_{320}(t,d)=\operatorname{Trunc}_{320}(\operatorname{SHA512}(|t|_{8}\parallel t\parallel d)).$$

Leaves and branches use different tags; branch children are sorted lexicographically. The verifier checks the commitment, leaf template, algorithm identifier and signature. The profile imposes a 33,000-byte experimental witness cap and a maximum proof depth of 32. The cap is a BQS rule, not a universal Bitcoin limit.

| Component | Status |
|---|---|
| Rust cryptographic wrapper and experimental authorization | Implemented (L1/L2) |
| C++ Core interpreter integration | Historical isolated harness evidence (L3) |
| Node-path source patch | Available for future build and validation |
| Regtest node, mempool, actual chainstate and reorg qualification | Next engineering phase (L4) |
| Production key generation | Future entropy and lifecycle qualification |

See [`crates/bqs-native/src/lib.rs`](crates/bqs-native/src/lib.rs), [`crates/bqs-native/src/ctx.rs`](crates/bqs-native/src/ctx.rs), [`crates/bqs-pqcrypto/src/lib.rs`](crates/bqs-pqcrypto/src/lib.rs), and [`scripts/native_harness/`](scripts/native_harness/).

## 6. Signature and transaction binding

FIPS 205 parameters for the primary profile: n=32 bytes, h=64, d=8, a=14, k=22, w=16, WOTS length=67. The public key is 64 bytes. The signature-size calculation is

$$|SIG|=32\,[1+22(1+14)+64+8\cdot67]=29,792\ \text{bytes}.$$

The 138-byte BQSAM v2 message includes a versioned domain, algorithm and binding flags, transaction context, input index and leaf commitment. The context binds version, locktime, all input outpoints, spent values and scripts, sequences, and outputs. Witnesses and scriptSigs are intentionally excluded. Canonical serialization of the bound-field projection is distinct from the hash of that serialization, which is not mathematically injective. BQSAM v2 does not bind a chain identifier; cross-domain replay remains a future research item. The signature is verified under the profile-specific FIPS context. No FIPS module validation is claimed.

## 7. Shared context and validation scaling

CP8A introduced a shared immutable context for each transaction. In the measured family with fixed-size inputs, it avoids re-parsing the complete transaction per input. At 16 inputs, parsed bytes decreased from 7,667,872 to 479,242 (16×); one parse and context commitment remain, plus one signature verification per input. This is an operation-count improvement, not a 16× measured speedup of all validation.

![CP8A shared-context scaling](docs/report/assets/charts/context-scaling.svg)

The C ABI requires live handles and valid caller-owned pointers. Node cache isolation, context ownership, resource limits and startup guards remain unqualified on actual node execution.

## 8. BQS Shield V0.3.1

Shield is a separate offline Rust prototype for synthetic fixtures. It classifies recognized script templates, indexes evidence of key disclosure, identifies key reuse, evaluates conditional risk and builds migration estimates. It has no signing, broadcast or networking paths in the tested scope. It rejects unsupported/unactivated destinations and checks recognized spending scripts, amount limits, standard-policy weight limits, dust estimates and conservation:

$$\sum_i v_i=\sum_j v'_j+fee.$$

The active regression suite contains 57 tests. In the historical c12 conservation test, 274 of 300 synthetic scenarios yielded accepted plans, including 79 partial migrations with valid change. These are planning outputs, not spendable transactions or evidence of wallet readiness. The synthetic marker is not proof that input data contains no real information; only synthetic data is authorized. See [`crates/bqs-shield/`](crates/bqs-shield/), [`research/shield/ACTIVE-REGRESSION-COVERAGE-V0.3.1.md`](research/shield/ACTIVE-REGRESSION-COVERAGE-V0.3.1.md) and [`docs/release/RESEARCH-LIMITATIONS.md`](docs/release/RESEARCH-LIMITATIONS.md).

![Historical CP7 Shield performance](docs/report/assets/charts/shield-scaling.svg)

The plotted CP7 benchmark is historical, not a benchmark of V0.3.1. Later versions impose stricter validation and reject overweight plans.

## 9. Quantum commitment analysis

In the idealized small-success-fraction model for uniform target search, with T targets in a common domain and b output bits, the fraction is approximately $p=T/2^b$ and Grover iterations at 50% success are approximately

$$q_{50}\approx\frac{\pi}{8\sqrt p},\qquad \log_2q_{50}\approx\frac{b-\log_2 T}{2}+\log_2(\pi/8).$$

![Idealized commitment search](docs/report/assets/charts/commitment-search.svg)

| Targets | H160 | H256 | H320 |
|---:|---:|---:|---:|
| 1 | 78.65 | 126.65 | 158.65 |
| 2^10 | 73.65 | 121.65 | 153.65 |
| 2^20 | 68.65 | 116.65 | 148.65 |
| 2^30 | 63.65 | 111.65 | 143.65 |
| 2^40 | 58.65 | 106.65 | 138.65 |

These are idealized **log2 iterations**, not established attack costs or full authorization guarantees. Target distributions, query units, auxiliary information, and memory matter. A supervisor-verified fixed-target QROM bound from CFHL, Example 5.18 (k=1, M=2^320), is

$$\Pr[success]\le\frac{(\sqrt{10}q+1)^2}{2^{320}}.$$

It yields approximately $2^{-60.678}$ at $q=2^{128}$ for the stated independent fixed-target model. The idealized H320 results provide a 10.65-bit iteration-exponent margin over 128 at $T=2^{40}$. The next proof objective is to extend applicable bounds to hidden-input, dependent Merkle and multi-target BQS roots and to compose them with authorization-security terms. The fixed-target result and idealized search estimates are distinct, and neither is a full BQS authorization proof.

## 10. Signature proof margin and repeated signing

The isolated SM-UD term from Hülsing–Kudinov (2022/346) in the considered model is $12q/2^{n/2}$, where n is in bits. With the multiplicity w=16 and n=256, its threshold at advantage 1/2 is

$$\log_2q=127-\log_2(12\cdot16)\approx119.415.$$

This is a limitation of an isolated proof-bound expression. It is neither a constructive attack nor a lower bound for full BQS security. The full SLH-DSA quantum EUF-CMA bound, ITSR/DSPR assumptions, quantum lifting and SHA-2 instantiation remain open. Formal proof source was inspected historically, not re-executed.

The V5/V6 FORS covering model provides numerically enclosed conditional estimates under random-oracle and occupancy assumptions. At $2^{16}$ signatures per key, log2 of the conditional covering-probability upper bound is approximately -336.13063; at $2^{64}$ it is -249.44243. The corresponding idealized search-iteration estimates are 166.72 and 123.37. They are not full-signature security levels or qualified attacks. V5 introduced conservative numerical enclosures, and V6 preserves complete interval strings for reproducible analysis.

![FORS conditional covering search](docs/report/assets/charts/fors-covering.svg)

## 11. Exposure stages, entropy and composition

| Stage | Research focus |
|---|---|
| A1: no prior disclosure | Transfer commitment bounds to honest hidden roots and qualify complete authorization |
| A2: authorization disclosed | Quantum signature and message-binding security |
| A3: repeated signing | Conditional signature-history and key-lifecycle analysis |
| A4: key/root reuse | Multi-target exposure; reuse prohibited by proposed policy |

A1 requires an applicable reduction from a successful authorization to events such as obtaining a valid opening, key recovery, leakage and verifier deviation. The candidate decomposition is

$$Adv_{A1}\le\varepsilon_{opening}+\varepsilon_{key}+\varepsilon_{leakage}+\varepsilon_{other}.$$

This remains incomplete; unknown terms cannot be assigned zero. The prototype accepts explicit seeds but has no qualified production entropy source. In an idealized uniform shared-domain seed search, the minimum space exponent at the 128-iteration-bit target is approximately $258.697+\log_2T$. This is not a production RNG specification, nor a primitive-query bound. The actual conditional entropy and cost of reversible key generation must be analyzed. The provisional $2^{16}$ signatures per key policy is not consensus enforced and is not a proven security threshold.

![Conditional seed search](docs/report/assets/charts/seed-search.svg)

## 12. Experimental comparison with Fireblocks PQB

| Parameter | Fireblocks PQB | BQS Native 320 |
|---|---|---|
| Quantum security | ~64 nominal bits in reported/reproduced arithmetic model | ≥128 bits — research target |
| Commitment width | 160 bits | 320 bits |
| Architecture | Hash puzzles | SLH-DSA + H320 |
| Owner computation | ~USD 3 GPU, estimated and not reproduced | ~0.54 s CPU signing median (CP6 historical measurement) |
| Spending transaction size | 1,508 vB (historical fixture) | 7,591 vB (synthetic historical fixture) |
| Repeated signing | Restricted; exposure affects security | Supported by the signature primitive; lifecycle security under research |
| Consensus changes | Not required by PQB design; examined script nonstandard for relay | Required; stock nodes do not enforce Native |
| Open source | Yes | MIT open-source research package v0.1.0-research |
| License | MIT per pinned baseline | MIT for BQS-owned material (Owner attestation recorded); NIST, Bitcoin Core and Fireblocks notices in [THIRD_PARTY_NOTICES.md](docs/THIRD_PARTY_NOTICES.md) |
| Full-protocol 128-bit proof scope | Outside the reported ~64-bit nominal model | Ongoing mathematical qualification |

![Historical transaction size comparison](docs/report/assets/charts/transaction-size.svg)

Native's example transaction is approximately 5.03× larger. At a hypothetical 10 sat/vB, transaction fees would be 15,080 and 75,910 sat, respectively; actual fees depend on network conditions and transaction shape. Owner GPU cost and CPU signing time are different measurement types; no directly measured monetary speedup is claimed. The two architectures do not operate under the same consensus rules.

## 13. Benchmarks and test evidence

| Metric | Value | Evidence class |
|---|---:|---|
| SLH-DSA-256s keygen | 37.9 ms median | CP5 historical isolated measurement |
| SLH-DSA-256s signing | 594.7 ms median; 540 ms in CP6 | Historical isolated measurement |
| SLH-DSA-256s verify | 0.666 ms median | CP5 historical isolated measurement |
| Shared-context verification per input | 0.599–0.621 ms | CP8E reported fresh isolated measurement |
| Native 320 spending size | 7,591 vB | CP6/CP8A historical measurement |
| Schnorr comparator | 0.045 ms | CP6 historical measurement |

| CP8E suite | Reported result |
|---|---:|
| CP5 (includes 56 ACVP sigVer vectors) | 118/118 |
| CP6 | 64/64 |
| CP8A | 24/24 |
| CP8B | 10/10 |
| Shield | 57/57 |
| Mathematical V6 | 8/8 (independently reproduced in supervisor review) |

Counts overlap; they are not unique proven properties. Rust execution is supported by delivered logs, not independently rerun in the supervisor environment. C++ harness was not rerun in CP8E. No full-node, FIPS validation, side-channel or vulnerability-database qualification is claimed. The isolated benchmark does not establish network-wide DoS safety.

## 14. Research and engineering milestones

| Research track | Main contribution |
|---|---|
| Baseline and current-consensus research | Reproduced PQB arithmetic, selected interpreter fixtures and bounded script-layout research |
| Native cryptographic implementation | Standardized SLH-DSA integration, H320 commitments and transaction-bound authorization |
| Native interpreter integration | Rust/C++ interface, isolated Core validation and shared immutable transaction context |
| Shield | Offline exposure classification, migration planning, policy checks and 57 active regression tests |
| Mathematical research | Six model versions, finite fixed-target QROM analysis, entropy models and conditional FORS enclosures |
| Release engineering | Consolidated technical documentation, portable evidence indices, MIT licensing and reproducible source package |

The research archive retains checkpoint reports, test evidence, mathematical models and historical records. See the [evidence index](docs/audit/RESEARCH-EVIDENCE-INDEX-V3.md) and [findings overlay](docs/audit/FINDINGS-DISPOSITION-OVERLAY-V0.1.md) for detailed provenance and scope. The findings inventory is not a count of confirmed vulnerabilities or an independent audit.

## 15. Reproducibility and software provenance

Baseline archive: `BQS-V0.1-RESEARCH-RC1-source.tar.gz`  
SHA-256: `3338a2e9c7701ec775fa8e8b084ee8ebb489bef148acf73a19dd269f60d0ed66`  
Reported source revision: `824b500`.

From the original extracted RC1 root (not a subsequently modified public package):

```sh
sha256sum -c evidence/checkpoints/CP8E-MANIFEST.sha256
python3 -I research/mathematics/bqs_qsec_models_v6.py /tmp/bqs-v6.json /tmp/bqs-v6.md evidence/checkpoints research/mathematics
cmp /tmp/bqs-v6.json evidence/checkpoints/CP8D-A-R3-MATHEMATICAL-RESULTS.json
cmp /tmp/bqs-v6.md research/mathematics/MODEL-OUTPUT-V6.md
```

With the pinned Rust toolchain and dependencies available, run `cargo build --release --workspace --locked` and `cargo test --release --locked -p bqs-shield`. Native suite commands are recorded in [`docs/release/REPRODUCIBILITY-GUIDE.md`](docs/release/REPRODUCIBILITY-GUIDE.md). All commands are for research and synthetic fixtures only. The upstream Core source is pinned in repository evidence and is not included as a complete checkout. The `Cargo.lock` has 79 packages; `slh-dsa 0.1.0` is reported unaudited and relies on `signature 2.3.0-pre.4`. No dependency vulnerability database was consulted. The RC1 release-index scripts relied on Git history; the portable `*_v2.py` generators use a frozen provenance snapshot and the verified ledger [`docs/report/HISTORICAL-ARCHIVE-HASHES.sha256`](docs/report/HISTORICAL-ARCHIVE-HASHES.sha256), and were validated from an extracted archive without `.git`. CP8E build provenance is documented by recorded exit codes and binary hashes; Rust execution is supported by historical evidence. Chart sources: [`docs/report/generate_charts.py`](docs/report/generate_charts.py) (regeneration with a different matplotlib version produces visually equivalent but not byte-identical SVGs).

## 16. Future research and release constraints

1. Complete A1 QROM transfer proof for honest hidden commitments and dependent Merkle roots; bound complete authorization advantage.
2. Study quantum EUF-CMA, multi-user security and post-disclosure A2–A4; keep the strict QSEC-50 target.
3. Qualify a production entropy and key-lifecycle design; investigate message/chain-domain binding.
4. Complete experimental regtest-only L4 integration, including context/cache, actual UTXO and block validation, restart and reorg tests.
5. Investigate lower-overhead signatures and the original no-fork target independently.
6. Obtain independent cryptographic and implementation review before broader security or readiness claims.

The V0.1 research release makes the code, models and experimental results available for scrutiny. The next phase focuses on mathematical proof of the 128-bit objective across the authorization lifecycle, the separate current-consensus research track and full-node qualification. Independent review is planned before broader security claims. The research release is not intended for protecting real funds.

## 17. References

- [Fireblocks PQB](https://github.com/fireblocks-labs/pqb), pinned commit above; CP1–CP2 baseline evidence.
- [NIST FIPS 205, Stateless Hash-Based Digital Signature Standard](https://csrc.nist.gov/pubs/fips/205/final).
- [NIST FIPS 204, Module-Lattice-Based Digital Signature Standard](https://csrc.nist.gov/pubs/fips/204/final).
- [Hülsing and Kudinov, Recovering the Tight Security Proof of SPHINCS+ (2022/346)](https://eprint.iacr.org/2022/346).
- [A Tight Security Proof for SPHINCS+, Formally Verified (2024/910)](https://eprint.iacr.org/2024/910).
- [Breaking Category Five SPHINCS+ with SHA-256 (2022/1061)](https://eprint.iacr.org/2022/1061).
- [Chung, Fehr, Huang and Liao, On the Compressed-Oracle Technique (arXiv:2010.11658)](https://arxiv.org/abs/2010.11658).
- [Dubhashi and Ranjan, Balls and Bins: A Study in Negative Dependence](https://www.brics.dk/RS/96/25/).
- RC1 source evidence: [`docs/release/`](docs/release/), [`docs/audit/`](docs/audit/), [`research/mathematics/MODEL-OUTPUT-V5.md`](research/mathematics/MODEL-OUTPUT-V5.md), [`research/mathematics/MODEL-OUTPUT-V6.md`](research/mathematics/MODEL-OUTPUT-V6.md), [`evidence/checkpoints/`](evidence/checkpoints/).

**Publication note:** Based on the frozen RC1 source and historical evidence, not a fresh audit of the referenced external literature. No independent cryptographic audit has been performed. Publication status: [PUBLICATION-CLEARANCE-REPORT](docs/public/PUBLICATION-CLEARANCE-REPORT.md).

## Build, reproduce and contribute

Run from the repository root with the required Rust toolchain and locked dependencies already available. Use synthetic fixtures only.

```sh
# macOS
shasum -a 256 -c PUBLIC-RELEASE-MANIFEST.sha256
# Linux equivalent: sha256sum -c PUBLIC-RELEASE-MANIFEST.sha256
cargo build --release --workspace --locked --offline
cargo test --release --locked --offline -p bqs-shield
python3 -I research/mathematics/bqs_qsec_models_v6.py /tmp/v6.json /tmp/v6.md evidence/checkpoints research/mathematics
python3 -I scripts/release/build_evidence_index_v3.py . /tmp/idx.json /tmp/idx.md
python3 -I scripts/release/build_findings_register_v2.py . /tmp/reg.md /tmp/reg.json
```

- [Reproducibility guide and Native suite commands](docs/release/REPRODUCIBILITY-GUIDE.md)
- [Chart generation source](docs/report/generate_charts.py)
- [Roadmap](docs/ROADMAP.md) · [Changelog](docs/CHANGELOG.md)
- [Contribution guidelines](docs/CONTRIBUTING.md) · [Security policy](docs/SECURITY.md)
- [MIT license](LICENSE) · [Third-party notices](docs/THIRD_PARTY_NOTICES.md) · [Owner attestation](docs/public/OWNER-ATTESTATION-B2.md)
- [Claims errata](docs/public/CLAIMS-ERRATA-V0.1.md) · [Research limitations](docs/release/RESEARCH-LIMITATIONS.md) · [Findings overlay](docs/audit/FINDINGS-DISPOSITION-OVERLAY-V0.1.md)

Historical evidence and checkpoint manifests describe their original source snapshots. The current public manifest describes this documentation revision. The original release commit and any existing release tag are preserved.

## Support the research

Bitcoin Quantum Shield is an open-source research initiative by Cyberdyne Systems. If you find this work valuable and would like to support continued development, mathematical research, reproducibility and independent security review, voluntary contributions are welcome.

**BTC mainnet:** `bc1qrxegtdynmn2rnhnu24gqvljlsxn83h5jhhwkk9`
