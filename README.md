# Bitcoin Quantum Shield (BQS) — V0.3

**Cyberdyne Systems**

### Post-Quantum Bitcoin Research — Toward 128-bit Quantum Security

Bitcoin Quantum Shield (BQS) is an open research initiative advancing compact hash-based authorization for Bitcoin. V0.3 brings together mathematical research, public-data reference components, structural formalization and reproducible transaction-size evidence. Our objective is to combine a **128-bit quantum-query security target** with compact authorization data and practical verification cost.

### Progress toward compact Bitcoin authorization

The V0.3 c2 reference profile records a **3,069-byte serialized witness** and a **870 vB reference transaction**. This is a 90.14% reduction in serialized witness bytes relative to the recorded V0.2 reference. The historical engineering campaign includes 40/40 cross-language conformance records, 8,100 verification timing observations and nine machine-checked primary structural statements, including one owner-reported axiom result.

$$
W_{\mathrm{ref}}=3069\ \mathrm{B},\qquad v_{\mathrm{ref}}=870\ \mathrm{vB}.
$$

**Current research milestone: V0.3 / ENGINEERING-020 (FQ2) / FINAL-REVIEW-001 (FR2)**

Rust / C++20 / Lean 4.37.0 / Python figure reproduction · [V0.2 historical baseline](BQS%20V0.2/README.md) · [V0.3 source scope](BQS%20V0.3/docs/SOURCE-SCOPE.md) · [Evidence map](BQS%20V0.3/docs/CLAIM-EVIDENCE-MAP.md) · [Obligation register](BQS%20V0.3/docs/UNIFIED-OBLIGATIONS.json) · [Support](#22-support-the-research)

The release class is experimental research. The 128-bit objective is the target of the canonical proof program, rather than a certified system security level. The reference data must not be used to protect or transfer real funds. Source extracts in this candidate require source-level release and license approval separately from the FR2 documentary review.

## 1. Research highlights

The following results preserve the exact scope of the underlying records.

<div align="center">
<table align="center">
<thead>
<tr>
<th align="center">

Research metric

</th>
<th align="center">

Recorded result

</th>
<th align="center">

Evidence scope

</th>
</tr>
</thead>
<tbody>
<tr>
<td align="center">

Quantum-query security objective

</td>
<td align="center">

≥128 bits

</td>
<td align="center">

Canonical research target

</td>
</tr>
<tr>
<td align="center">

Reference serialized witness

</td>
<td align="center">

**3,069 B**

</td>
<td align="center">

Three synthetic references

</td>
</tr>
<tr>
<td align="center">

Reference transaction

</td>
<td align="center">

3,173 B · 3,479 WU · 870 vB

</td>
<td align="center">

Single-input reference

</td>
</tr>
<tr>
<td align="center">

Witness ceiling margin

</td>
<td align="center">

2,707 B

</td>
<td align="center">

Size arithmetic, statelessness qualification separate

</td>
</tr>
<tr>
<td align="center">

Cross-language conformance

</td>
<td align="center">

40/40

</td>
<td align="center">

Historical C++20 / Rust record comparison

</td>
</tr>
<tr>
<td align="center">

Verification timing observations

</td>
<td align="center">

8,100

</td>
<td align="center">

2,700 per implementation configuration

</td>
</tr>
<tr>
<td align="center">

Rust median verification

</td>
<td align="center">

6.687 ms

</td>
<td align="center">

Observed on shared VM

</td>
</tr>
<tr>
<td align="center">

C++20 median verification

</td>
<td align="center">

10.786 ms

</td>
<td align="center">

Diagnostic OpenSSL 3.5.10

</td>
</tr>
<tr>
<td align="center">

Lean structural claims

</td>
<td align="center">

9/15

</td>
<td align="center">

8 archived axiom reports + 1 owner report

</td>
</tr>
<tr>
<td align="center">

Bitcoin Core offline decoding

</td>
<td align="center">

3/3

</td>
<td align="center">

Owner logs; signed provenance pending

</td>
</tr>
</tbody>
</table>
</div>

<p align="center"><img src="BQS%20V0.3/docs/figures/fig-witness-progression.svg" alt="BQS reference serialized witness size progression" width="820"></p>

<p align="center"><em>Figure 1. Reference witness sizes across recorded research baselines. A smaller reference size does not demonstrate equivalent security.</em></p>

## 2. V0.3 research milestone — cumulative engineering freeze

The program advances V0.2 through fundamental architecture research, native reference development, scoped qualification and a final cumulative freeze. The private preservation archive retains the controlling research history; this public review candidate uses selected, byte-identical source and evidence extracts.

<div align="center">
<table align="center">
<thead>
<tr>
<th align="center">

Program

</th>
<th align="center">

Result

</th>
<th align="center">

Scope

</th>
</tr>
</thead>
<tbody>
<tr>
<td align="center">

ENG-001–004

</td>
<td align="center">

40/40 cross-language records

</td>
<td align="center">

Public reference conformance

</td>
</tr>
<tr>
<td align="center">

ENG-005–009

</td>
<td align="center">

16 lifecycle / 8 integration checks

</td>
<td align="center">

Abstract structural models

</td>
</tr>
<tr>
<td align="center">

ENG-012–014

</td>
<td align="center">

Provider, accounting and timing records

</td>
<td align="center">

Partial reproducibility

</td>
</tr>
<tr>
<td align="center">

ENG-015–017

</td>
<td align="center">

AQ2 / QQ2

</td>
<td align="center">

Scientific qualification program

</td>
</tr>
<tr>
<td align="center">

ENG-018

</td>
<td align="center">

FC2

</td>
<td align="center">

9/15 primary structural statements

</td>
</tr>
<tr>
<td align="center">

ENG-019

</td>
<td align="center">

BC2

</td>
<td align="center">

Offline decode; provenance partial

</td>
</tr>
<tr>
<td align="center">

ENG-020 / final review

</td>
<td align="center">

FQ2 / FR2

</td>
<td align="center">

Frozen archive; conditional publication review

</td>
</tr>
</tbody>
</table>
</div>

## 3. Mathematical and formal results — consolidated baseline

### 3.1. Canonical quantitative research objective

The canonical A2 research program retains the quantum-query budget and its probability threshold:

$$
Q_{\mathrm{target}}=2^{128},\qquad \operatorname{Adv}_{A2}(Q_{\mathrm{target}})<\tfrac12\quad\text{(objective)}.
$$

$$
\mathrm{QSEC}_{50}=\log_2\inf\{Q:\operatorname{Adv}_{A2}(Q)\geq\tfrac12\}.
$$

The target is $\mathrm{QSEC}_{50}\geq128$. Quantum queries are the metric, not physical gate count, elapsed attack time or a measured security level. The canonical instantiation, history correspondence and quantitative proof terms remain separate workstreams.

### 3.2. Established exact-arithmetic facts

The recorded compact profile has a finite coding domain whose base-two logarithmic cardinality is approximately 517.5987. Its integer representation uses 518 bits. These facts establish representation capacity, not entropy or security.

$$
\log_2|D|\approx517.5987,\qquad 2^{512}<|D|.
$$

### 3.3. Assurance composition

The proof program retains distinct opening, signature, message and simulation contributions. The implementation-deviation contribution is also explicit: its value is unknown and has no justified numerical bound. Neither zero nor strict positivity may be assumed. This wording implements review finding F01.

Conditional results retain their stated hypotheses; earlier V0.2 bounds are not transferred to c2 by analogy.

### 3.4. Formal structural verification

Lean 4.37.0 provides machine-checked evidence for nine of fifteen primary abstract structural claims. Eight have archived axiom reports. The ninth, Replay, compiled and has an owner-reported standard-axiom list. Six candidates remain open, and the combined proof project has outstanding compilation failures. See the [formal status](BQS%20V0.3/docs/FORMAL-STATUS.md).

<p align="center"><img src="BQS%20V0.3/docs/figures/fig-formal.svg" alt="Formal statement status" width="820"></p>

<p align="center"><em>Figure 2. Eight archived axiom reports, one owner-reported axiom result and six open primary candidates. Counts are not cryptographic proof coverage.</em></p>

## 4. Abstract

The compact c2 reference profile combines a public-data verifier with an abstract lifecycle model and a separate length-accounting component. The research objective is to minimize authorization overhead while building a rigorous canonical assurance argument. The project uses distinct layers of engineering, structural verification and mathematical qualification so that progress in one layer can be measured without substituting it for another.

## 5. Research objectives and evidence convention

The primary research objectives remain:

$$
\mathrm{QSEC}_{50}\geq128,\qquad \mathrm{Adv}_{A2}(2^{128})<\tfrac12.
$$

$$
W_{\mathrm{stateless,max}}\leq5776\ \mathrm{B}.
$$

Future work targets lower normalized fees than a security-comparable stateless reference, smaller authorization data and efficient verification. Recorded reference dimensions are reported separately from maximum stateless security qualifications.

<div align="center">
<table align="center">
<thead>
<tr>
<th align="center">

Evidence class

</th>
<th align="center">

Meaning

</th>
</tr>
</thead>
<tbody>
<tr>
<td align="center">

Exact arithmetic

</td>
<td align="center">

Deterministic numerical identities

</td>
</tr>
<tr>
<td align="center">

Historical executed evidence

</td>
<td align="center">

Archived tests, measurements or builds

</td>
</tr>
<tr>
<td align="center">

Owner-executed evidence

</td>
<td align="center">

Local checks and owner transcript

</td>
</tr>
<tr>
<td align="center">

Independent review

</td>
<td align="center">

Evidence integrity and consistency checks

</td>
</tr>
<tr>
<td align="center">

Research objective

</td>
<td align="center">

A target for subsequent qualification

</td>
</tr>
</tbody>
</table>
</div>

<p align="center"><img src="BQS%20V0.3/docs/figures/fig-size-objective.svg" alt="Witness and ceiling" width="820"></p>

<p align="center"><em>Figure 3. The observed reference is 2,707 bytes below the research size ceiling. The stateless worst-case property is a separate qualification.</em></p>

## 6. Threat model and research boundaries

The canonical model retains its original A2 scope, including the required setup, identity, disclosure, oracle and history correspondence. Public reference conformance is not a substitute for cryptographic analysis. The implementation-deviation term is unknown. The model must preserve independent owner authorization and the requirements for authenticated recovery, state continuity and entropy assurance. The current components are for synthetic research data and do not provide production wallet or consensus authorization.

## 7. Fireblocks PQB baseline and historical research

The original BQS V0.2 campaign investigated the historical PQB model, H320 commitments and standardized SLH-DSA. Its scientific hypotheses and evidence are retained unchanged in [BQS V0.2](BQS%20V0.2/README.md). V0.3 studies a different compact reference construction, so quantitative historical bounds, signing timings and deployment assumptions are not automatically inherited.

## 8. BQS V0.3 architecture

The architecture separates public-data processing, structural lifecycle models, accounting, formal evidence and Bitcoin format compatibility. The included source extracts are identified in the source provenance inventory. The selected C++ headers are not a complete C++ build target; the Rust verification and abstract model components retain their original scope.

<p align="center"><img src="BQS%20V0.3/docs/figures/fig-research-architecture.svg" alt="Research component relationships" width="820"></p>

<p align="center"><em>Figure 4. Conceptual component separation; no production storage, signing or consensus interface is implied.</em></p>

## 9. Authorization representation and transaction binding

The reference witness measurement is a complete serialized single-item witness rather than a signature-only number:

$$
3065+4=3069\ \mathrm{B}.
$$

The exact reference transaction accounting is:

$$
S_{\mathrm{total}}=102+2+3069=3173\ \mathrm{B}.
$$

$$
\mathrm{WU}=4\cdot102+2+3069=3479,\qquad v=\left\lceil3479/4\right\rceil=870\ \mathrm{vB}.
$$

These identities apply to the specified reference shape. Canonical transaction binding and Bitcoin enforcement remain separate qualification workstreams.

<div align="center">
<table align="center">
<thead>
<tr>
<th align="center">

Quantity

</th>
<th align="center">

Recorded value

</th>
</tr>
</thead>
<tbody>
<tr>
<td align="center">

Witness item

</td>
<td align="center">

3,065 B

</td>
</tr>
<tr>
<td align="center">

Serialized witness

</td>
<td align="center">

3,069 B

</td>
</tr>
<tr>
<td align="center">

Stripped transaction

</td>
<td align="center">

102 B

</td>
</tr>
<tr>
<td align="center">

Full transaction

</td>
<td align="center">

3,173 B

</td>
</tr>
<tr>
<td align="center">

Weight

</td>
<td align="center">

3,479 WU

</td>
</tr>
<tr>
<td align="center">

Virtual size

</td>
<td align="center">

870 vB

</td>
</tr>
</tbody>
</table>
</div>

## 10. Validation scaling and computational efficiency

The archived campaign records per-input latency with three repetitions for each implementation configuration, using the same three synthetic references. The raw numeric datasets and figure source are included. A reference-hardware worst-case and per-block validation budget remain future qualification requirements; transaction weight alone does not establish validation cost.

<p align="center"><img src="BQS%20V0.3/docs/figures/fig-validation-median.svg" alt="Median validation latency" width="820"></p>

<p align="center"><em>Figure 5. Pooled observations, 2,700 per configuration. C++ providers are diagnostic. Results are not cross-system or worst-case benchmarks.</em></p>

## 11. Abstract lifecycle and integration model

The lifecycle model represents synthetic state identifiers, journal semantics and mock recovery. Public verification remains separate from state bookkeeping. A recorded enrolled or unlocked state is a structural precondition only and does not establish owner authorization. This distinction preserves the ENG-016 correction to LA-1.

<div align="center">
<table align="center">
<thead>
<tr>
<th align="center">

Archived evidence

</th>
<th align="center">

Recorded checks

</th>
<th align="center">

Scope

</th>
</tr>
</thead>
<tbody>
<tr>
<td align="center">

Rust lifecycle

</td>
<td align="center">

16/16

</td>
<td align="center">

Abstract finite models

</td>
</tr>
<tr>
<td align="center">

Rust integration

</td>
<td align="center">

8/8

</td>
<td align="center">

Synthetic public records

</td>
</tr>
<tr>
<td align="center">

Cross-language

</td>
<td align="center">

40/40

</td>
<td align="center">

C++/Rust conformance records

</td>
</tr>
</tbody>
</table>
</div>

## 12. Quantum commitment analysis

Historical commitment results belong to their original oracle and experiment hypotheses. The compact profile retains the canonical research objectives and its independent proof obligations. The arithmetic size of public or private representation material is not a lower bound on quantum resistance. Work continues on canonical correspondence and defensible quantitative assurance.

## 13. Signature assurance and repeated-use research

The security objective requires a canonical statement of the setup and admissible histories. Public verifier statelessness is distinct from stateless security of the complete authorization lifecycle. AUD2-HIST and related obligations are retained; the program does not replace a canonical proof by a policy assumption. The [unified register](BQS%20V0.3/docs/UNIFIED-OBLIGATIONS.json) preserves the outstanding dependencies.

## 14. Structural invariants, entropy and composition

### 14.1. Structural proof evidence

Machine-checked structural statements and bounded software tests are complementary. The ninth axiom result is owner-reported; the other eight are supported by archived axiom records. Frame and WF remain research candidates in the corrected Lean tree.

### 14.2. Canonical lifecycle qualification

The future proof program covers canonical identity and history, independent owner authorization, authenticated recovery, freshness and entropy assumptions. It does not infer cryptographic assurance from finite transition checks.

<p align="center"><img src="BQS%20V0.3/docs/figures/fig-conformance.svg" alt="Recorded conformance and structural checks" width="820"></p>

<p align="center"><em>Figure 6. Different scopes and evidence origins; the counts must not be added as a single test-coverage measure.</em></p>

## 15. Compactness comparison with SHRINCS

A principal engineering milestone is that the BQS c2 reference witness is smaller in recorded byte count than the original SHRINCS stateless signature and the recently proposed SHRINCS ring-based signature. This comparison distinguishes a complete BQS reference witness from SHRINCS signature-only figures. It is a byte-size observation, not a conclusion of equivalent security, fee or computational superiority.

$$
\Delta_{\mathrm{bytes}}(s)=100\left(1-\frac{3069}{s}\right)\%.
$$

The original SHRINCS draft specifies a 5,777-byte stateless signature and targets NIST Category 1. A December 2026 research proposal explores a 3,429-byte ring-based alternative. Both are externally reported signature sizes. The BQS profile targets canonical 128-bit quantum-query security; the models, stateless qualification and performance measurements are different.

<div align="center">
<table align="center">
<thead>
<tr>
<th align="center">

Metric

</th>
<th align="center">

BQS V0.3 c2

</th>
<th align="center">

SHRINCS original draft

</th>
<th align="center">

SHRINCS ring proposal

</th>
</tr>
</thead>
<tbody>
<tr>
<td align="center">

Recorded byte quantity

</td>
<td align="center">

**3,069 B** witness

</td>
<td align="center">

5,777 B signature

</td>
<td align="center">

3,429 B signature

</td>
</tr>
<tr>
<td align="center">

Difference from external value

</td>
<td align="center">

Reference

</td>
<td align="center">

46.88% smaller

</td>
<td align="center">

10.50% smaller

</td>
</tr>
<tr>
<td align="center">

Statefulness

</td>
<td align="center">

Public verifier separate from lifecycle; security qualification open

</td>
<td align="center">

Stateful path + stateless fallback

</td>
<td align="center">

Proposed stateless construction

</td>
</tr>
<tr>
<td align="center">

Security comparison

</td>
<td align="center">

128-bit quantum-query objective

</td>
<td align="center">

NIST Category 1 target

</td>
<td align="center">

Research proposal; distinct assumptions

</td>
</tr>
<tr>
<td align="center">

Reference vsize

</td>
<td align="center">

870 vB

</td>
<td align="center">

Different transaction accounting

</td>
<td align="center">

Different transaction accounting

</td>
</tr>
<tr>
<td align="center">

Timing comparison

</td>
<td align="center">

6.687 ms Rust (observed)

</td>
<td align="center">

No common benchmark

</td>
<td align="center">

No common benchmark

</td>
</tr>
</tbody>
</table>
</div>

<p align="center"><img src="BQS%20V0.3/docs/figures/fig-shrincs-size.svg" alt="BQS and SHRINCS reported byte quantities" width="820"></p>

<p align="center"><em>Figure 7. The BQS reference is 2,708 bytes below the original draft signature and 360 bytes below the ring proposal signature. Quantities and security assumptions differ.</em></p>

We intend to continue reducing transaction weight, improving verification efficiency and qualifying the canonical security model. Our goal is to contribute a leading compact research architecture for future post-quantum Bitcoin authorization. Sources: [SHRINCS first draft](https://groups.google.com/g/bitcoindev/c/HbVboXIFiG8) · [Original construction](https://github.com/AppliedPQC/pqc-research/blob/main/shrincs-construction.md) · [December 2026 stateless size research](https://delvingbitcoin.org/t/reducing-the-stateless-shrincs-signature-size-constructions-trade-offs-and-open-research/3454).

## 16. Benchmarks and test evidence

### 16.1. Verification performance

The following medians and observed maxima are derived from all 8,100 archived observations. The sample groups have been separated by original filename because both C++ groups share the same implementation label in their CSV records.

<div align="center">
<table align="center">
<thead>
<tr>
<th align="center">

Configuration

</th>
<th align="center">

Samples

</th>
<th align="center">

Median (ms)

</th>
<th align="center">

Observed maximum (ms)

</th>
</tr>
</thead>
<tbody>
<tr>
<td align="center">

Rust / sha2 0.10.9

</td>
<td align="center">

2,700

</td>
<td align="center">

6.687

</td>
<td align="center">

14.231

</td>
</tr>
<tr>
<td align="center">

C++20 / OpenSSL 3.5.10

</td>
<td align="center">

2,700

</td>
<td align="center">

10.786

</td>
<td align="center">

17.014

</td>
</tr>
<tr>
<td align="center">

C++20 / OpenSSL 3.0.13

</td>
<td align="center">

2,700

</td>
<td align="center">

12.727

</td>
<td align="center">

21.150

</td>
</tr>
</tbody>
</table>
</div>

<p align="center"><img src="BQS%20V0.3/docs/figures/fig-validation-max.svg" alt="Observed maximum latency" width="820"></p>

<p align="center"><em>Figure 8. Observed sample maxima, not worst-case bounds. Shared VM measurement conditions apply.</em></p>

### 16.2. Transaction fee arithmetic

At illustrative fee rate $r$ in sat/vB, the reference fee arithmetic is:

$$
f_{\mathrm{ref}}(r)=870r\ \mathrm{sat}.
$$

No live fee quote or comparative economic guarantee is implied.

<p align="center"><img src="BQS%20V0.3/docs/figures/fig-fee-arithmetic.svg" alt="Reference fee arithmetic" width="820"></p>

<p align="center"><em>Figure 9. Illustrative rates only, based on the 870 vB reference.</em></p>

## 17. Research and engineering milestones

### 17.1. Bitcoin Core format compatibility

Owner-executed Bitcoin Core v32.1.0 offline decoding recorded three successful fixture decodes. The recorded checksums matched the manifest; signed manifest authentication remains open because GPG was unavailable. The result concerns serialization and decoding, not node validation, regtest, relay or consensus enforcement. Standard Bitcoin consensus does not provide c2 authorization; never fund reference outputs.

### 17.2. Native reference components

Historical C++20 and Rust conformance records and the abstract lifecycle model form the engineering evidence. The current source supplement preserves selected public-data and structural components with per-file provenance. See [source scope](BQS%20V0.3/docs/SOURCE-SCOPE.md).

## 18. Reproducibility and software provenance

The controlling private freeze contains 37 original archives. The final independent review verified source provenance for 84 components/files in its inventory, 58/58 outer manifest records and the 8,100 timing observations. The public candidate includes only selected source/data extracts and new public documentation, with hashes and provenance. The historical OpenSSL binary pin is unavailable, the candidate binary is unapproved, and runtime qualification remains open. No new builds, cryptographic tests or benchmark executions are claimed for this candidate. Historical omissions are preserved rather than reconstructed. See the [release review](BQS%20V0.3/docs/RELEASE-REVIEW.md) and [source provenance](BQS%20V0.3/docs/SOURCE-PROVENANCE.json).

## 19. Development roadmap and scientific qualification

The next research program prioritizes compactness, canonical proofs, structural completion and practical verification. The frozen record retains the complete obligation identifiers at their original scopes. Review findings F01–F06 are reflected in the public documentation; FQ2 and FR2 remain the controlling verdicts.

<div align="center">
<table align="center">
<thead>
<tr>
<th align="center">

Workstream

</th>
<th align="center">

Direction

</th>
</tr>
</thead>
<tbody>
<tr>
<td align="center">

Canonical A2 model

</td>
<td align="center">

Instantiating and qualifying the proof

</td>
</tr>
<tr>
<td align="center">

Stateless security

</td>
<td align="center">

History and lifecycle assurance

</td>
</tr>
<tr>
<td align="center">

Formal methods

</td>
<td align="center">

Six primary candidates and deferred invariants

</td>
</tr>
<tr>
<td align="center">

Native software

</td>
<td align="center">

Provider and platform qualification

</td>
</tr>
<tr>
<td align="center">

Transaction economics

</td>
<td align="center">

Comparable full-witness and fee modeling

</td>
</tr>
<tr>
<td align="center">

Bitcoin integration

</td>
<td align="center">

Validation budget and consensus research

</td>
</tr>
<tr>
<td align="center">

Further compactness

</td>
<td align="center">

Reduce witness and transaction weight

</td>
</tr>
</tbody>
</table>
</div>

<p align="center"><img src="BQS%20V0.3/docs/figures/fig-roadmap.svg" alt="Scientific qualification roadmap" width="820"></p>

<p align="center"><em>Figure 10. Independent engineering, mathematical and integration workstreams toward the canonical objective.</em></p>

## 20. References

- [BQS V0.2 historical scientific report](BQS%20V0.2/README.md).
- [Fireblocks PQB](https://github.com/fireblocks-labs/pqb), historical baseline.
- [NIST FIPS 205 — Stateless Hash-Based Digital Signature Standard](https://csrc.nist.gov/pubs/fips/205/final).
- [SHRINCS first draft](https://groups.google.com/g/bitcoindev/c/HbVboXIFiG8).
- [SHRINCS construction](https://github.com/AppliedPQC/pqc-research/blob/main/shrincs-construction.md).
- [Reducing the stateless SHRINCS signature size](https://delvingbitcoin.org/t/reducing-the-stateless-shrincs-signature-size-constructions-trade-offs-and-open-research/3454), December 2026.
- [V0.3 evidence map](BQS%20V0.3/docs/CLAIM-EVIDENCE-MAP.md) and [public obligation register](BQS%20V0.3/docs/UNIFIED-OBLIGATIONS.json).

## 21. Build, reproduce and contribute

The selected sources and historical results are available for review. The package is not a unified qualified build. Verify the candidate manifest from the repository root; the figure generator reproduces the data views without new cryptographic experiments.

```sh
shasum -a 256 -c "BQS V0.3/PUBLIC-MANIFEST.sha256"
python3 "BQS V0.3/docs/figures/generate_figures.py"
```

The second command requires Matplotlib and regenerates SVGs; use a separate working copy if preserving the exact publication manifest. See the [source scope and release gate](BQS%20V0.3/docs/SOURCE-SCOPE.md), [formal status](BQS%20V0.3/docs/FORMAL-STATUS.md) and [historical V0.2 license](BQS%20V0.2/LICENSE). Contributions to the mathematical proof program, reproducibility, source review and compactness research are welcome. Confirm the applicable V0.3 license and third-party notices before public source distribution.

## 22. Support the research

Bitcoin Quantum Shield is an open-source research initiative by Cyberdyne Systems. If you find this work valuable and would like to support continued development, mathematical research, reproducibility and independent security review, voluntary contributions are welcome.

**BTC mainnet:** `bc1qrxegtdynmn2rnhnu24gqvljlsxn83h5jhhwkk9`
