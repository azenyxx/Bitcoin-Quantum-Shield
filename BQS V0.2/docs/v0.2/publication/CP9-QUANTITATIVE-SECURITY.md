# Bitcoin Quantum Shield V0.2 — Quantitative Security Research

**Cyberdyne Systems | CP9-Q1 and CP9-Q2-ASTRA | 9 December 2026**

**Architecture: KEEP-CONDITIONAL. Full-system status: QSEC128-NOT-ESTABLISHED.**

This publication preserves the accepted quantitative assessment and scoped independent audit alongside the [formal verification milestone](CP9-FORMAL-VERIFICATION.md). It does not promote a conditional result to a canonical security theorem.

## 1. Objective and conditional H320 envelope

The research objective is $\mathrm{QSEC}_{50}\ge128$, with $\mathrm{QSEC}_{50}=\log_2\inf\{Q:\mathrm{Adv}(Q)\ge1/2\}$. Establishing $\mathrm{Adv}(2^{128})<1/2$ is a sufficient condition under the monotone budget definition, not the only possible way to establish the objective.

The historical integrated candidate uses

$$\mathrm{Adv}_{H320}(Q)\le \varepsilon_{\rm domain}+\varepsilon_{\rm duplicate}+\varepsilon_{\rm collision}+\left(\sqrt{\varepsilon_{\rm ref}}+2Q'\sqrt{\pi_{\rm avg}}\right)^2,\qquad Q'=Q+34.$$

The V7 conservative numerical enclosure is $[5.9865457394298,5.9865457394299]\times10^{-7}$. Under the restricted A1-R hypotheses the candidate result remains

$$\mathrm{Adv}_{A1-R}(2^{128})\le6\times10^{-7}<1/2.$$

The earlier numerical qualification records 107/107 predicates and 50/50 stress scenarios. The historical conditional average entropy estimate is approximately 369.80 bits; it is not a pointwise or production seed-entropy guarantee. The QROM theorem, key-generation correspondence, indexing and duplicate assumptions remain to be qualified. Numerical consistency does not establish the underlying theorem.

## 2. Constructive signature proof margin

The historically evaluated expression is $12wq/2^{128}$ with $w=16$. At the formal argument $q=2^{128}$ it evaluates to 192, so the expression cannot certify a probability below one half. Its exact theorem instantiation and the mapping from $q$ to the canonical BQS budget remain open. A vacuous upper bound does not establish an attack or an upper limit on actual cryptographic security.

The independent audit's **V2** verdict means the specific candidate obstruction from CP9-Q1 is not established by the evidence. It neither proves nor disproves architectural feasibility. The scope and assumptions remain recorded in [the public quantitative inventory](../../../analysis/v0.2/cp9/quantitative/assessment.json) and [the audit verdict](../../../analysis/v0.2/cp9/quantitative/astra/feasibility-verdict.json).

| Experiment | Current status |
|---|---|
| Restricted A1-R | Conditional candidate |
| Canonical A1 | Open |
| A2 (post-disclosure) | Open |
| A3 (adaptive signing) | Open |
| A4 (multi-user / reuse) | Open |

Unknown terms are not treated as zero. The remaining dependencies include A-ENT/A-SEED-IND, T2-DUP, coverage, message/domain binding, signature security, simulation losses, multi-user lifting and authorization semantics. The [status overlay](../../../analysis/v0.2/cp9/evidence/status/OPEN-OBLIGATIONS.json) is not a canonical registry modification.

## 3. Reproduce the independent arithmetic audit

The original standalone C++20/GMP source and output are preserved under [quantitative/astra/calc](../../../analysis/v0.2/cp9/quantitative/astra/calc/). With an existing C++20 compiler and GMP headers/libraries:

```sh
python3 analysis/v0.2/cp9/tests/verify_release.py --numeric
```

The numerical verifier checks the historical expression and exact rational comparisons; it does not implement cryptographic operations. The publication assembly independently runs this calculation where GMP is available. The verifier compares parsed JSON against the recorded output. Compiler artifacts are temporary.

## 4. Scientific status and provenance

CP9-Q2 (original execution) is blocked/inconclusive without delivery. CP9-Q3 is partial/blocked without a delivered archive; its proposed C2 verdict remains provisional. The public subset does not reconstruct unavailable results, include internal working archives or claim that these checkpoints are complete. The [checkpoint status](../../../analysis/v0.2/cp9/evidence/status/CHECKPOINT-STATUS.json) records these distinctions.

Publication provenance: [source map](../../../analysis/v0.2/cp9/evidence/public-provenance.json) and [release manifest](../../manifests/PUBLIC-RELEASE-MANIFEST-V0.2-CP9.sha256). The new manifest covers only this added public release, not the entire repository. Prior published code and documentation are unchanged.

Reference standards and research: [NIST FIPS 205](https://csrc.nist.gov/pubs/fips/205/final), [ePrint 2022/346](https://eprint.iacr.org/2022/346), [ePrint 2024/910](https://eprint.iacr.org/2024/910), [ePrint 2026/632](https://eprint.iacr.org/2026/632). These are research dependencies, not a claim that all underlying theorem chains are qualified. The 2026/632 primary-text access limitation is unresolved.

**The 128-bit objective remains unchanged. No production deployment or complete quantum-security qualification is claimed.**
