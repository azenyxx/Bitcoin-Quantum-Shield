# Bitcoin Quantum Shield (BQS) — V0.3

**Cyberdyne Systems**

### Post-Quantum Bitcoin Protection — 128-bit Quantum Security Research

Bitcoin Quantum Shield (BQS) develops compact post-quantum authorization for Bitcoin, targeting **128-bit quantum-query security** under the canonical A2 experiment and practical Bitcoin transaction weight. V0.3 introduces the c2 reference profile, a multi-language implementation baseline and machine-checked structural results.

The central engineering achievement is a **3,069-byte serialized witness**, a reduction of **90.14%** from the previous 31,141-byte reference. A complete reference transaction occupies **3,173 bytes, 3,479 weight units and 870 virtual bytes**. In raw byte count, the V0.3 witness is **46.88% smaller** than the original 5,777-byte SHRINCS stateless signature. The two quantities have different security and serialization scopes.

### The 128-bit security criterion

The canonical A2 research objective is defined at the quantum-query budget

<!-- LaTeX: Q_{\mathrm{target}}=2^{128},\qquad \mathrm{Adv}_{A2}(2^{128})\lt\frac{1}{2}. -->
<p align="center"><img src="readme-assets/v0.3-r3/eq-01.svg" alt="Q_{\mathrm{target}}=2^{128},\qquad \mathrm{Adv}_{A2}(2^{128})\lt\frac{1}{2}." width="640"></p>

This is the explicit qualification target for the new construction, rather than a certified security level. V0.3 combines quantitative research, exact size accounting, C++20/Rust conformance, Lean 4 structural verification and Bitcoin Core format compatibility. The compactness result is established for the recorded reference fixtures; the canonical proof program continues.

**Current development milestone: V0.3 / ENGINEERING-020 — cumulative research and engineering freeze**

C++20 / Rust / Lean 4.37.0 / Python · [Source scope](BQS%20V0.3/docs/SOURCE-SCOPE.md) · [Mathematical results](#3-mathematical-and-formal-results) · [Independent review](BQS%20V0.3/docs/RELEASE-REVIEW.md) · [Build and reproduce](#21-build-reproduce-and-contribute) · [Support](#22-support-the-research)

## 1. Research highlights

V0.3 brings compact serialization, cross-language implementation and independently reviewed engineering records into one research baseline.

<div align="center">
<table align="center">
<thead>
<tr><th align="center">Research metric</th><th align="center">Recorded result</th><th align="center">Evidence scope</th></tr>
</thead>
<tbody>
<tr><td align="center">Quantum-query objective</td><td align="center"><strong>128 bits</strong></td><td align="center">Canonical A2 criterion</td></tr>
<tr><td align="center">Serialized reference witness</td><td align="center"><strong>3,069 B</strong></td><td align="center">Three positive synthetic references</td></tr>
<tr><td align="center">Reference transaction</td><td align="center">3,173 B / 3,479 WU / 870 vB</td><td align="center">Single-input reference shape</td></tr>
<tr><td align="center">Witness reduction</td><td align="center">90.14%</td><td align="center">Against V0.2 reference</td></tr>
<tr><td align="center">Size ceiling margin</td><td align="center">2,707 B</td><td align="center">Against 5,776 B objective</td></tr>
<tr><td align="center">Cross-language conformance</td><td align="center">40/40</td><td align="center">C++20 and Rust records</td></tr>
<tr><td align="center">Rust verification median</td><td align="center">6.687 ms</td><td align="center">2,700 observed samples</td></tr>
<tr><td align="center">C++20 verification median</td><td align="center">10.786 ms</td><td align="center">OpenSSL 3.5.10 diagnostic configuration</td></tr>
<tr><td align="center">Structural theorem evidence</td><td align="center">9/15</td><td align="center">Eight archived; one owner-reported axiom result</td></tr>
<tr><td align="center">Bitcoin Core decoding</td><td align="center">3/3 PASS</td><td align="center">Offline format check</td></tr>
</tbody>
</table>
</div>

<p align="center"><img src="readme-assets/v0.3-r3/fig-01-compactness.svg" alt="Reference witness size evolution" width="820"></p>

<p align="center"><em>Figure 1. V0.3 compactness progression against the prior reference constructions; not a comparison of equal-security systems.</em></p>

The reduction is exact for these two reference sizes:

<!-- LaTeX: \frac{31141-3069}{31141}\times100\approx90.14\%\quad\mathrm{(rounded)}. -->
<p align="center"><img src="readme-assets/v0.3-r3/eq-02.svg" alt="\frac{31141-3069}{31141}\times100\approx90.14\%\quad\mathrm{(rounded)}." width="640"></p>

## 2. V0.3 research milestone

ENGINEERING-001 through ENGINEERING-020 establish the cumulative V0.3 research record. The public source selection is accompanied by provenance, a claim-to-evidence map and a unified obligation register. The private archive remains the controlling research baseline.

<div align="center">
<table align="center">
<thead>
<tr><th align="center">Workstream</th><th align="center">Recorded milestone</th><th align="center">Disposition</th></tr>
</thead>
<tbody>
<tr><td align="center">Native C++20 / Rust</td><td align="center">Public-data components and fixture conformance</td><td align="center">Scoped engineering results</td></tr>
<tr><td align="center">Lifecycle and integration</td><td align="center">Abstract state models and bounded tests</td><td align="center">Structural evidence</td></tr>
<tr><td align="center">Quantitative assurance</td><td align="center">Exact size and arithmetic results</td><td align="center">QQ2</td></tr>
<tr><td align="center">Lean 4</td><td align="center">Nine primary theorem results</td><td align="center">FC2</td></tr>
<tr><td align="center">Bitcoin Core</td><td align="center">Three successful offline decodes</td><td align="center">BC2</td></tr>
<tr><td align="center">Cumulative freeze</td><td align="center">20 checkpoints; 37 original archives</td><td align="center">FQ2</td></tr>
<tr><td align="center">Independent review</td><td align="center">Integrity and scientific claim consistency</td><td align="center">FR2</td></tr>
</tbody>
</table>
</div>

## 3. Mathematical and formal results

### 3.1. Canonical quantum-query objective

Let Q denote the total number of oracle queries under the canonical A2 definition, and let the advantage function describe the probability of success in that experiment. The 50% security exponent is

<!-- LaTeX: \mathrm{QSEC}_{50}=\log_2\inf\{Q:\mathrm{Adv}_{A2}(Q)\geq\frac{1}{2}\}. -->
<p align="center"><img src="readme-assets/v0.3-r3/eq-03.svg" alt="\mathrm{QSEC}_{50}=\log_2\inf\{Q:\mathrm{Adv}_{A2}(Q)\geq\frac{1}{2}\}." width="640"></p>

By monotonicity in the query budget, the following implication expresses the research criterion:

<!-- LaTeX: \mathrm{Adv}_{A2}(2^{128})\lt\frac{1}{2}\quad\Rightarrow\quad\mathrm{QSEC}_{50}\geq128. -->
<p align="center"><img src="readme-assets/v0.3-r3/eq-04.svg" alt="\mathrm{Adv}_{A2}(2^{128})\lt\frac{1}{2}\quad\Rightarrow\quad\mathrm{QSEC}_{50}\geq128." width="640"></p>

The metric is quantum queries, not elapsed time, gate count or physical resources. The implication is definitional; satisfying its premise requires a quantitative bound for the actual canonical construction.

### 3.2. Exact arithmetic — ENGINEERING-017

The recorded c2 combinatorial domain has a 518-bit integer cardinality, with logarithm 517.5987. The fixed-width rank range is contained in that domain:

<!-- LaTeX: \log_2|D|\approx517.5987,\qquad 2^{512}\lt|D|. -->
<p align="center"><img src="readme-assets/v0.3-r3/eq-05.svg" alt="\log_2|D|\approx517.5987,\qquad 2^{512}\lt|D|." width="640"></p>

The ratio between the fixed-width rank range and the full combinatorial domain is approximately:

<!-- LaTeX: \frac{2^{512}}{|D|}\approx2^{-5.5987}. -->
<p align="center"><img src="readme-assets/v0.3-r3/eq-06.svg" alt="\frac{2^{512}}{|D|}\approx2^{-5.5987}." width="640"></p>

The resulting 512-bit rank-range fraction is an arithmetic property of the representation, not an entropy or quantum-security estimate. Exact counting and independent arithmetic agreement are recorded in the quantitative assurance report. A separate construction-level analysis must connect these properties to the canonical probability model.

### 3.3. Common-experiment composition

A sufficient composition criterion uses upper bounds for events in the same probability model. If each contribution is justified under the common canonical experiment, the union-bound framework gives

<!-- LaTeX: \Pr\left(\bigcup_j E_j\right)\leq\sum_j\Pr(E_j). -->
<p align="center"><img src="readme-assets/v0.3-r3/eq-07.svg" alt="\Pr\left(\bigcup_j E_j\right)\leq\sum_j\Pr(E_j)." width="640"></p>

No constituent numerical canonical bound for c2 is asserted here. The complete numerical qualification depends on concrete specification, history correspondence, event coverage and implementation correspondence. The implementation-deviation contribution remains unknown: neither a zero value nor strict positivity is justified.

<p align="center"><img src="readme-assets/v0.3-r3/fig-02-a2.svg" alt="fig 02 a2" width="820"></p>

<p align="center"><em>Figure 2. V0.3 canonical assurance dependencies. The diagram represents research obligations, not a completed reduction.</em></p>

### 3.4. Mathematical evidence classification

The quantitative assessment (QQ2) distinguishes exact arithmetic, conditional implications, assumptions and system-level objectives. The measured reference witness satisfies the numeric size criterion; stateless security remains a distinct qualification requirement.

<div align="center">
<table align="center">
<thead>
<tr><th align="center">Result</th><th align="center">Classification</th></tr>
</thead>
<tbody>
<tr><td align="center">Domain logarithm 517.5987</td><td align="center">Exact-count-derived arithmetic</td></tr>
<tr><td align="center">3,069 B reference witness</td><td align="center">Verified size arithmetic</td></tr>
<tr><td align="center">2,707 B margin</td><td align="center">Verified size arithmetic</td></tr>
<tr><td align="center">Canonical 128-bit criterion</td><td align="center">Research objective</td></tr>
<tr><td align="center">Complete stateless guarantee</td><td align="center">Open qualification</td></tr>
</tbody>
</table>
</div>

## 4. Abstract

V0.3 focuses on the compact c2 representation, public verification consistency, abstract lifecycle semantics and quantitative engineering reproducibility. The research record contains three reference transactions, 40 conformance records, 8,100 verification timing observations and partial machine-checked structural assurance. The resulting engineering freeze provides a concrete basis for continued canonical proof development and further reduction of transaction weight.

## 5. Research objectives and evidence convention

The two controlling engineering and scientific targets are distinct:

<!-- LaTeX: \mathrm{QSEC}_{50}\geq128,\qquad S_{\mathrm{stateless}}\leq5776\ \mathrm{bytes}. -->
<p align="center"><img src="readme-assets/v0.3-r3/eq-08.svg" alt="\mathrm{QSEC}_{50}\geq128,\qquad S_{\mathrm{stateless}}\leq5776\ \mathrm{bytes}." width="640"></p>

For the reference witness alone,

<!-- LaTeX: 5776-3069=2707\ \mathrm{bytes}. -->
<p align="center"><img src="readme-assets/v0.3-r3/eq-09.svg" alt="5776-3069=2707\ \mathrm{bytes}." width="640"></p>

The numeric margin is established for the reference format. The research objective additionally requires a complete stateless witness guarantee under the appropriate security experiment. Evidence is classified as exact arithmetic, archived measurement, structural theorem, local format check or research objective; none substitutes for another.

## 6. Canonical model and qualification scope

The canonical A2 program specifies a query-only setting with a bounded target population and an explicitly defined authorization experiment. Oracle assumptions, setup identity, history correspondence and complete event accounting require consistent treatment in the same game. C2-INST and LC-A2-MAP are the controlling specification and correspondence obligations. The [unified register](BQS%20V0.3/docs/UNIFIED-OBLIGATIONS.json) preserves the eight AUD2 requirements and the implementation-deviation term.

The system-level quantum-security status is open. No concrete security exponent is inferred from digest width, domain cardinality, benchmark throughput or machine-checked structural theorem counts.

## 7. Compactness research and design evolution

The current c2 profile is the compactness baseline selected for V0.3 engineering. Its 3,069-byte reference witness also improves on the 24,793-byte Forest-80 reference considered during the V0.3 research program. That reduction is approximately 87.62%. These alternatives are different constructions; size comparisons preserve their original evidence scope.

The longer-term objective is compact stateless authorization with an independently justified canonical security bound and a practical verification budget.

## 8. V0.3 architecture

The research architecture separates mathematical qualification, source components and Bitcoin format accounting. C++20 and Rust supply public-data components; Lean 4 supplies abstract structural statements. Public verification evidence and lifecycle evidence remain distinct from the canonical cryptographic assurance program.

<p align="center"><img src="readme-assets/v0.3-r3/fig-03-architecture.svg" alt="V0.3 research component relationships" width="820"></p>

<p align="center"><em>Figure 3. V0.3 engineering layers and their corresponding qualification scopes.</em></p>

## 9. Reference witness and transaction accounting

The reference transaction contains 102 stripped bytes, two marker/flag bytes and 3,069 bytes of serialized witness. The witness item itself occupies 3,065 bytes. The four remaining bytes are serialization overhead. For the recorded reference shape:

<!-- LaTeX: S_{\mathrm{total}}=102+2+3069=3173\ \mathrm{B}. -->
<p align="center"><img src="readme-assets/v0.3-r3/eq-10.svg" alt="S_{\mathrm{total}}=102+2+3069=3173\ \mathrm{B}." width="640"></p>

<!-- LaTeX: W=3S_{\mathrm{stripped}}+S_{\mathrm{total}}=3479\ \mathrm{WU}. -->
<p align="center"><img src="readme-assets/v0.3-r3/eq-11.svg" alt="W=3S_{\mathrm{stripped}}+S_{\mathrm{total}}=3479\ \mathrm{WU}." width="640"></p>

<!-- LaTeX: v=\left\lceil\frac{3479}{4}\right\rceil=870\ \mathrm{vB}. -->
<p align="center"><img src="readme-assets/v0.3-r3/eq-12.svg" alt="v=\left\lceil\frac{3479}{4}\right\rceil=870\ \mathrm{vB}." width="640"></p>

<p align="center"><img src="readme-assets/v0.3-r3/fig-04-transaction.svg" alt="fig 04 transaction" width="820"></p>

<p align="center"><em>Figure 4. Exact accounting decomposition of the V0.3 reference transaction; not a consensus authorization diagram.</em></p>

### 9.1. Bitcoin Core format compatibility


The local ENG-019 evidence records successful offline decoding of three synthetic transactions using Bitcoin Core v32.1.0 on Intel macOS 15.0.1. The recorded results match the expected transaction identifiers, accounting values and output classification.

<div align="center">
<table align="center">
<thead>
<tr><th align="center">Verification</th><th align="center">Recorded result</th></tr>
</thead>
<tbody>
<tr><td align="center">Bitcoin Core</td><td align="center">v32.1.0</td></tr>
<tr><td align="center">Platform</td><td align="center">macOS 15.0.1 / x86_64</td></tr>
<tr><td align="center">SHA256SUMS</td><td align="center">PASS</td></tr>
<tr><td align="center">Offline decoding</td><td align="center">3/3 PASS</td></tr>
<tr><td align="center">Comparison mismatches</td><td align="center">0</td></tr>
<tr><td align="center">Decode errors</td><td align="center">0</td></tr>
<tr><td align="center">Output type</td><td align="center">witness_unknown</td></tr>
<tr><td align="center">Signed manifest verification</td><td align="center">Pending; GPG unavailable</td></tr>
</tbody>
</table>
</div>

The BC2 disposition distinguishes format decoding from consensus enforcement. Standard Bitcoin Core does not enforce the c2 authorization rule for these version-3 outputs. The reference fixtures are for research only; do not fund such outputs. No node-level V0.3 regtest result is claimed.


## 10. Verification performance

ENGINEERING-014 records three implementation configurations on a shared two-vCPU virtual machine. Each configuration has three repetitions and 2,700 recorded timing observations, yielding 8,100 observations overall. The Rust median is 6.687 ms; C++ with the diagnostic OpenSSL 3.5.10 provider records 10.786 ms.

<div align="center">
<table align="center">
<thead>
<tr><th align="center">Implementation</th><th align="center">Median (ms)</th><th align="center">P90 (ms)</th><th align="center">P99 (ms)</th><th align="center">Observed maximum (ms)</th></tr>
</thead>
<tbody>
<tr><td align="center">Rust / sha2 0.10.9</td><td align="center">6.687</td><td align="center">6.848</td><td align="center">10.967</td><td align="center">14.231</td></tr>
<tr><td align="center">C++20 / OpenSSL 3.5.10</td><td align="center">10.786</td><td align="center">11.326</td><td align="center">15.242</td><td align="center">17.014</td></tr>
<tr><td align="center">C++20 / OpenSSL 3.0.13</td><td align="center">12.727</td><td align="center">13.447</td><td align="center">16.965</td><td align="center">21.150</td></tr>
</tbody>
</table>
</div>

<p align="center"><img src="readme-assets/v0.3-r3/fig-05-latency.svg" alt="Measured verification medians" width="820"></p>

<p align="center"><em>Figure 5. P10–P90 intervals, medians (circles) and P99 (diamonds); 2,700 observations per configuration.</em></p>

The median ratio between the diagnostic C++ 3.5.10 and Rust configurations is

<!-- LaTeX: \frac{10.786}{6.687}\approx1.61. -->
<p align="center"><img src="readme-assets/v0.3-r3/eq-13.svg" alt="\frac{10.786}{6.687}\approx1.61." width="640"></p>

This is a comparison of the recorded configurations, not an inherent language-performance factor or a worst-case validation bound. A per-block budget and reference-hardware qualification remain separate research tasks.

## 11. Abstract lifecycle model and integration

The V0.3 lifecycle campaign develops a finite structural transition model, a journal abstraction and recovery semantics relative to an abstract reference state. ENGINEERING-009 integrates public verification and lifecycle metadata at the model boundary. The recorded lifecycle suite passes 16/16 tests and the integration suite passes 8/8 tests.

These are structural checks over synthetic data. Authentication, physical durability, independent owner authorization and canonical history correspondence require additional assurance.

<p align="center"><img src="readme-assets/v0.3-r3/fig-06-lifecycle.svg" alt="fig 06 lifecycle" width="820"></p>

<p align="center"><em>Figure 6. V0.3 abstract lifecycle evidence boundary; the external authority is a separate research requirement.</em></p>

## 12. Lean 4 formal verification

The current primary statement set contains 15 obligations. Eight have archived axiom reports. The corrected Replay module supports one additional theorem, `S1_replayHead_holds`; its axiom list is recorded in the owner's terminal transcript: `propext`, `Classical.choice`, `Quot.sound`.

<!-- LaTeX: \frac{8+1}{15}=0.60. -->
<p align="center"><img src="readme-assets/v0.3-r3/eq-14.svg" alt="\frac{8+1}{15}=0.60." width="640"></p>

This is the fraction of the primary structural statement set supported by machine-check evidence, not a percentage of total cryptographic correctness.

<div align="center">
<table align="center">
<thead>
<tr><th align="center">Primary statement group</th><th align="center">Count</th><th align="center">Evidence</th></tr>
</thead>
<tbody>
<tr><td align="center">Base theorems</td><td align="center">8</td><td align="center">Archived build and axiom reports</td></tr>
<tr><td align="center">Replay theorem S1</td><td align="center">1</td><td align="center">Compiled; owner-reported axiom list</td></tr>
<tr><td align="center">Frame / WF candidates</td><td align="center">6</td><td align="center">Open; combined build incomplete</td></tr>
</tbody>
</table>
</div>

<p align="center"><img src="readme-assets/v0.3-r3/fig-07-formal.svg" alt="fig 07 formal" width="820"></p>

<p align="center"><em>Figure 7. Distribution of the V0.3 primary statement evidence, preserving the different provenance of the ninth result.</em></p>

The full candidate project retains the unresolved Frame and WF modules. Lean Nat and Rust u64 correspondence is a separate obligation. See the [formal qualification record](BQS%20V0.3/docs/FORMAL-STATUS.md).

## 13. Source components and correspondence

The public tree preserves selected C++20 headers, four Rust components and Lean 4 sources with documented provenance. The C++ headers are source extracts, rather than a complete standalone build target; the Rust and Lean trees retain their original configuration and proof status.

<div align="center">
<table align="center">
<thead>
<tr><th align="center">Component</th><th align="center">Scope</th><th align="center">Public path</th></tr>
</thead>
<tbody>
<tr><td align="center">C++20</td><td align="center">Public-data codec, frame and hash headers</td><td align="center"><a href="BQS%20V0.3/cpp/">cpp/</a></td></tr>
<tr><td align="center">Rust c2</td><td align="center">Public verification and fixture checks</td><td align="center"><a href="BQS%20V0.3/rust/bqs-c2-exp1/">bqs-c2-exp1/</a></td></tr>
<tr><td align="center">Rust lifecycle</td><td align="center">Abstract state and journal model</td><td align="center"><a href="BQS%20V0.3/rust/bqs-c2-lifecycle/">bqs-c2-lifecycle/</a></td></tr>
<tr><td align="center">Rust integration</td><td align="center">Component correspondence</td><td align="center"><a href="BQS%20V0.3/rust/bqs-c2-integration/">bqs-c2-integration/</a></td></tr>
<tr><td align="center">Rust accounting</td><td align="center">Checked size arithmetic</td><td align="center"><a href="BQS%20V0.3/rust/bqs-c2-accounting/">bqs-c2-accounting/</a></td></tr>
<tr><td align="center">Lean 4</td><td align="center">Structural theorem source</td><td align="center"><a href="BQS%20V0.3/lean/">lean/</a></td></tr>
</tbody>
</table>
</div>

## 14. Conformance and structural evidence

The C++20 and Rust historical checks agree on all 40 synthetic conformance records, including three positive witness references. The lifecycle, integration and accounting suites are distinct test scopes; their counts must not be added to the fixture count as though they represented one security experiment.

<div align="center">
<table align="center">
<thead>
<tr><th align="center">Evidence group</th><th align="center">Recorded result</th><th align="center">Qualification</th></tr>
</thead>
<tbody>
<tr><td align="center">Cross-language fixture records</td><td align="center">40/40</td><td align="center">Scoped record agreement</td></tr>
<tr><td align="center">Rust public verification suite</td><td align="center">11/11</td><td align="center">Historical debug/release results</td></tr>
<tr><td align="center">Rust lifecycle suite</td><td align="center">16/16</td><td align="center">Abstract structural model</td></tr>
<tr><td align="center">Rust integration suite</td><td align="center">8/8</td><td align="center">Component model boundary</td></tr>
<tr><td align="center">Rust accounting suite</td><td align="center">13/13</td><td align="center">Size arithmetic</td></tr>
<tr><td align="center">Bitcoin Core offline decoding</td><td align="center">3/3</td><td align="center">Reference format</td></tr>
</tbody>
</table>
</div>

<p align="center"><img src="readme-assets/v0.3-r3/fig-08-conformance.svg" alt="V0.3 conformance and structural checks" width="820"></p>

<p align="center"><em>Figure 8. Recorded engineering checks by scope; counts are not additive and do not measure security.</em></p>

## 15. Compactness comparison with SHRINCS

V0.3 surpasses the original SHRINCS reference in **raw byte compactness**: the entire recorded BQS witness occupies 3,069 bytes, compared with the original SHRINCS stateless signature of 5,777 bytes. A later SHRINCS ring research proposal records a 3,429-byte signature.

<div align="center">
<table align="center">
<thead>
<tr><th align="center">Construction / quantity</th><th align="center">Bytes</th><th align="center">BQS size difference</th></tr>
</thead>
<tbody>
<tr><td align="center">Original SHRINCS stateless signature</td><td align="center">5,777</td><td align="center">2,708 B smaller (46.88%)</td></tr>
<tr><td align="center">SHRINCS ring proposal signature</td><td align="center">3,429</td><td align="center">360 B smaller (10.50%)</td></tr>
<tr><td align="center">BQS V0.3 serialized reference witness</td><td align="center"><strong>3,069</strong></td><td align="center">Reference</td></tr>
</tbody>
</table>
</div>

<!-- LaTeX: \frac{5777-3069}{5777}\times100\approx46.88\%. -->
<p align="center"><img src="readme-assets/v0.3-r3/eq-15.svg" alt="\frac{5777-3069}{5777}\times100\approx46.88\%." width="640"></p>

<!-- LaTeX: \frac{3429-3069}{3429}\times100\approx10.50\%. -->
<p align="center"><img src="readme-assets/v0.3-r3/eq-16.svg" alt="\frac{3429-3069}{3429}\times100\approx10.50\%." width="640"></p>

<p align="center"><img src="readme-assets/v0.3-r3/fig-09-shrincs.svg" alt="BQS and published SHRINCS size references" width="820"></p>

<p align="center"><em>Figure 9. Published signature sizes and the BQS serialized reference witness. These are distinct quantities and assurance models.</em></p>

SHRINCS provides an important compact post-quantum signature research reference. The BQS numerical advantage is a byte-count comparison, not an equal-security, statelessness or normalized-fee comparison. Future work targets further reductions in witness size and weight alongside canonical security qualification, with the aim of establishing a security-comparable result.

## 16. Transaction economics and validation budget

For the 870 vB reference transaction, the illustrative fee at a rate r measured in satoshis per virtual byte is

<!-- LaTeX: F(r)=870r\ \mathrm{sat}. -->
<p align="center"><img src="readme-assets/v0.3-r3/eq-17.svg" alt="F(r)=870r\ \mathrm{sat}." width="640"></p>

<div align="center">
<table align="center">
<thead>
<tr><th align="center">Fee rate (sat/vB)</th><th align="center">Reference fee (sat)</th></tr>
</thead>
<tbody>
<tr><td align="center">1</td><td align="center">870</td></tr>
<tr><td align="center">5</td><td align="center">4,350</td></tr>
<tr><td align="center">10</td><td align="center">8,700</td></tr>
<tr><td align="center">25</td><td align="center">21,750</td></tr>
<tr><td align="center">50</td><td align="center">43,500</td></tr>
<tr><td align="center">100</td><td align="center">87,000</td></tr>
</tbody>
</table>
</div>

<p align="center"><img src="readme-assets/v0.3-r3/fig-10-fees.svg" alt="Reference transaction fee arithmetic" width="820"></p>

<p align="center"><em>Figure 10. Linear reference fee arithmetic, not a network fee forecast or a security-equivalent SHRINCS cost comparison.</em></p>

A comparative fee claim requires the same transaction shape, complete witness accounting and a comparable security model. Verification cost also requires an independently justified block-level budget, rather than extrapolation from isolated median timings.

## 17. Verification latency distribution and repeatability

### 17.1. Empirical cumulative distribution

The 8,100 archived measurements support a distribution-level comparison, rather than only a comparison of median values. For each configuration, let tᵢ be its recorded verification latency and n = 2,700.

<!-- LaTeX: F_n(t)=\frac{1}{n}\sum_{i=1}^{n}\mathbf{1}_{\{t_i\leq t\}}. -->
<p align="center"><img src="readme-assets/v0.3-r3/eq-18.svg" alt="F_n(t)=\frac{1}{n}\sum_{i=1}^{n}\mathbf{1}_{\{t_i\leq t\}}." width="640"></p>

<p align="center"><img src="readme-assets/v0.3-r3/fig-11-ecdf.svg" alt="Empirical cumulative distributions of verification latency" width="820"></p>

<p align="center"><em>Figure 11. Empirical cumulative distributions calculated from the nine ENG-014 CSV files. No new benchmark was run.</em></p>

### 17.2. Repeatability across process runs

Each process contributes 900 observations (300 rounds of the three positive synthetic fixtures). The archived quantile convention is the zero-based order statistic at index floor((n−1)p), where p is between 0 and 1.

<!-- LaTeX: q_p=t_{(\lfloor(n-1)p\rfloor)}. -->
<p align="center"><img src="readme-assets/v0.3-r3/eq-19.svg" alt="q_p=t_{(\lfloor(n-1)p\rfloor)}." width="640"></p>

<p align="center"><img src="readme-assets/v0.3-r3/fig-12-repeatability.svg" alt="Median verification latency by process repetition" width="820"></p>

<p align="center"><em>Figure 12. Per-process medians derived from the original raw observations; the common vertical scale preserves the difference between configurations.</em></p>

<div align="center">
<table><thead><tr><th>Configuration</th><th>Run 1 (ms)</th><th>Run 2 (ms)</th><th>Run 3 (ms)</th></tr></thead><tbody>
<tr><td>Rust / sha2</td><td align="center">6.703</td><td align="center">6.647</td><td align="center">6.705</td></tr>
<tr><td>C++ / OpenSSL 3.5.10</td><td align="center">10.823</td><td align="center">10.753</td><td align="center">10.790</td></tr>
<tr><td>C++ / OpenSSL 3.0.13</td><td align="center">12.626</td><td align="center">12.669</td><td align="center">12.874</td></tr>
</tbody></table>
</div>

The distributions include timing variation from a shared virtual machine. The corpus contains successful verification observations only; the results do not bound all possible validation inputs.

## 18. Resource envelope and compactness frontier

### 18.1. Initialization and resident memory

ENG-014 measured initialization separately from verification. The three configurations retain the following recorded ranges and peak resident memory. The original Linux VmHWM values are converted from KiB to MiB by division by 1,024.

<div align="center">
<table><thead><tr><th>Configuration</th><th>Initialization (ms)</th><th>Peak RSS (KiB)</th><th>Peak RSS (MiB)</th></tr></thead><tbody>
<tr><td>Rust</td><td>86.5–94.3</td><td>105,508</td><td>103.04</td></tr>
<tr><td>C++ / OpenSSL 3.5.10</td><td>62.5–67.5</td><td>110,848</td><td>108.25</td></tr>
<tr><td>C++ / OpenSSL 3.0.13</td><td>59.8–74.5</td><td>110,212</td><td>107.63</td></tr>
</tbody></table>
</div>

<p align="center"><img src="readme-assets/v0.3-r3/fig-13-resources.svg" alt="Initialization ranges and peak resident memory" width="820"></p>

<p align="center"><em>Figure 13. Separate time and memory axes; archived ENG-014 observations, not resource guarantees.</em></p>

### 18.2. Reference size budget

V0.3 uses 53.13% of the 5,776-byte research ceiling, leaving 46.87% of that byte budget. This is a serialization result; the stateless security qualification remains a separate workstream.

<!-- LaTeX: \frac{3069}{5776}\times100\approx53.13\%,\qquad\frac{2707}{5776}\times100\approx46.87\%. -->
<p align="center"><img src="readme-assets/v0.3-r3/eq-20.svg" alt="\frac{3069}{5776}\times100\approx53.13\%,\qquad\frac{2707}{5776}\times100\approx46.87\%." width="640"></p>

<p align="center"><img src="readme-assets/v0.3-r3/fig-14-budget.svg" alt="Reference witness size and remaining margin" width="820"></p>

<p align="center"><em>Figure 14. Numeric reference witness budget and remaining margin, independent of security qualification.</em></p>

The next compactness objective is to reduce serialized weight while preserving the required authorization and security model, rather than optimize bytes in isolation.

## 19. Development roadmap

The next research program retains the 128-bit quantum-query criterion and the complete stateless witness ceiling while pursuing additional compactness. The principal workstreams are quantitative canonical assurance, structural proof closure, implementation correspondence, reproducibility and Bitcoin validation qualification.

<p align="center"><img src="readme-assets/v0.3-r3/fig-15-roadmap.svg" alt="V0.3 qualification roadmap" width="820"></p>

<p align="center"><em>Figure 15. Parallel research workstreams toward the canonical security objective.</em></p>

<div align="center">
<table align="center">
<thead>
<tr><th align="center">Workstream</th><th align="center">Next scientific or engineering goal</th></tr>
</thead>
<tbody>
<tr><td align="center">Canonical assurance</td><td align="center">Resolve C2-INST, LC-A2-MAP and AUD2 obligations</td></tr>
<tr><td align="center">Formal verification</td><td align="center">Complete six primary candidates and deferred statement groups</td></tr>
<tr><td align="center">Compactness</td><td align="center">Reduce witness weight while retaining the required security model</td></tr>
<tr><td align="center">Provider and portability</td><td align="center">Qualify dependency provenance and build correspondence</td></tr>
<tr><td align="center">Bitcoin validation</td><td align="center">Establish scoped validation budgets and independent integration evidence</td></tr>
</tbody>
</table>
</div>

## 20. References

- [V0.3 claim-to-evidence map](BQS%20V0.3/docs/CLAIM-EVIDENCE-MAP.md) and [obligation register](BQS%20V0.3/docs/UNIFIED-OBLIGATIONS.json).
- [V0.3 source provenance](BQS%20V0.3/docs/SOURCE-PROVENANCE.json) and [formal status](BQS%20V0.3/docs/FORMAL-STATUS.md).
- [SHRINCS first draft](https://groups.google.com/g/bitcoindev/c/HbVboXIFiG8).
- [SHRINCS construction](https://github.com/AppliedPQC/pqc-research/blob/main/shrincs-construction.md).
- [Reducing the stateless SHRINCS signature size](https://delvingbitcoin.org/t/reducing-the-stateless-shrincs-signature-size-constructions-trade-offs-and-open-research/3454).
- [NIST FIPS 205](https://csrc.nist.gov/pubs/fips/205/final).
- [BQS V0.2 archive](BQS%20V0.2/README.md) — preserved historical research, separate from V0.3.

## 21. Build, reproduce and contribute

### 21.1. Evidence and independent review


ENGINEERING-020 preserves 37 original archives and a 58-entry external manifest. The independent documentary review reports 84/84 component provenance checks and reviews the recorded performance data. The review disposition is FR2 (conditional documentary readiness); the engineering freeze is FQ2. The public documentation incorporates F01/F02 corrections and retains F03–F06 qualifications. Source-level release and license review are separate from FR2.

Historical OpenSSL binary provenance, runtime identity, accounting MSRV and signed Bitcoin Core provenance remain distinct engineering obligations. No new source build or benchmark was performed for this README revision.

See [evidence map](BQS%20V0.3/docs/CLAIM-EVIDENCE-MAP.md), [source provenance](BQS%20V0.3/docs/SOURCE-PROVENANCE.json) and [release review](BQS%20V0.3/docs/RELEASE-REVIEW.md).


### 21.2. Build and reproduce

The source inventory identifies the selected V0.3 components and their original provenance. Reproduction of the published evidence is scoped by the [source scope](BQS%20V0.3/docs/SOURCE-SCOPE.md) and [formal status](BQS%20V0.3/docs/FORMAL-STATUS.md), rather than a claim of a fully qualified combined build.

From the repository root, verify the unchanged files listed by the original publication manifest. The root README hash in that manifest refers to the original publication; documentation revisions and the new root readme-assets/ directory are tracked by Git. Neither versioned tree is modified.

```sh
# macOS: check all original manifest entries except the revised root README
awk 'substr($0,67) != "README.md"' "BQS V0.3/PUBLIC-MANIFEST.sha256" | shasum -a 256 -c -
# Linux: replace shasum -a 256 -c - with sha256sum -c -
# Original source figures: regenerate only in a separate working copy
# The root README R3 figures are a separate documentation overlay.
```

Contributions to the mathematical program, reference-data reproducibility, structural proof work and compactness research are welcome. Refer to the [source scope and licensing record](BQS%20V0.3/docs/SOURCE-SCOPE.md) for the applicable publication boundaries. The historical V0.2 license remains available [here](BQS%20V0.2/LICENSE).

## 22. Support the research

Bitcoin Quantum Shield is an open-source research initiative by Cyberdyne Systems. If you find this work valuable and would like to support continued development, mathematical research, reproducibility and independent security review, voluntary contributions are welcome.

**BTC mainnet:** `bc1qrxegtdynmn2rnhnu24gqvljlsxn83h5jhhwkk9`
