# Bitcoin Quantum Shield V0.2

## Research Reproducibility & Qualification Criteria

**Cyberdyne Systems | December 15, 2026**

### 1. Research Objective

The BQS V0.2 research program continues to prioritize reproducible mathematical evidence, compact Bitcoin-compatible authorization and explicit security qualification.

The quantitative research objectives remain:

$$
\mathrm{QSEC}_{50} \geq 128,
\qquad
\mathrm{Adv}_{A2}(2^{128}) < \frac{1}{2}.
$$

Both criteria must be evaluated under the same controlling security experiment and resource model.

### 2. Reproducibility Framework

The existing research baseline is organized around complementary forms of evidence:

| Evidence layer | Qualification purpose |
| --- | --- |
| Mathematical analysis | Explicit assumptions, bounds and resource accounting |
| Native Rust modules | Reproducible numerical calculations |
| C++ reference calculations | Independent arithmetic comparison |
| Lean 4 formalization | Precisely stated propositions and tracked proof status |
| Deterministic fixtures | Repeatable implementation correspondence checks |

Numerical agreement, formal proof status and cryptographic security qualification are assessed separately. A conditional bound retains its assumptions throughout the evidence chain.

### 3. Qualification Methodology

Subsequent evaluations should preserve the security experiment, parameter definitions, resource units and validity conditions associated with each result. Unresolved terms in a security reduction remain explicit obligations.

Transaction efficiency is assessed using complete serialized data and consistent Bitcoin transaction accounting, rather than comparing isolated cryptographic objects as if they were complete transactions.

### 4. Continuing Research

- Quantitative security reductions and resource correspondence.
- Native mathematical reproducibility and formal assurance.
- Complete witness and transaction-cost accounting.
- Explicit qualification requirements for Bitcoin-compatible authorization.

This documentation update preserves the existing V0.2 implementation and research objectives. It introduces no new cryptographic result or consensus change.

---

**Cyberdyne Systems**

Bitcoin Quantum Shield — Research & Engineering
