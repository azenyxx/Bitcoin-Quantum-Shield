# Bitcoin Quantum Shield (BQS) — V0.2

**Cyberdyne Systems**

### Post-Quantum Bitcoin Protection — Toward 128-bit Quantum Security

Bitcoin Quantum Shield (BQS) is an open-source project developing a post-quantum protection architecture for Bitcoin, targeting at least **128 bits of quantum-query security** while maintaining practical computational and transaction costs.

BQS investigates the advancement of the historical 64-bit quantum-security model toward a 128-bit architecture through H320 commitments, standardized SLH-DSA signatures, transaction-context binding, formal mathematical verification and experimental Bitcoin integration.

### Progress toward the 128-bit objective

At the target query budget of $2^{128}$, the restricted A1-R mathematical model has produced the following conditional probability ceiling:

$$
\mathrm{Adv}_{A1\text{-}R}(2^{128})\leq6\times10^{-7}.
$$

This represents a significant milestone toward the 128-bit objective. Current development focuses on extending these results to the complete authorization model.

The project combines mathematical research, formal verification in Lean, executable C++ reference models and a tested Rust implementation.

**Current development milestone: V0.2 / CP10**

Open-source research · Rust / C++20 / GMP / Lean 4.24.0 / Python · [MIT](LICENSE)

[Technical report](docs/v0.2/BQS-TECHNICAL-RESEARCH-REPORT-V0.2.md) · [Mathematical register](analysis/v0.2/math-finalization-008/BQS-CONSTRUCTIVE-THEOREM-REGISTER.md) · [CP9 formal verification](docs/v0.2/publication/CP9-FORMAL-VERIFICATION.md) · [CP10 research update](docs/v0.2/publication/CP10-RESEARCH-UPDATE.md) · [Build and reproduce](#21-build-reproduce-and-contribute) · [Support](#22-support-the-research)

## 1. Research highlights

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

Full-authorization quantum-query objective

</td>
<td align="center">

≥128 bits

</td>
<td align="center">

Primary development objective

</td>
</tr>
<tr>
<td align="center">

H320 output width

</td>
<td align="center">

320 bits

</td>
<td align="center">

Structural parameter

</td>
</tr>
<tr>
<td align="center">

Historical averaged leaf min-entropy bound

</td>
<td align="center">

369.80 bits

</td>
<td align="center">

Conditional Lemma K; 369 bits certified numerically

</td>
</tr>
<tr>
<td align="center">

Restricted A1-R upper bound at $2^{128}$ queries

</td>
<td align="center">

$6\times10^{-7}$

</td>
<td align="center">

Conditional result at the target query budget

</td>
</tr>
<tr>
<td align="center">

V7 numerical predicates / stress scenarios

</td>
<td align="center">

107/107 · 50/50

</td>
<td align="center">

Historical exact-arithmetic checks

</td>
</tr>
<tr>
<td align="center">

Consolidated theorem register

</td>
<td align="center">

21 entries

</td>
<td align="center">

Mathematical theorems and proof obligations

</td>
</tr>
<tr>
<td align="center">

Lean structural declarations

</td>
<td align="center">

108

</td>
<td align="center">

Five machine-checked model modules

</td>
</tr>
<tr>
<td align="center">

C++ mathematical reference assertions

</td>
<td align="center">

142/142

</td>
<td align="center">

Five reference programs

</td>
</tr>
<tr>
<td align="center">

Rust workspace tests

</td>
<td align="center">

121/121

</td>
<td align="center">

R2 archived execution logs

</td>
</tr>
<tr>
<td align="center">

Diagnostic mathematical crate

</td>
<td align="center">

39/39

</td>
<td align="center">

Included in the 121 tests

</td>
</tr>
<tr>
<td align="center">

Native node-level PoC

</td>
<td align="center">

CP8.4–CP8.5

</td>
<td align="center">

Limited isolated regtest evidence

</td>
</tr>
</tbody>
</table>
</div>

<p align="center"><img src="docs/v0.2/figures/cp10/fig-rust-progression.svg" alt="Cumulative Rust tests from 82 to 121" width="820"></p>

<p align="center"><em>Figure 1. Recorded workspace test counts; 39 additional tests relative to the historical 82-test baseline. Counts do not measure source coverage or cryptographic strength.</em></p>

## 2. V0.2 research milestone — CP9 and CP10

The V0.2 research program extends the original V0.1 Native and Shield prototypes. CP9 formalizes structural obligations; the mathematical finalization campaign preserves conditional theorems and executable reference models; CP10 adds an isolated diagnostic Rust crate, [`bqs-math`](crates/bqs-math/). The accepted architecture remains unchanged.

<div align="center">
<table align="center">
<thead>
<tr>
<th align="center">

Milestone

</th>
<th align="center">

Accepted scope

</th>
<th align="center">

Status

</th>
</tr>
</thead>
<tbody>
<tr>
<td align="center">

CP2–CP4

</td>
<td align="center">

Conditional H320, numerical models and proof-route limits

</td>
<td align="center">

Canonical A1–A4 open

</td>
</tr>
<tr>
<td align="center">

CP5–CP7

</td>
<td align="center">

Independent-language arithmetic, context and lifecycle diagnostics

</td>
<td align="center">

Limited research evidence

</td>
</tr>
<tr>
<td align="center">

CP8.4–CP8.5

</td>
<td align="center">

Experimental block-level native authorization and chainstate observations

</td>
<td align="center">

Limited regtest freeze

</td>
</tr>
<tr>
<td align="center">

CP9

</td>
<td align="center">

Five formal structural models

</td>
<td align="center">

108 machine-checked declarations

</td>
</tr>
<tr>
<td align="center">

Mathematical FINALIZATION-008

</td>
<td align="center">

Consolidated register and C++ reference suite

</td>
<td align="center">

Conditional baseline

</td>
</tr>
<tr>
<td align="center">

CP10 Sessions 1–3 / R1 / R2

</td>
<td align="center">

Typed arithmetic, synthetic state, recovery and portable codec

</td>
<td align="center">

Executed diagnostic software tests

</td>
</tr>
<tr>
<td align="center">

Final CP10 independent qualification

</td>
<td align="center">

Individual requirement and reference-case disposition

</td>
<td align="center">

Pending

</td>
</tr>
</tbody>
</table>
</div>

The original readiness matrix has 16 diagnostic-ready, three owner-conditional, five assurance-blocked and one mathematical-blocked requirement. These are not completion percentages. D1 is diagnostic only; D2–D6 remain open and D7 remains blocking. See the [CP10 research update](docs/v0.2/publication/CP10-RESEARCH-UPDATE.md).

## 3. Mathematical and formal results — consolidated baseline

All statements below retain their original experiment hypotheses. Complete historical derivations are in the [V0.2 technical report](docs/v0.2/BQS-TECHNICAL-RESEARCH-REPORT-V0.2.md), [checkpoint research](analysis/v0.2/) and [consolidated theorem register](analysis/v0.2/math-finalization-008/BQS-CONSTRUCTIVE-THEOREM-REGISTER.md). The [public theorem path map](analysis/v0.2/math-finalization-008/public-theorem-path-map.json) resolves historical archive names to public proof sources without changing the frozen register.

### 3.1. Hidden-input and corrected multi-target theorems (CP2A–CP2B-R1)

T1 separates the alternative-opening and hidden-input contributions in its registered idealized experiment:

$$
\Pr[\mathrm{Win}]\leq\varepsilon_{\mathrm{alt}}+\varepsilon_{\mathrm{rec}}.
$$

In the historical CP2A formulation,

$$
\varepsilon_{\mathrm{alt}}=\left((q+1)\sqrt{10k/M}+1/\sqrt M\right)^2,\qquad \varepsilon_{\mathrm{rec}}=(1+4q\sqrt{k})^2\mathrm{Pred}.
$$

The CP2B review addendum requires joint conditional independence of the hidden input and auxiliary view from the designated oracle, and records the improved recovery candidate $\varepsilon_{\mathrm{rec}}\leq(1+2q\sqrt{k})^2\mathrm{Pred}$. The historical expressions are not a new unconditional BQS proof.

MT-K explicitly conditions on the equality partition $K$ and auxiliary information $r$; $U$ is the hidden-input set:

$$
\Pr[\mathrm{Win}]\leq T\left((Q+T)\sqrt{10/M}+1/\sqrt M\right)^2+(1+2Q)^2\Pi_K,
$$

$$
\Pi_K=\mathbb E_{r,K}[\max_u\Pr(u\in U\mid r,K)].
$$

The corrected multi-target statement supersedes earlier assumptions about duplicate hidden inputs. It remains conditional on the exact experiment and oracle model.

### 3.2. Dependent Merkle theorem (CP2C)

For the restricted honest forest, $N=L+B$, with leaf count $L$, branch evaluations $B$, leaf min-entropy $s$ and original R1–R4 restrictions:

$$
\Pr[\mathrm{Win}]\leq\frac{N(N-1)}{2M}+\left(\sqrt{\varepsilon_{\mathrm{ref}}}+2(Q+33)\sqrt\pi\right)^2,
$$

$$
\varepsilon_{\mathrm{ref}}=T\left((Q+33)\sqrt{10/M}+1/\sqrt M\right)^2,\qquad\pi=L2^{-s}+2B/M^2.
$$

Disjoint trees, distinct leaf inputs, no internal disclosure and the stipulated oracle independence are essential. The original sufficient entropy thresholds at the registered commitment budget are 262, 302 and 334 bits for $L=1,2^{40},2^{72}$ respectively.

<p align="center"><img src="docs/v0.2/figures/polished/fig2-leaf-entropy-thresholds.svg" alt="Sufficient leaf entropy thresholds" width="820"></p>

<p align="center"><em>Figure 2. Sufficient entropy thresholds in the original CP2C model.</em></p>

### 3.3. Averaged predictability and Lemma K (CP2E)

$$
\mathrm{Pred}_{\mathrm{avg}}(X\mid R)=\mathbb E_R[\max_x\Pr(X=x\mid R)],\quad \widetilde H_\infty=-\log_2\mathrm{Pred}_{\mathrm{avg}}.
$$

$$
P_{\mathrm{4coll}}\leq\frac{(C+2)(2C+3)(3C+4)}{2^{768}},
$$

$$
\mathrm{Pred}_{\mathrm{avg}}(\ell\mid R)\leq\frac{((C+2)(2C+3)(3C+4))^{1/4}}{2^{384}}.
$$

<div align="center">
<table align="center">
<thead>
<tr>
<th align="center">

Historical evaluation

</th>
<th align="center">

Entropy bound or threshold (bits)

</th>
</tr>
</thead>
<tbody>
<tr>
<td align="center">

Pointwise conditional min-entropy

</td>
<td align="center">

256.00

</td>
</tr>
<tr>
<td align="center">

Sufficient at stress envelope

</td>
<td align="center">

334.00

</td>
</tr>
<tr>
<td align="center">

Fourth moment, supervisor form

</td>
<td align="center">

353.35

</td>
</tr>
<tr>
<td align="center">

Lemma K, conservative $C\leq 2^{20}$

</td>
<td align="center">

368.35

</td>
</tr>
<tr>
<td align="center">

Lemma K, actual $C=274943$

</td>
<td align="center">

369.80

</td>
</tr>
</tbody>
</table>
</div>

<p align="center"><img src="docs/v0.2/figures/polished/fig3-certified-entropy-vs-threshold.svg" alt="Conditional leaf entropy bounds and thresholds" width="820"></p>

<p align="center"><em>Figure 3. CP2E historical entropy estimates. A truncated horizontal axis is used in the original figure. Entropy is not a system security level.</em></p>

The static key-generation inventory counts 274,432 SHA-256 and 511 SHA-512 message-level evaluations. Under the candidate lemma, 369 bits are certified by exact arithmetic. Independent uniform seeds and the registered circuit hypotheses are necessary; the concrete reachable-call refinement remains open. A single 256-bit master seed is not qualified by this argument.

#### 3.3.1. Higher-moment lemma and Theorem E — derivation

Under the historical CP2E Model A assumptions, the leaf representation is a bijection of the public seed and root with fixed framing. The fourth-moment and Jensen step, with the registered uniform collision bound over the public seed, gives:

$$
\mathrm{Pred}_{\mathrm{avg}}(\ell\mid R)\leq 2^{-192}P_{\mathrm{4coll}}^{1/4}.
$$

The factor $2^{-192}$ is essential. Substitution of the Lemma K collision bound above gives Theorem E with denominator $2^{384}$. These are conditional results of the historical model, not a new proof of concrete circuit applicability. See the [V0.2 technical report, section 7](docs/v0.2/BQS-TECHNICAL-RESEARCH-REPORT-V0.2.md#7-higher-moment-leaf-entropy-cp2e).

#### 3.3.2. Static evaluation inventory

<div align="center">
<table align="center">
<thead><tr><th align="center">Oracle</th><th align="center">Message-level evaluations</th></tr></thead>
<tbody>
<tr><td align="center">SHA-256</td><td align="center">274,432</td></tr>
<tr><td align="center">SHA-512</td><td align="center">511</td></tr>
<tr><td align="center"><strong>Total</strong></td><td align="center"><strong>274,943</strong></td></tr>
</tbody>
</table>
</div>

The inventory is statically derived; it is not an instrumented measurement.

### 3.4. Shared-oracle and integrated H320 theorem (CP2D–CP2F)

The candidate domain-separated, joint-oracle model uses $M=2^{320}$ and the conditional accounting $Q'=Q+34$:

$$
\begin{aligned}\mathrm{Adv}_{H320}(Q)\leq{}&\varepsilon_{\mathrm{domain}}+\varepsilon_{\mathrm{duplicate}}+\varepsilon_{\mathrm{collision}}\\&+\left(\sqrt{\varepsilon_{\mathrm{ref}}}+2Q'\sqrt{\pi_{\mathrm{avg}}}\right)^2.\end{aligned}
$$

$$
\varepsilon_{\mathrm{domain}}=K_{\mathrm{gen}}(2^{-128}+2^{-136}+2^{-144}),\qquad \varepsilon_{\mathrm{duplicate}}=L(L-1)/2^{257},
$$

$$
\varepsilon_{\mathrm{collision}}=N(N-1)/(2M),\quad\varepsilon_{\mathrm{ref}}=T\left(Q'\sqrt{10/M}+1/\sqrt M\right)^2,
$$

$$
\pi_{\mathrm{avg}}\leq L\mathrm{Pred}_{\mathrm{avg}}(\ell\mid R)+2B/M^2.
$$

Here $K_{\mathrm{gen}}$ counts the registered generation attempts, not the partition $K$. The full hybrid square is retained:

$$
\left(\sqrt{\varepsilon_{\mathrm{ref}}}+2Q'\sqrt{\pi_{\mathrm{avg}}}\right)^2=\varepsilon_{\mathrm{ref}}+4Q'^2\pi_{\mathrm{avg}}+4Q'\sqrt{\varepsilon_{\mathrm{ref}}\pi_{\mathrm{avg}}}.
$$

 Shared full-width SHA-512 simulation, joint public-view conditioning and concrete query accounting remain open.

#### 3.4.1. Shared-oracle domain model

<p align="center"><img src="docs/v0.2/figures/cp10/fig-shared-oracle-model.svg" alt="Conceptual shared SHA-512 oracle partition" width="820"></p>

<p align="center"><em>Figure 3a. Conceptual domain partition; concrete shared-oracle simulation remains conditional.</em></p>

#### 3.4.2. Integrated theorem structure

<p align="center"><img src="docs/v0.2/figures/cp10/fig-integrated-h320-structure.svg" alt="Integrated conditional H320 bound components" width="820"></p>

<p align="center"><em>Figure 3b. Three exceptional-event terms and the full hybrid square, including its cross term.</em></p>

### 3.5. V7 exact arithmetic and restricted A1-R

<div align="center">
<table align="center">
<thead>
<tr>
<th align="center">

V7 evaluation at $Q=2^{128}$

</th>
<th align="center">

Result

</th>
</tr>
</thead>
<tbody>
<tr>
<td align="center">

Theoretical envelope

</td>
<td align="center">

$T\leq2^{40}$, depth ≤32, $L\leq2^{72}$

</td>
</tr>
<tr>
<td align="center">

Actual C maximum (display)

</td>
<td align="center">

$5.97624543\times10^{-7}$

</td>
</tr>
<tr>
<td align="center">

Conservative C maximum (display)

</td>
<td align="center">

$5.98654574\times10^{-7}$

</td>
</tr>
<tr>
<td align="center">

Stress scenarios within 1/8

</td>
<td align="center">

50/50

</td>
</tr>
<tr>
<td align="center">

Numerical predicates

</td>
<td align="center">

107/107

</td>
</tr>
</tbody>
</table>
</div>

<p align="center"><img src="docs/v0.2/figures/polished/fig1-integrated-h320-bound.svg" alt="Original V7 integrated H320 numerical bound" width="820"></p>

<p align="center"><em>Figure 4. Original V7 historical numerical evaluation, not a canonical security proof.</em></p>

<p align="center"><img src="docs/v0.2/figures/cp10/fig-v7-maxima.svg" alt="Magnified V7 maximum conditional estimates" width="820"></p>

<p align="center"><em>Figure 5. Magnified V7 maxima and the conditional ceiling; the axis is intentionally truncated.</em></p>

Exact conservative enclosure:

$$
\frac{59865457394298}{10^{20}}\leq U_{V7}\leq\frac{59865457394299}{10^{20}}<6\times10^{-7}.
$$

The historical restricted A1-R candidate states

$$
\mathrm{Adv}_{A1\text{-}R}(2^{128})\leq6\times10^{-7}<1/8<1/2.
$$

It requires the registered ideal SHA-256/SHA-512 oracle model, independent uniform seeds, preassigned keys, disjoint non-reused trees, distinct leaf inputs, no prior disclosure, seed-independent initial public and auxiliary data except derived root labels, no oracle-dependent advice, and a specification-conformant verifier. Applicability to canonical A1, production seeds, concrete SHA-2 and the complete verifier is not established.

<p align="center"><img src="docs/v0.2/figures/cp10/fig-a1r-probability.svg" alt="Conditional restricted ceiling and probability thresholds" width="820"></p>

<p align="center"><em>Figure 6. Restricted conditional probability ceiling versus the commitment and global thresholds. Not a canonical A1–A4 bound.</em></p>

### 3.6. Mathematical finalization: structural and conditional results

**Classical metadata.** If $Y=f(X,Z)$ deterministically, $P_{\mathrm{guess}}(Y\mid Z)\geq P_{\mathrm{guess}}(X\mid Z)$. For classical metadata $M_{\mathrm{meta}}$ with at most $m$ possible values,

$$
P_{\mathrm{guess}}(X\mid Z,M_{\mathrm{meta}})\leq m P_{\mathrm{guess}}(X\mid Z).
$$

Equivalently, $\widetilde H_\infty(X\mid Z,M_{\mathrm{meta}})\geq\widetilde H_\infty(X\mid Z)-\log_2m$. This is not a quantum-side-information theorem.

**Event transfer and common simulation.** Under a correctly distributed common coupling and event inclusion $W_{\mathrm{can}}\cap B^c\subseteq W_{\mathrm{res}}$,

$$
\Pr(W_{\mathrm{can}})\leq\Pr(W_{\mathrm{res}})+\Pr(B).
$$

$$
U_i=\min(1,\delta_i+e_i+\sum_j b_{ij}),\qquad \Pr(\bigcap_j E_j)\leq\min_j\Pr(E_j).
$$

#### 3.6.1. Conditional event transfer and common simulation

<p align="center"><img src="docs/v0.2/figures/cp10/fig-conditional-event-transfer.svg" alt="Conditional event inclusion in a common probability space" width="820"></p>

<p align="center"><em>Figure 6a. Schematic event inclusion; areas are not probabilities.</em></p>

<p align="center"><img src="docs/v0.2/figures/cp10/fig-common-simulation.svg" alt="Conditional common-simulation composition" width="820"></p>

<p align="center"><em>Figure 6b. Composition under a justified common simulation; unknown terms remain unknown.</em></p>

The shared simulation gap is counted once only for an actually common simulation. Unknown terms are not zero. The historical exact residual ceiling is

$$
\frac12-U_{V7}^{\mathrm{upper}}=\frac{49999940134542605701}{10^{20}}.
$$

The remaining canonical contributions must be independently bounded strictly below this ceiling where the transfer applies.

**Independent reference acceptance.** In its own independent ideal-oracle experiment,

$$
\Pr[\mathrm{Accept}]\leq T\left(q\sqrt{10/M}+1/\sqrt M\right)^2.
$$

Independence from initial public labels and correct query accounting are required. Transfer to the shared BQS oracle remains open.

**Structural projection and injectivity.** For the registered encoding and valid objects,

$$
P_i(E(x))=x_i,\qquad D(E(x))=x,\qquad E(x)=E(y)\Rightarrow x=y.
$$

These statements concern encodings and designated fields, not hash injectivity.

#### 3.6.2. Serialization and projection identities

<p align="center"><img src="docs/v0.2/figures/cp10/fig-serialization-projection.svg" alt="Fixed-field projection and serialization identity" width="820"></p>

<p align="center"><em>Figure 6c. Generic structural projection, not a claim of hash injectivity.</em></p>

### 3.7. CP9 formal structural verification

<div align="center">
<table align="center">
<thead>
<tr>
<th align="center">

Frozen Lean module

</th>
<th align="center">

Recorded declarations

</th>
</tr>
</thead>
<tbody>
<tr>
<td align="center">

A1Inc.R2

</td>
<td align="center">

8

</td>
</tr>
<tr>
<td align="center">

RustCommit

</td>
<td align="center">

20

</td>
</tr>
<tr>
<td align="center">

BQSAMV2Serialization

</td>
<td align="center">

22

</td>
</tr>
<tr>
<td align="center">

AuthorizationHistory

</td>
<td align="center">

34

</td>
</tr>
<tr>
<td align="center">

ScopedAuthorizationBinding

</td>
<td align="center">

24

</td>
</tr>
<tr>
<td align="center">

**Total**

</td>
<td align="center">

**108**

</td>
</tr>
</tbody>
</table>
</div>

<p align="center"><img src="docs/v0.2/figures/cp10/fig-cp9-formal.svg" alt="Machine-checked structural declarations by Lean module" width="820"></p>

<p align="center"><em>Figure 7. Five frozen Lean modules and their recorded declaration inventory.</em></p>

The models establish structural acceptance implications, refinement of modeled computation, serialization left inverses, monotone histories and scoped authorization/message consistency under explicit premises. They include counterexamples to insufficient hypotheses. The structural A1 inclusion links accepted modeled BQS witnesses to accepted H320 openings; it is not a quantitative opening-probability proof. The 108 declarations and 108 axiom inventories are not 108 independent cryptographic security proofs or machine-checked semantics of actual Rust execution.

Sources: [CP9 formal sources and checker evidence](analysis/v0.2/cp9/) · [frozen reference copies](analysis/v0.2/math-finalization-008/formal/) · [formal report](docs/v0.2/publication/CP9-FORMAL-VERIFICATION.md) · [quantitative assessment](docs/v0.2/publication/CP9-QUANTITATIVE-SECURITY.md).

## 4. Abstract

BQS studies post-quantum Bitcoin authorization with a target of 128 bits of quantum-query complexity. Native 320 is an experimental consensus-change architecture using standardized SLH-DSA-SHA2-256s and H320 commitments; Shield V0.3.1 is a separate offline synthetic-fixture risk and migration-planning prototype. CP8 recorded isolated native node-level authorization and bounded chainstate observations. CP9 formalized structural obligations. CP10 implements exact mathematical arithmetic and diagnostic state models in Rust, with a separate C++ reference suite. The resulting research platform provides a foundation for further mathematical qualification, protocol refinement and Bitcoin integration.

## 5. Research objectives and evidence convention

$$
\boxed{\mathrm{QSEC}_{50}=\log_2\inf\{Q:\mathrm{Adv}(Q)\geq1/2\}}
$$

The target is $\mathrm{QSEC}_{50}\geq128$. A sufficient strict criterion is $\mathrm{Adv}(2^{128})<1/2$ for the specified canonical experiment. Total query accounting includes precomputation and parallel queries in the registered units. A mathematical bound, idealized Grover-iteration count, physical resource estimate and measured execution time are different quantities.

<div align="center">
<table align="center">
<thead>
<tr>
<th align="center">

Evidence label

</th>
<th align="center">

Meaning

</th>
</tr>
</thead>
<tbody>
<tr>
<td align="center">

Structural / formal

</td>
<td align="center">

Established within the named abstract model

</td>
</tr>
<tr>
<td align="center">

Conditional

</td>
<td align="center">

Requires explicitly stated mathematical hypotheses

</td>
</tr>
<tr>
<td align="center">

Numerical / derived

</td>
<td align="center">

Arithmetic under stated model parameters

</td>
</tr>
<tr>
<td align="center">

Measured / recorded

</td>
<td align="center">

Scoped experiment or archived execution log

</td>
</tr>
<tr>
<td align="center">

OPEN / UNKNOWN

</td>
<td align="center">

Not established; no implicit zero contribution

</td>
</tr>
</tbody>
</table>
</div>

Historical logs are not independent reruns. No count of assertions or declarations is a security score.

## 6. Threat model

<div align="center">
<table align="center">
<thead>
<tr>
<th align="center">

Profile

</th>
<th align="center">

Experiment

</th>
<th align="center">

Qualification

</th>
</tr>
</thead>
<tbody>
<tr>
<td align="center">

A1

</td>
<td align="center">

Pre-disclosure

</td>
<td align="center">

OPEN

</td>
</tr>
<tr>
<td align="center">

A1-R

</td>
<td align="center">

Restricted target-designated pre-disclosure

</td>
<td align="center">

Conditional

</td>
</tr>
<tr>
<td align="center">

A2

</td>
<td align="center">

Post-disclosure

</td>
<td align="center">

OPEN

</td>
</tr>
<tr>
<td align="center">

A3

</td>
<td align="center">

Adaptive classical signing

</td>
<td align="center">

OPEN

</td>
</tr>
<tr>
<td align="center">

A4

</td>
<td align="center">

Multi-user and key/root reuse

</td>
<td align="center">

OPEN

</td>
</tr>
</tbody>
</table>
</div>

Conventional Bitcoin outputs are not protected by BQS Native. Canonical success concerns an accepted witness for a transaction the owner never authorized, in the specified experiment. Authorization, actual signing and disclosure are distinct events. A4 retains reuse in its experiment even when a proposed lifecycle policy prohibits it. See [security definitions](analysis/mathematics/SECURITY-DEFINITIONS-V0.7.md) and [V0.2 objective](analysis/v0.2/BQS-SECURITY-OBJECTIVE-V0.2.md).

## 7. Fireblocks PQB baseline and current-consensus research

The historical baseline uses Fireblocks PQB at [e99da3d2ed5d7e248bfdadb6f935ca837214572d](https://github.com/fireblocks-labs/pqb/tree/e99da3d2ed5d7e248bfdadb6f935ca837214572d). CP1 reproduced its published arithmetic and CP2 exercised selected isolated interpreter fixtures. The historical nominal arithmetic uses $p\approx2^{-45.4259}$ and the registered multiplicities:

$$
\mathrm{SEC}=3(-\log_2p)-\log_2(6\cdot12\cdot4)\approx128.10765,\qquad \mathrm{QSEC}_{\mathrm{nominal}}\approx64.05383.
$$

The nominal ~64-bit quantum result belongs to that historical model, not a general impossibility bound for current-consensus Bitcoin. The reported owner GPU cost is an estimate, not a reproduced benchmark. The bounded current-consensus research family motivated the Native track but did not close all alternatives.

See [baseline analysis](analysis/baseline/BASELINE.md) and the [original technical report](docs/report/BQS-TECHNICAL-REPORT.md). No new comparison or attack execution is claimed in this update.

## 8. BQS Native 320 architecture

Native is an experimental witness-v3 consensus-change proposal, not a new signature primitive. Its primary profile uses 40-byte commitments, SLH-DSA-SHA2-256s and BQSAM v2. There is no internal elliptic-curve authorization path in this profile.

$$
H_{320}(t,d)=\mathrm{Trunc}_{320}(\mathrm{SHA512}(|t|_8\parallel t\parallel d)).
$$

The transaction-context digest is a separate full-width SHA-512 value. The historical specification uses distinct leaf and branch tags and lexicographically sorted branch children. Maximum depth 32 and the experimental 33,000-byte witness cap are BQS profile parameters, not universal Bitcoin limits.

<div align="center">
<table align="center">
<thead>
<tr>
<th align="center">

Component

</th>
<th align="center">

Scope

</th>
</tr>
</thead>
<tbody>
<tr>
<td align="center">

Rust cryptographic wrapper and experimental verifier

</td>
<td align="center">

Implemented research source

</td>
</tr>
<tr>
<td align="center">

C++ interpreter and node integration

</td>
<td align="center">

Experimental CP8.4–CP8.5 evidence

</td>
</tr>
<tr>
<td align="center">

Regtest block and bounded chainstate observations

</td>
<td align="center">

Recorded, limited

</td>
</tr>
<tr>
<td align="center">

Full L4, standard relay, automatic reorg, cache and guards

</td>
<td align="center">

Qualification pending

</td>
</tr>
<tr>
<td align="center">

Production generation, lifecycle and authority

</td>
<td align="center">

Qualification pending

</td>
</tr>
</tbody>
</table>
</div>

See [`bqs-native`](crates/bqs-native/), [`bqs-pqcrypto`](crates/bqs-pqcrypto/) and [CP8 native integration](docs/v0.2/publication/CP8-NATIVE-INTEGRATION.md).

## 9. Signature and transaction binding

The primary FIPS 205 profile has $n=32$ bytes, $h=64$, $d=8$, $a=14$, $k=22$, $w=16$ and WOTS length 67. Public key size is 64 bytes:

$$
|\mathrm{SIG}|=32[1+22(1+14)+64+8\cdot67]=29,792\ \text{bytes}.
$$

The historical 138-byte BQSAM v2 message binds versioned domain, algorithm, binding flags, context, input index and leaf commitment. The bound-field projection covers transaction version, locktime, input outpoints, spent values and scripts, sequences and outputs. Witnesses and scriptSigs are intentionally excluded. Structural serialization injectivity is distinct from digest binding. BQSAM v2 does not bind a chain identifier; cross-domain replay research remains open. No FIPS module validation is claimed.

## 10. Shared context and validation scaling

CP8A uses a shared immutable transaction context rather than re-parsing the complete transaction per input. For the archived 16-input family, parsed bytes decrease from 7,667,872 to 479,242.

$$
7,667,872/479,242=16,\qquad 1-1/16=93.75\%.
$$

<p align="center"><img src="docs/report/assets/charts/context-scaling.svg" alt="CP8A shared transaction-context scaling" width="820"></p>

<p align="center"><em>Figure 8. Historical operation-count scaling. This is not a 16× measured validation speedup.</em></p>

The C ABI requires live handles and valid caller-owned pointers. Actual node cache isolation, context ownership, resource limits, startup guards and concurrency remain unqualified.

## 11. BQS Shield V0.3.1

Shield is a separate offline Rust prototype for synthetic fixtures. It classifies recognized script templates, indexes disclosed-key evidence, identifies reuse, evaluates conditional risk and produces migration estimates. It does not sign or broadcast transactions in the tested scope. Conservation of value is checked in the supported planning model:

$$
\sum_i v_i=\sum_j v'_j+\mathrm{fee}.
$$

Historical CP8E records 57 active Shield regression tests. In the historical c12 test, 274 of 300 synthetic scenarios produced accepted plans, including 79 partial migrations with valid change. These are planning outputs, not spendable transactions or production readiness.

<p align="center"><img src="docs/report/assets/charts/shield-scaling.svg" alt="Historical CP7 Shield scaling" width="820"></p>

<p align="center"><em>Figure 9. Original CP7 benchmark; not a benchmark of the later V0.3.1 policy.</em></p>

See [`bqs-shield`](crates/bqs-shield/) and [research limitations](docs/release/RESEARCH-LIMITATIONS.md).

## 12. Quantum commitment analysis

The original V0.1/V0.2 report compares H160, H256 and H320 in an idealized uniform-target search experiment. Its iteration exponents are distinct from primitive query bounds or full-authorization security. In the original small-success-fraction model, $p=T/2^b$:

$$
q_{50}\approx\frac{\pi}{8\sqrt{p}},\qquad \log_2q_{50}\approx\frac{b-\log_2T}{2}+\log_2(\pi/8).
$$

<div align="center">
<table align="center">
<thead>
<tr>
<th align="center">

Targets

</th>
<th align="center">

H160

</th>
<th align="center">

H256

</th>
<th align="center">

H320

</th>
</tr>
</thead>
<tbody>
<tr>
<td align="center">

1

</td>
<td align="center">

78.65

</td>
<td align="center">

126.65

</td>
<td align="center">

158.65

</td>
</tr>
<tr>
<td align="center">

$2^{10}$

</td>
<td align="center">

73.65

</td>
<td align="center">

121.65

</td>
<td align="center">

153.65

</td>
</tr>
<tr>
<td align="center">

$2^{20}$

</td>
<td align="center">

68.65

</td>
<td align="center">

116.65

</td>
<td align="center">

148.65

</td>
</tr>
<tr>
<td align="center">

$2^{30}$

</td>
<td align="center">

63.65

</td>
<td align="center">

111.65

</td>
<td align="center">

143.65

</td>
</tr>
<tr>
<td align="center">

$2^{40}$

</td>
<td align="center">

58.65

</td>
<td align="center">

106.65

</td>
<td align="center">

138.65

</td>
</tr>
</tbody>
</table>
</div>

These are the archived idealized log₂ iteration estimates, not measured attack work.

<p align="center"><img src="docs/report/assets/charts/commitment-search.svg" alt="Historical idealized commitment search comparison" width="820"></p>

<p align="center"><em>Figure 10. Original idealized iteration estimates at 50% success. Not a measured attack cost or a full BQS proof.</em></p>

The independent reference acceptance bound in section 3.6 is a separate result. Target distributions, auxiliary information, query units, shared computation and the actual verifier matter. The native H320 profile is not by itself a canonical security theorem.

## 13. Signature proof margin and repeated signing

CP4B's historical analysis includes the isolated expression

$$
B_{UD}(q)=\frac{12wq}{2^{128}},\qquad w=16.
$$

At the expression's query value $q=2^{128}$ this equals 192 and is vacuous as a probability bound. The following are the archived formula thresholds. These are not proven SLH-DSA security levels, constructive attacks or an impossibility theorem.

<div align="center">
<table align="center">
<thead>
<tr>
<th align="center">

Evaluated expression

</th>
<th align="center">

log₂(q) at 1/2

</th>
<th align="center">

log₂(q) at 1/8

</th>
</tr>
</thead>
<tbody>
<tr>
<td align="center">

SM-UD with w

</td>
<td align="center">

119.415

</td>
<td align="center">

117.415

</td>
</tr>
<tr>
<td align="center">

Selected explicit partial sum

</td>
<td align="center">

119.407

</td>
<td align="center">

117.413

</td>
</tr>
<tr>
<td align="center">

Hypothetical partial sum without SM-UD

</td>
<td align="center">

123.178

</td>
<td align="center">

122.178

</td>
</tr>
</tbody>
</table>
</div>

<p align="center"><img src="docs/v0.2/figures/polished/fig6-cp4-proof-thresholds.svg" alt="SLH-DSA proof-route thresholds" width="820"></p>

<p align="center"><em>Figure 11. Historical CP4B expression thresholds. Primitive-query conversion and unresolved terms prevent full qualification.</em></p>

The CP4A architecture-change recommendation is superseded by the [CP4B review addendum](analysis/v0.2/cp4b/CP4A-REVIEW-ADDENDUM.md). The V5/V6 FORS covering calculations remain historical conditional occupancy-model evidence; they do not establish signature security under adaptive multi-user access. The full SLH-DSA quantum security theorem at actual parameters, quantum lifting, query conversion and SHA-2 instantiation remain open.

## 14. Exposure stages, entropy and composition

### 14.1. Seven abstract lifecycle invariants

<div align="center">
<table align="center">
<thead>
<tr>
<th align="center">

ID

</th>
<th align="center">

Invariant

</th>
</tr>
</thead>
<tbody>
<tr>
<td align="center">

I1

</td>
<td align="center">

Distinct immutable generation identity

</td>
</tr>
<tr>
<td align="center">

I2

</td>
<td align="center">

At most one reserved occurrence per logical key

</td>
</tr>
<tr>
<td align="center">

I3

</td>
<td align="center">

Restore retains original generation identity

</td>
</tr>
<tr>
<td align="center">

I4

</td>
<td align="center">

Recorded disclosure is monotone

</td>
</tr>
<tr>
<td align="center">

I5

</td>
<td align="center">

Consistency with controlling model history

</td>
</tr>
<tr>
<td align="center">

I6

</td>
<td align="center">

Prior matching approval and request for synthetic completion

</td>
</tr>
<tr>
<td align="center">

I7

</td>
<td align="center">

Uncertainty cannot silently become qualified

</td>
</tr>
</tbody>
</table>
</div>

$$
I(S_0)\land(\forall S,S': I(S)\land\mathrm{Transition}(S,S')\Rightarrow I(S'))\Rightarrow\forall S\in\mathrm{Reachable}(S_0):I(S).
$$

#### 14.1.1. Inductive invariant preservation

<p align="center"><img src="docs/v0.2/figures/cp10/fig-lifecycle-invariant-preservation.svg" alt="Inductive invariant preservation across abstract states" width="820"></p>

<p align="center"><em>Figure 11a. Inductive preservation in the specified abstract transition system.</em></p>

<div align="center">
<table align="center">
<thead>
<tr>
<th align="center">

Depth-four exploration

</th>
<th align="center">

C++

</th>
<th align="center">

Rust

</th>
</tr>
</thead>
<tbody>
<tr>
<td align="center">

Unique reached states

</td>
<td align="center">

742

</td>
<td align="center">

Not separately counted

</td>
</tr>
<tr>
<td align="center">

Candidate transitions

</td>
<td align="center">

19,680

</td>
<td align="center">

4,008

</td>
</tr>
<tr>
<td align="center">

Accepted checks

</td>
<td align="center">

3,200

</td>
<td align="center">

1,134

</td>
</tr>
<tr>
<td align="center">

Observed violations

</td>
<td align="center">

0

</td>
<td align="center">

0

</td>
</tr>
</tbody>
</table>
</div>

<p align="center"><img src="docs/v0.2/figures/cp10/fig-lifecycle-exploration.svg" alt="Bounded C++ and Rust lifecycle model exploration" width="820"></p>

<p align="center"><em>Figure 12. Different state projections and traversal methods; counts are not equivalence or performance measures.</em></p>

### 14.2. Finite synthetic admission model

Under the registered independent uniform proposal-tape experiment, fixed schedule, positive cap and registry assumptions,

$$
C_{\mathrm{complete}}=\prod_{j=0}^{K-1}\left(1-(j/N)^A\right),\qquad P_{\mathrm{abort}}=1-C_{\mathrm{complete}}.
$$

Conditional on completion, each ordered distinct tuple has probability $1/(N)_K$. For a suitable conditional upper bound $b$, adverse-abort accounting is $1-C_{\mathrm{complete}}+C_{\mathrm{complete}}b$; an exact completion probability or justified lower endpoint is required.

The archived synthetic experiment uses $N=4,K=3,A=2$ and yields $C_{\mathrm{complete}}=45/64=0.703125$.

<p align="center"><img src="docs/v0.2/figures/cp10/fig-admission.svg" alt="2880 completed and 1216 aborted synthetic proposal sequences" width="820"></p>

<p align="center"><em>Figure 13. 4,096 enumerated sequences in both archived models; 2,880 completed and 1,216 aborted. This is a synthetic finite probability model, not a production key-generation result.</em></p>

Rust enforces terminal exhaustion; the original C++ registry permits another call after exhaustion. The difference is intentional and is not claimed as exact semantic equivalence. Actual persistent terminality and trusted nonforking authority remain unqualified. The provisional $2^{16}$ signing policy is advisory, not consensus enforced or a proven security threshold.

## 15. Experimental comparison with Fireblocks PQB

<div align="center">
<table align="center">
<thead>
<tr>
<th align="center">

Parameter

</th>
<th align="center">

Fireblocks PQB historical baseline

</th>
<th align="center">

BQS Native 320

</th>
</tr>
</thead>
<tbody>
<tr>
<td align="center">

Quantum security

</td>
<td align="center">

~64 nominal bits in reported/reproduced model

</td>
<td align="center">

≥128-bit development objective

</td>
</tr>
<tr>
<td align="center">

Commitment width

</td>
<td align="center">

160 bits

</td>
<td align="center">

320 bits

</td>
</tr>
<tr>
<td align="center">

Architecture

</td>
<td align="center">

Hash puzzles

</td>
<td align="center">

SLH-DSA + H320

</td>
</tr>
<tr>
<td align="center">

Historical owner computation

</td>
<td align="center">

~USD 3 GPU estimate, not reproduced

</td>
<td align="center">

540 ms CPU signing median (CP6)

</td>
</tr>
<tr>
<td align="center">

Historical transaction fixture

</td>
<td align="center">

1,508 vB

</td>
<td align="center">

7,591 vB

</td>
</tr>
<tr>
<td align="center">

Consensus change

</td>
<td align="center">

Not required by examined PQB design

</td>
<td align="center">

Required for Native

</td>
</tr>
<tr>
<td align="center">

Repeated signing

</td>
<td align="center">

Exposure-sensitive model

</td>
<td align="center">

Signature primitive supports signing; lifecycle proof open

</td>
</tr>
<tr>
<td align="center">

License

</td>
<td align="center">

MIT per pinned baseline

</td>
<td align="center">

MIT for BQS-owned material; third-party notices apply

</td>
</tr>
</tbody>
</table>
</div>

<p align="center"><img src="docs/report/assets/charts/transaction-size.svg" alt="Historical transaction size fixtures" width="820"></p>

<p align="center"><em>Figure 14. Historical, distinct transaction fixtures. The two architectures do not use identical consensus rules. No directly measured economic or security improvement is claimed.</em></p>

## 16. Benchmarks and test evidence

<div align="center">
<table align="center">
<thead>
<tr>
<th align="center">

Historical isolated measurement

</th>
<th align="center">

Recorded value

</th>
</tr>
</thead>
<tbody>
<tr>
<td align="center">

CP5 key generation median

</td>
<td align="center">

37.9 ms

</td>
</tr>
<tr>
<td align="center">

CP5 signing median

</td>
<td align="center">

594.7 ms

</td>
</tr>
<tr>
<td align="center">

CP6 signing median

</td>
<td align="center">

540 ms

</td>
</tr>
<tr>
<td align="center">

CP5 verification median

</td>
<td align="center">

0.666 ms

</td>
</tr>
<tr>
<td align="center">

CP8E shared-context verification per input

</td>
<td align="center">

0.599–0.621 ms

</td>
</tr>
<tr>
<td align="center">

CP6 Schnorr comparator

</td>
<td align="center">

0.045 ms

</td>
</tr>
</tbody>
</table>
</div>

These timings are historical isolated measurements, not network-wide validation or DoS qualification.

### 16.1. C++ mathematical reference suite

<div align="center">
<table align="center">
<thead>
<tr>
<th align="center">

Component

</th>
<th align="center">

Recorded assertions

</th>
</tr>
</thead>
<tbody>
<tr>
<td align="center">

Exact budget

</td>
<td align="center">

11/11

</td>
</tr>
<tr>
<td align="center">

Probability bounds

</td>
<td align="center">

12/12

</td>
</tr>
<tr>
<td align="center">

Lifecycle model

</td>
<td align="center">

20/20

</td>
</tr>
<tr>
<td align="center">

Synthetic admission

</td>
<td align="center">

12/12

</td>
</tr>
<tr>
<td align="center">

Structural layout

</td>
<td align="center">

87/87

</td>
</tr>
<tr>
<td align="center">

**Total**

</td>
<td align="center">

**142/142**

</td>
</tr>
</tbody>
</table>
</div>

<p align="center"><img src="docs/v0.2/figures/cp10/fig-cpp-reference.svg" alt="142 C++ reference assertions" width="820"></p>

<p align="center"><em>Figure 15. Five executable C++20/GMP reference components. The layout total includes 71 structural projections and 16 malformed-input checks.</em></p>

The five programs were independently reproduced during earlier supervisor review and freshly re-executed from this selected publication tree; all 142 assertions passed again. Full case-by-case equivalence with the final Rust source remains open.

### 16.2. Rust CP10 diagnostic software

<div align="center">
<table align="center">
<thead>
<tr>
<th align="center">

Milestone

</th>
<th align="center">

Workspace tests

</th>
<th align="center">

Scope

</th>
</tr>
</thead>
<tbody>
<tr>
<td align="center">

Baseline

</td>
<td align="center">

82/82

</td>
<td align="center">

Historical

</td>
</tr>
<tr>
<td align="center">

Session 1

</td>
<td align="center">

94/94

</td>
<td align="center">

Mathematical foundation

</td>
</tr>
<tr>
<td align="center">

Session 2

</td>
<td align="center">

108/108

</td>
<td align="center">

Lifecycle and admission

</td>
</tr>
<tr>
<td align="center">

Session 3 / R1

</td>
<td align="center">

112/112

</td>
<td align="center">

Journal and synthetic recovery

</td>
</tr>
<tr>
<td align="center">

Session 3 / R2

</td>
<td align="center">

121/121

</td>
<td align="center">

Portable codec + boundary tests

</td>
</tr>
</tbody>
</table>
</div>

R2 recorded 39/39 unique `bqs-math` tests (38 unit/integration + one compile-fail doctest), zero final failures or ignored tests, clean crate formatting and Clippy, and unchanged Cargo.lock from accepted Session 1. The first boundary-test harness attempt and pre-format check failed and were corrected; they are not concealed as first-attempt successes. Workspace-wide rustfmt has pre-existing unrelated failures. The final workspace test log provides compilation evidence; a separate final `cargo check --workspace` log was not delivered. Rust was not independently rerun by the publication preparer.

Sources: [final test inventory](analysis/v0.2/cp10/evidence/test-results.json) · [workspace log](analysis/v0.2/cp10/evidence/workspace-test.log) · [command exits](analysis/v0.2/cp10/evidence/exit-status.txt).

## 17. Research and engineering milestones

### 17.1. Experimental native node-level PoC (CP8)

Recorded CP8.4/CP8.5 experiments used a modified Bitcoin Core v32.1 node in isolated regtest. A synthetic BQS-authorized transaction was confirmed at block level and state was compared after restart and controlled branch replacement. The CP8.4 fixture measures 30,003 bytes, 30,285 weight units and 7,572 vB. Local relay policy still rejected the experimental spend as nonstandard. Diagnostic codes and context counters are observations, not proofs of memory safety or chainstate correctness.

$$
H_{\mathrm{UTXO}}^{\mathrm{before}}=H_{\mathrm{UTXO}}^{\mathrm{after}}
$$

The equality is an observed digest comparison in a bounded experiment. Automatic competing-chain reorganization, cache qualification, guard coverage, upstream tag authentication and independent binary reproducibility remain open. See [native report](docs/v0.2/publication/CP8-NATIVE-INTEGRATION.md) and [scientific boundaries](docs/v0.2/publication/CP8-SCIENTIFIC-BOUNDARIES.md).

### 17.2. CP10 diagnostic implementation

The isolated `bqs-math` crate implements typed identities, exact rational arithmetic, conditional composition, uncertainty, synthetic lifecycle/admission, transactional journal, simulated interruptions, authority-dependent recovery and a portable diagnostic fixture codec. The codec's BQSD v1 format checks version, lengths, tags, indices and collection limits. Decoding is structural only; a trusted reference state is required by the recovery model. No production FFI or durable key store is introduced.

<p align="center"><img src="docs/v0.2/figures/cp10/fig-diagnostic-scope.svg" alt="Diagnostic module relationships and separate recovery authority" width="820"></p>

<p align="center"><em>Figure 16. Diagnostic component relationships; no production storage or authorization interface is implied.</em></p>

<div align="center">
<table align="center">
<thead>
<tr>
<th align="center">

Initial requirement classification

</th>
<th align="center">

Count

</th>
</tr>
</thead>
<tbody>
<tr>
<td align="center">

Diagnostic-ready

</td>
<td align="center">

16

</td>
</tr>
<tr>
<td align="center">

Owner-conditional

</td>
<td align="center">

3

</td>
</tr>
<tr>
<td align="center">

Assurance-blocked

</td>
<td align="center">

5

</td>
</tr>
<tr>
<td align="center">

Mathematical-blocked

</td>
<td align="center">

1

</td>
</tr>
</tbody>
</table>
</div>

<p align="center"><img src="docs/v0.2/figures/cp10/fig-cp10-readiness.svg" alt="Original CP10 classification of 25 requirements" width="820"></p>

<p align="center"><em>Figure 17. Original readiness matrix, not a current project-completion percentage.</em></p>

CB1 establishes the scoped diagnostic codec build milestone. Further development focuses on independent CP10 qualification, case-level reference mapping, restart and durability validation, and production integration.

## 18. Reproducibility and software provenance

The public update preserves the previously published history. The active Rust workspace has four members (`bqs-pqcrypto`, `bqs-native`, `bqs-shield`, `bqs-math`). Historical C++ and Rust reference sources are kept in `analysis/` and `scripts/` using the public path convention. Frozen copies are byte-identical to the selected research archive members; a superseded Shield source is explicitly historical and not part of the workspace. The full upstream Bitcoin Core checkout, nested delivery archives, build caches, private operational records and intermediate task reports are not included.

The source inputs for this update are the consolidated R2 build input (SHA-256 `80b0dd0fb2580695a2d4200cd8b783bbf9e76ad25dd4cb519077527fbc81ab95`) and CB1 delta (SHA-256 `884b24f90156a84c0169f878441db3f56ee29c7ae460f9b496ae081bd7446dc9`). Historical manifests retain their original scope. The [CP10 public-update manifest](docs/manifests/PUBLIC-UPDATE-MANIFEST-V0.2-CP10.sha256) covers the selected overlay files, not every historical file in the repository.

The V0.1 RC1 historical source revision `824b500` and release history are retained. See [historical provenance](docs/REPOSITORY-LAYOUT.md), [third-party notices](docs/THIRD_PARTY_NOTICES.md), [original release reproducibility guide](docs/release/REPRODUCIBILITY-GUIDE.md) and [CP10 figure data and source](docs/v0.2/figures/cp10/).

## 19. Development roadmap and scientific qualification

<div align="center">
<table align="center">
<thead>
<tr>
<th align="center">

Remaining workstream

</th>
<th align="center">

Status

</th>
</tr>
</thead>
<tbody>
<tr>
<td align="center">

Concrete Lemma K, H320/shared-oracle and public-view applicability

</td>
<td align="center">

OPEN

</td>
</tr>
<tr>
<td align="center">

Sufficient quantitative signature theorem for canonical A2–A4

</td>
<td align="center">

OPEN

</td>
</tr>
<tr>
<td align="center">

Complete canonical event coverage and exceptional-event accounting

</td>
<td align="center">

OPEN

</td>
</tr>
<tr>
<td align="center">

Independent CP10 requirement and C++/Rust case-level qualification

</td>
<td align="center">

PENDING

</td>
</tr>
<tr>
<td align="center">

Owner decisions D2–D6 / D7

</td>
<td align="center">

OPEN / BLOCKING

</td>
</tr>
<tr>
<td align="center">

Real entropy, durable nonforking authority, erasure and verifier refinement

</td>
<td align="center">

QUALIFICATION PENDING

</td>
</tr>
<tr>
<td align="center">

Native production integration, independent review and deployment

</td>
<td align="center">

QUALIFICATION PENDING

</td>
</tr>
</tbody>
</table>
</div>

<p align="center"><img src="docs/v0.2/figures/cp10/fig-proof-closure.svg" alt="Three unresolved mathematical proof dependencies" width="820"></p>

<p align="center"><em>Figure 18. Mathematical closure dependencies; none of the three groups is qualified by the diagnostic build.</em></p>

The fundamental proof obligations are detailed in the [closure gate](analysis/v0.2/math-finalization-008/BQS-FUNDAMENTAL-PROOF-CLOSURE-GATE.md). The current-consensus alternative track remains separate.

**Scientific qualification.** The architecture remains KEEP-CONDITIONAL. Canonical 128-bit security, independent cryptographic review and final CP10 acceptance remain development and qualification objectives.

**Experimental integration.** BQS Native is evaluated in isolated regtest environments. Standard Bitcoin nodes do not enforce its experimental authorization rules. Until deployment qualification is complete, use synthetic fixtures only and do not fund experimental outputs.

## 20. References

- [Fireblocks PQB](https://github.com/fireblocks-labs/pqb), historical pinned baseline.
- [NIST FIPS 205, Stateless Hash-Based Digital Signature Standard](https://csrc.nist.gov/pubs/fips/205/final).
- [NIST FIPS 204, Module-Lattice-Based Digital Signature Standard](https://csrc.nist.gov/pubs/fips/204/final).
- [Hülsing and Kudinov, Recovering the Tight Security Proof of SPHINCS+ (2022/346)](https://eprint.iacr.org/2022/346).
- [A Tight Security Proof for SPHINCS+, Formally Verified (2024/910)](https://eprint.iacr.org/2024/910).
- [Historical CP4B literature candidate (2026/632)](https://eprint.iacr.org/2026/632), as discussed in the archived review.
- [Chung, Fehr, Huang and Liao, On the Compressed-Oracle Technique](https://arxiv.org/abs/2010.11658).
- [Dubhashi and Ranjan, Balls and Bins: A Study in Negative Dependence](https://www.brics.dk/RS/96/25/).
- [Historical V0.1 release evidence](https://github.com/azenyxx/Bitcoin-Quantum-Shield/tree/f5dfa7a77b8917d72b873947d343516db4eb9e94).

The references are inherited from the historical BQS research; this publication is not a fresh external literature audit. Concrete theorem applicability and all quoted source constants require the outstanding review.

## 21. Build, reproduce and contribute

From the repository root with the required toolchains and locked dependencies already available. Synthetic fixtures only.

```sh
# Verify this publication overlay (macOS)
shasum -a 256 -c docs/manifests/PUBLIC-UPDATE-MANIFEST-V0.2-CP10.sha256
# Linux: sha256sum -c docs/manifests/PUBLIC-UPDATE-MANIFEST-V0.2-CP10.sha256
cargo check --locked -p bqs-math
cargo test --locked -p bqs-math
cargo fmt -p bqs-math -- --check
cargo clippy --locked -p bqs-math --all-targets -- -D warnings
cargo test --locked --workspace
# C++20 + GMP/GMPXX development libraries and Python 3 required
python3 analysis/v0.2/math-finalization-008/cpp/runner/run.py
# Optional: reproduce the new academic SVG figures (matplotlib required)
python3 docs/v0.2/figures/cp10/generate_figures.py
```

On macOS, an existing Homebrew GMP installation may require `CPATH` / `LIBRARY_PATH` to point to its include/lib directories. Do not update the lockfile just to reproduce the archived build. `cargo fmt --all -- --check` has documented historical failures in unrelated files; the diagnostic crate has its own clean formatting gate. Historical CP4/CP8/CP9 manifests describe their original snapshots, not this overlay.

- [Consolidated mathematical baseline](analysis/v0.2/math-finalization-008/BQS-CONSOLIDATED-MATHEMATICAL-SPECIFICATION.md) · [Theorem register](analysis/v0.2/math-finalization-008/BQS-CONSTRUCTIVE-THEOREM-REGISTER.md) · [Public proof path map](analysis/v0.2/math-finalization-008/public-theorem-path-map.json)
- [CP10 research update](docs/v0.2/publication/CP10-RESEARCH-UPDATE.md) · [Diagnostic codec contract](docs/v0.2/publication/CP10-DIAGNOSTIC-CODEC-CONTRACT.md) · [C++ reference build](analysis/v0.2/math-finalization-008/cpp/BUILD.md)
- [V0.2 reproduction guide](docs/v0.2/REPRODUCTION-GUIDE-V0.2.md) · [Native suite guide](docs/release/REPRODUCIBILITY-GUIDE.md) · [Roadmap](docs/ROADMAP.md) · [Changelog](docs/CHANGELOG.md)
- [Contribution guidelines](docs/CONTRIBUTING.md) · [Security policy](docs/SECURITY.md) · [MIT license](LICENSE) · [Third-party notices](docs/THIRD_PARTY_NOTICES.md) · [Original owner attestation](docs/public/OWNER-ATTESTATION-B2.md)

## 22. Support the research

Bitcoin Quantum Shield is an open-source research initiative by Cyberdyne Systems. If you find this work valuable and would like to support continued development, mathematical research, reproducibility and independent security review, voluntary contributions are welcome.

**BTC mainnet:** `bc1qrxegtdynmn2rnhnu24gqvljlsxn83h5jhhwkk9`
