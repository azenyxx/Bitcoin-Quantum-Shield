# BITCOIN QUANTUM SHIELD — V0.4

**CYBERDYNE SYSTEMS**

## Fundamental Cryptographic Research

BQS V0.4 advances the development of compact
post-quantum authorization mechanisms for Bitcoin.

## Engineering Reference

| Parameter | BQS c2 |
|---|---:|
| Witness size | 3,069 bytes |
| Transaction weight | 3,479 WU |
| Virtual size | 870 vB |
| Quantum security objective | 128 bits |

## Research Program

- [Fundamental feasibility](research/RESEARCH-001.md)
- [Canonical specification](research/RESEARCH-002.md)

## Development Roadmap

1. Canonical specification refinement
2. Independent scientific assessment
3. Cryptographic security qualification
4. Architecture selection
5. Witness compactness research
6. Formal verification in Lean 4
7. Rust and C++20 engineering
8. Bitcoin compatibility qualification

Previous BQS versions remain preserved
as independent engineering baselines.

<!-- BQS-V04-ASSURANCE-UPDATE-START -->

---

## Current Research & Engineering Status

**Last updated:** December 24, 2026  
**Organization:** Cyberdyne Systems  
**Program:** Bitcoin Quantum Shield V0.4  
**Status:** Active Research & Rust Engineering

BQS V0.4 advances the experimental c2 architecture
toward canonical cryptographic qualification,
formal lifecycle assurance and further witness
compactness.

The current development program combines mathematical
research, controlled specification development,
native Rust engineering and independent scientific
verification.

## 1. Research Objectives

The principal quantum-security objective is:

$$
\mathrm{QSEC}_{50} \geq 128
$$

with the corresponding target:

$$
\mathrm{Adv}_{A_2}(2^{128}) < \frac{1}{2}
$$

These inequalities represent research objectives,
not established security guarantees.

Additional engineering objectives include:

- Stateless lifecycle assurance.
- Compact serialized witness representation.
- Reproducible Rust and C++20 implementations.
- Lean 4 formal verification.
- Bitcoin transaction-format compatibility.
- Reduced transaction weight at equivalent
  cryptographic security.

## 2. Frozen Engineering Reference

<div align="center">

| Engineering metric | Current reference |
|:---|---:|
| Serialized witness | 3,069 B |
| Transaction size | 3,173 B |
| Transaction weight | 3,479 WU |
| Virtual transaction size | 870 vB |
| Witness reduction vs. V0.2 reference | 90.14% |
| Rust median verification latency | 6.687 ms |
| C++20 median verification latency | 10.786 ms |
| Archived performance measurements | 8,100 |
| Cross-language conformance fixtures | 40/40 |
| Lean 4 structural claims | 9/15 |
| Bitcoin Core transaction decoding | 3/3 |
| Canonical assurance obligations | 11 OPEN |

</div>

These measurements describe the frozen experimental
reference and its documented validation scope.
They do not establish production readiness,
consensus enforcement or canonical quantum security.

## 3. Witness Compactness

The reduction relative to the V0.2 reference is:

$$
R_W =
1-\frac{3069}{31141}
\approx 90.14\%
$$

For the fixed reference transaction structure:

$$
W_{\mathrm{tx}}(s)=410+s
$$

$$
V_{\mathrm{tx}}(s)=
\left\lceil\frac{410+s}{4}\right\rceil
$$

where $s$ is the serialized witness size in bytes.

<div align="center">

| Witness size | Weight | Virtual size | Status |
|---:|---:|---:|:---|
| 3,069 B | 3,479 WU | 870 vB | Experimental reference |
| 2,560 B | 2,970 WU | 743 vB | Research scenario |
| 2,048 B | 2,458 WU | 615 vB | Optimization target |
| 1,536 B | 1,946 WU | 487 vB | Research scenario |
| 1,024 B | 1,434 WU | 359 vB | Long-term target |

</div>

The smaller witness profiles are arithmetic scenarios,
not implemented or cryptographically qualified
constructions.

## 4. Scientific Qualification

<div align="center">

| Checkpoint | Verdict | Status |
|:---|:---:|:---|
| RESEARCH-001 | CF2 | Completed |
| RESEARCH-002 | CS2 | Completed |
| SCIENTIFIC-REVIEW-001 | SR2 | Completed |
| RESEARCH-003 | CR2 | Completed |
| ASSURANCE-001 | Pending | In progress |

</div>

The latest canonical reconciliation checkpoint
addresses nine independent scientific findings,
preserves all eleven assurance obligations and
identifies the remaining specification requirements.

The canonical security qualification remains open.

The previously investigated 8,580-byte compactness
result is construction-specific. Its applicability
to c2 has not been established.

## 5. Cryptographic Assurance

The current structural research framework separates
the relevant conditional assurance contributions:

```math
\mathrm{Adv}_{A_2}(Q) \leq B_{\mathrm{OPEN}}(Q) + \varepsilon_{\mathrm{SIG}}^{\ast}(Q) + B_{\mathrm{MSG}}^{\ast}(Q) + \delta_{\mathrm{SIM}}^{\ast}(Q)
```

This expression is a structural research framework,
not a completed numerical security bound.

The remaining canonical definitions, proof obligations
and implementation correspondence must be established
before a system-level security claim can be made.

## 6. Native Rust Engineering

BQS V0.4 has entered scoped Rust engineering
alongside controlled scientific specification
development.

The initial engineering scope includes:

- Typed specification records.
- Structured scientific evidence representation.
- Assurance obligation validation.
- Documentary dependency graph verification.
- Deterministic synthetic conformance tests.
- Preservation of the frozen c2 reference.

The ASSURANCE-001 implementation is currently
in progress. Build and test results will be
published after verification.

## 7. Development Roadmap

<div align="center">

| Stage | Development objective | Status |
|:---|:---|:---|
| 01 | Fundamental feasibility | Completed |
| 02 | Canonical specification research | Completed |
| 03 | Independent scientific review | Completed |
| 04 | Canonical reconciliation | Completed |
| 05 | Specification and Rust foundation | In progress |
| 06 | Mathematical qualification | Pending |
| 07 | Architecture and witness optimization | Pending |
| 08 | Native Rust and C++20 engineering | Pending |
| 09 | Lean 4 formal assurance | Pending |
| 10 | Bitcoin compatibility validation | Pending |
| 11 | Independent final technical audit | Pending |

</div>

Progression between stages remains subject to
explicit scientific and engineering acceptance gates.

## 8. Research & Development

Bitcoin Quantum Shield is an open-source research
initiative by Cyberdyne Systems.

- Website: https://cyberdynesystem.cc/
- Cryptography: https://cyberdynesystem.cc/cryptography/
- Repository: https://github.com/azenyxx/Bitcoin-Quantum-Shield

The project welcomes scientific collaboration,
independent mathematical review and reproducibility
research.

### Support the Research

**BTC mainnet:**

`bc1qrxegtdynmn2rnhnu24gqvljlsxn83h5jhhwkk9`

Voluntary contributions support continued mathematical
research, software engineering and independent review.

<!-- BQS-V04-ASSURANCE-UPDATE-END -->
