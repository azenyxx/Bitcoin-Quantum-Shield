# Bitcoin Quantum Shield (BQS) — V0.1 Research Release

**Cyberdyne Systems — Technical research report**  
**Public research release v0.1.0-research | December 2026 | Publication status: see [PUBLICATION-CLEARANCE-REPORT](docs/public/PUBLICATION-CLEARANCE-REPORT.md)**  
**Research objective: QSEC-50 ≥ 128 | Full-protocol proof qualification in progress.**

**Open-source research by Cyberdyne Systems · Rust / C++ / Python · [MIT](LICENSE)**

[Technical report](docs/report/BQS-TECHNICAL-REPORT.md) · [Architecture](docs/release/MASTER-ARCHITECTURE-V0.1.md) · [Evidence index](docs/audit/RESEARCH-EVIDENCE-INDEX-V3.md) · [Roadmap](docs/ROADMAP.md) · [Security](docs/SECURITY.md) · [Support the research](#22-support-the-research)

## 1. Research highlights

<div align="center">
<table align="center">
  <thead>
    <tr><th align="center">Research metric</th><th align="center">V0.1 result</th></tr>
  </thead>
  <tbody>
    <tr><td align="left">Primary quantum-query research objective</td><td align="right">128 bits</td></tr>
    <tr><td align="left">H320 idealized search exponent, one target</td><td align="right">158.65 bits</td></tr>
    <tr><td align="left">H320 idealized search exponent, 2^40 targets in a common domain</td><td align="right">138.65 bits</td></tr>
    <tr><td align="left">SLH-DSA-SHA2-256s signature</td><td align="right">29,792 bytes</td></tr>
    <tr><td align="left">Historical CPU signing median (CP6)</td><td align="right">540 ms</td></tr>
    <tr><td align="left">Native 320 synthetic spending example</td><td align="right">7,591 vB</td></tr>
    <tr><td align="left">Shield active regression tests (CP8E)</td><td align="right">57/57</td></tr>
  </tbody>
</table>
</div>

The H320 figures describe an idealized commitment-layer search model, not a full-authorization security guarantee. Native requires an experimental consensus change; Shield remains a synthetic-data research prototype.

## 2. V0.2 research milestone — H320 commitment security (experimental, December 2026)

**Objective.** Advance the QSEC-50 ≥ 128 quantum-query objective (Adv(2^128) < ½) for the BQS Native 320 commitment layer, without lowering it.

**Main results.** These are conditional paper proofs, candidates pending independent review:
- hidden-input and corrected multi-target (MT-K) QROM bounds;
- dependent Merkle security (T2);
- shared-SHA-512 domain separation (DS1–DS3);
- an averaged-predictability hybrid;
- a fourth-moment SLH-DSA key-generation entropy lemma (average conditional leaf min-entropy ≥ 369.80 bits, 369 certified; C = 274,943 static key-generation oracle evaluations);
- one integrated H320 theorem.

**Conditional A1-R result.** Assume random-oracle SHA-512/SHA-256, independent uniform seeds (A-SEED-IND), one preassigned key per leaf, no key or subtree reuse, pre-disclosure (no key, leaf, authentication path, signature or internal node disclosed), seed-independent initial public/auxiliary data and topology (except data derived from the published roots), no oracle-dependent advice, and the specification-conformant verifier. Then every adversary with Q = 2^128 total queries succeeds with probability **≤ 6 × 10^-7**, for T ≤ 2^40 roots, d ≤ 32 and up to 2^72 leaves. This envelope is theoretical, not network usage. A target-designated reduction applies the bound to a restricted class of the canonical A1 game.

**Mathematical Model V7.** 50/50 stress scenarios fall within the ⅛ commitment budget, decided in exact rational arithmetic (displayed logarithms are for reading only), and 107/107 checks pass.

**Verification Architecture V0.2-R1.** A hardened validator with:
- Proof Context Digests;
- pinned registries;
- an external, pinned trust policy;
- strict JSON parsing.

Regression results are 87/87 and 74/74. Canonical proof statuses are unchanged, and validator acceptance is not proof. No BQS cryptographic proof has yet been machine-checked.

**Open obligations.** Full-authorization qualification remains open. Independent review; post-disclosure A2–A4; T2-DUP (reuse and shared subtrees); production seed source; F-126; leakage; implementation conformance; real SHA-2 versus the random oracle; Bitcoin consensus and L4 (BLOCKED).

**Reproduce.** Run `python3 -B -I analysis/v0.2/cp2f/bqs_qsec_models_v7.py`, then the other checks in the [reproduction guide](docs/v0.2/REPRODUCTION-GUIDE-V0.2.md). Verify the current public tree with `shasum -a 256 -c docs/manifests/PUBLIC-RELEASE-MANIFEST-V0.2-CP4-R2.sha256`.

**Read more:** [V0.2 technical report](docs/v0.2/BQS-TECHNICAL-RESEARCH-REPORT-V0.2.md) · [Research summary](docs/v0.2/BQS-V0.2-RESEARCH-SUMMARY.md) · [Verification Map V0.2-R1 preview](analysis/formal-verification/v0.2-r1/preview/VERIFICATION-MAP-V0.2-R1-PREVIEW.md) · [Research artifacts](analysis/v0.2/) · [Publication clearance V0.2](docs/v0.2/publication/PUBLICATION-CLEARANCE-REPORT-V0.2.md)

## 3. V0.2 extended research update — H320 and CP4A–CP4E (December 2026)

**128-bit quantum-query security milestone achieved for restricted pre-disclosure A1-R under explicit assumptions.** The H320 analytical theorem remains a candidate for independent cryptographic review. The original V0.1 sections below are historical and retained intact.

### 3.1. Mathematical advances and conditional guarantees

The following equations summarize the frozen V0.2 results. Their complete statements, derivations, conditions, and corrections are in the [V0.2 technical report](docs/v0.2/BQS-TECHNICAL-RESEARCH-REPORT-V0.2.md) and [checkpoint research](analysis/v0.2/). All probabilities refer to the stated idealized experiments, not real-world deployment guarantees.

The primary objective is

$$QSEC_{50}=\log_2\inf\{Q:\mathrm{Adv}(Q)\geq 1/2\}.$$

A sufficient criterion for the target is $\mathrm{Adv}(2^{128})<1/2$. H320 uses $M=2^{320}$, with domain-separated truncated SHA-512 commitments and a separate full-width SHA-512 transaction-context digest.

**Corrected multi-target theorem (MT-K, CP2B-R1).** The recovery term conditions on the equality partition $K$ and auxiliary information $r$; $U$ is the hidden-input set.

$$\Pr[\mathrm{Win}]\le T\left((Q+T)\sqrt{10/M}+1/\sqrt M\right)^2+(1+2Q)^2\Pi_K,$$

$$\Pi_K=\mathbb E_{r,K}\left[\max_u\Pr(u\in U\mid r,K)\right].$$

**Dependent Merkle theorem (CP2C).** For the restricted honest forest, with $L$ leaves, $B$ branch evaluations, $N=L+B$, leaf min-entropy $s$ and the original restrictions R1–R4:

$$\Pr[\mathrm{Win}]\le\frac{N(N-1)}{2M}+\left(\sqrt{\varepsilon_{ref}}+2(Q+33)\sqrt{\pi}\right)^2,$$

$$\varepsilon_{ref}=T\left((Q+33)\sqrt{10/M}+1/\sqrt M\right)^2,\qquad \pi=L2^{-s}+2B/M^2.$$

**Averaged predictability and key-generation entropy (CP2E).** Under A-SEED-IND, the higher-moment candidate bound is

$$\mathrm{Pred}_{avg}(X\mid R)=\mathbb E_R[\max_x\Pr(X=x\mid R)],$$

$$\mathrm{Pred}_{avg}(\ell\mid R)\le\frac{((C+2)(2C+3)(3C+4))^{1/4}}{2^{384}}.$$

The static key-generation inventory is $C=274943$ oracle evaluations (not instrumented). The resulting average conditional leaf min-entropy is approximately 369.80 bits, with **369 bits certified numerically** under the candidate lemma. This is entropy, not a 369-bit security claim. A single 256-bit master seed is not qualified by this argument.

<p align="center">
  <img src="docs/v0.2/figures/polished/fig3-certified-entropy-vs-threshold.svg" alt="Certified entropy and sufficient thresholds" width="820">
</p>

<p align="center">
  <img src="docs/v0.2/figures/polished/fig2-leaf-entropy-thresholds.svg" alt="Sufficient conditional leaf entropy across populations" width="820">
</p>

**Integrated H320 theorem (CP2F).** With $Q'=Q+34$ and the theorem's one-preassigned-key-per-leaf setup:

$$\mathrm{Adv}_{H320}(Q)\le\varepsilon_{domain}+\varepsilon_{duplicate}+\varepsilon_{collision}+\left(\sqrt{\varepsilon_{ref}}+2Q'\sqrt{\pi_{avg}}\right)^2.$$

$$\varepsilon_{domain}=K_{gen}(2^{-128}+2^{-136}+2^{-144}),$$

$$\varepsilon_{duplicate}=L(L-1)/2^{257},$$

$$\varepsilon_{collision}=N(N-1)/(2M),$$

$$\varepsilon_{ref}=T(Q'\sqrt{10/M}+1/\sqrt M)^2,$$

$$\pi_{avg}\le L\mathrm{Pred}_{avg}(\ell\mid R)+2B/M^2.$$

Here $K_{gen}$ counts the theorem's key-generation attempts (not the equality partition $K$ above). All penalties are conditional on the precise game hops in the technical report.

<div align="center">
<table align="center">
  <thead>
    <tr><th align="center">V7 evaluation at Q = 2^128</th><th align="center">Result</th></tr>
  </thead>
  <tbody>
    <tr><td align="left">Theoretical target envelope</td><td align="right">T ≤ 2^40, depth ≤ 32, L ≤ 2^72</td></tr>
    <tr><td align="left">Actual C maximum (display)</td><td align="right">5.97624543 × 10^-7</td></tr>
    <tr><td align="left">Conservative C ≤ 2^20 maximum (display)</td><td align="right">5.98654574 × 10^-7</td></tr>
    <tr><td align="left">Stress scenarios within 1/8 commitment budget</td><td align="right">50/50</td></tr>
    <tr><td align="left">Numerical checks</td><td align="right">107/107</td></tr>
  </tbody>
</table>
</div>

<p align="center">
  <img src="docs/v0.2/figures/polished/fig1-integrated-h320-bound.svg" alt="Integrated H320 analytical bound" width="820">
</p>

### 3.2. Restricted A1-R: the 128-bit milestone

$$\mathrm{Adv}_{A1-R}(2^{128})\le 6\times10^{-7}<1/2$$

The claim applies only to the restricted target-designated pre-disclosure game, with independent SHA-256/SHA-512 random oracles, independent uniform seeds, preassigned keys, disjoint non-reused trees, distinct leaf inputs, no disclosure, restricted auxiliary information, no oracle-dependent advice and a specification-conformant verifier. The bound is a conditional analytical candidate, with conservative arithmetic reproduced; the canonical A1 game, real SHA-2, production key generation and implementation conformance remain unqualified. See [CP3A](analysis/v0.2/cp3a/) for the applicability bridge.

### 3.3. CP4 — post-disclosure research and signature-security limits

CP4A–CP4E advance the formal treatment of signature security, authorization history and multi-user reuse without changing the signature implementation. CP4A's original architecture-change recommendation is superseded by the [CP4B review addendum](analysis/v0.2/cp4b/CP4A-REVIEW-ADDENDUM.md). Current architecture recommendation: **KEEP-CONDITIONAL**.

The CP4B script evaluates selected published proof expressions, including the isolated SM-UD term

$$B_{UD}(q)=\frac{12wq}{2^{128}},\qquad w=16.$$

At the expression's query value $q=2^{128}$ this term equals 192 and is vacuous as a probability upper bound. The exact expression crosses 1/2 at $q=2^{128}/384$. The following numerical thresholds are **not security levels** and are not an impossibility theorem. The conversion between primitive BQS oracle queries and the proof's tweakable-hash query units, the public-parameter space and other terms remain open. Unknown terms are not zero.

<div align="center">
<table align="center">
  <thead>
    <tr><th align="center">Evaluated expression</th><th align="center">log2(q) at 1/2</th><th align="center">log2(q) at 1/8</th></tr>
  </thead>
  <tbody>
    <tr><td align="left">SM-UD with w</td><td align="right">119.415</td><td align="right">117.415</td></tr>
    <tr><td align="left">Selected explicit partial sum</td><td align="right">119.407</td><td align="right">117.413</td></tr>
    <tr><td align="left">Hypothetical partial sum without SM-UD</td><td align="right">123.178</td><td align="right">122.178</td></tr>
  </tbody>
</table>
</div>

<p align="center">
  <img src="docs/v0.2/figures/polished/fig6-cp4-proof-thresholds.svg" alt="CP4 proof-route thresholds" width="820">
</p>

The literature audit considers [HK22](https://eprint.iacr.org/2022/346), [the formal SPHINCS+ analysis](https://eprint.iacr.org/2024/910), [FIPS 205](https://csrc.nist.gov/pubs/fips/205/final) and [ePrint 2026/632](https://eprint.iacr.org/2026/632). CP4B reports that the latter changes the DSPR-related assumption but retains the SM-UD term. The newer paper's estimate is not directly additive to BQS's threshold. Source hashes and independent verification of all quoted constants are incomplete. The evaluation does not establish a successful attack, actual signature strength or a full BQS security bound.

<div align="center">
<table align="center">
  <thead>
    <tr><th align="center">Checkpoint</th><th align="center">Accepted research scope</th><th align="center">Cryptographic qualification</th></tr>
  </thead>
  <tbody>
    <tr><td align="left"><a href="analysis/v0.2/cp4a/">CP4A</a></td><td align="left">Signature feasibility; 17 numerical checks</td><td align="left">Not established</td></tr>
    <tr><td align="left"><a href="analysis/v0.2/cp4b/">CP4B</a></td><td align="left">Published-expression analysis; 22 checks</td><td align="left">Negative qualification result for evaluated expressions</td></tr>
    <tr><td align="left"><a href="analysis/v0.2/cp4c/">CP4C</a></td><td align="left">A2 formal specification and symbolic assurance</td><td align="left">Not established</td></tr>
    <tr><td align="left"><a href="analysis/v0.2/cp4d/">CP4D</a></td><td align="left">A3 adaptive-signing and typed authorization history</td><td align="left">Not established</td></tr>
    <tr><td align="left"><a href="analysis/v0.2/cp4e/">CP4E</a></td><td align="left">A4 multi-user/shared-key/root population model</td><td align="left">Not established</td></tr>
  </tbody>
</table>
</div>

The CP4C–CP4E coverage lemmas are **proposed**, not established. The signature assumptions A-SIG / A-SIG-A3 / A-SIG-A4 remain unresolved. There are 22 recorded specification ambiguities; owner authorization and actual signing are distinct typed events. The canonical A4 game retains reuse even though the lifecycle policy prohibits it. See the [integrated assessment](analysis/v0.2/cp4e/CP4-INTEGRATED-ASSESSMENT.md) and [open obligations](analysis/v0.2/cp4e/CP4-INTEGRATED-OPEN-OBLIGATIONS.md).

<p align="center">
  <img src="docs/v0.2/figures/polished/fig4-lifecycle-qualification-matrix.svg" alt="Lifecycle qualification matrix" width="820">
</p>

### 3.4. Formal verification infrastructure and reproducibility

<p align="center">
  <img src="docs/v0.2/figures/polished/fig5-fv-architecture-pcd.svg" alt="Proof-context and evidence authorization architecture" width="820">
</p>

FV-001 and FV-001-R1 contain 87 and 74 regression checks respectively. These are validator and evidence-pipeline checks, not machine-checked mathematical proofs. Strict validation of the frozen historical registry intentionally exits 1. CP4B's 22 checks include predetermined status assertions, not 22 independent proofs. The current publication reproduces the numerical and validator suites; Rust/C++ and full-node suites were not rerun for this update.

- [Full V0.2 technical report and derivations](docs/v0.2/BQS-TECHNICAL-RESEARCH-REPORT-V0.2.md)
- [Current publication and reproduction notes](docs/v0.2/publication/CP4-PUBLIC-UPDATE.md)
- [Current complete public-tree SHA-256 manifest](docs/manifests/PUBLIC-RELEASE-MANIFEST-V0.2-CP4-R2.sha256)
- [Presentation revision and figure reproduction notes](docs/v0.2/publication/CP4-PRESENTATION-R1.md)
- [Historical H320 reproduction guide](docs/v0.2/REPRODUCTION-GUIDE-V0.2.md)

### 3.5. Next research milestones

CP5: T2-DUP, structural dependencies, canonical A1 and entropy generalization (authorized research, no delivered result in this snapshot). CP6: transaction authorization binding; CP7: key generation and lifecycle enforcement; CP8: experimental Bitcoin Core L4; CP9: machine-checked proofs; CP10: end-to-end composition; CP11: independent audit; CP12: final qualification and research release. A2–A4 mathematical obligations remain open throughout. No architecture change, live deployment or full-system 128-bit security claim is authorized. Stock Bitcoin nodes do not enforce BQS Native witness-v3 rules. Never fund experimental outputs.

### 3.6. V0.2 native Bitcoin Core integration — CP5–CP8.5 (December 2026)

> **Bitcoin Quantum Shield V0.2 — Experimental Native Node-Level Proof of Concept**
>
> For the first time in BQS research, the recorded CP8.4–CP8.5 experiments demonstrate successful experimental block-level processing of a BQS post-quantum-authorized transaction through a native Rust/C++ integration with Bitcoin Core, with demonstrated UTXO-state consistency across restart and controlled chain reorganization (forced invalidation and alternative-branch replacement).
>
> **Evidence:** isolated regtest block confirmation; native verification `rc=0, detail=0` in the diagnostic build; exact restart UTXO-set digest match; restoration and re-inclusion of the authorized spend. Full Level 4 and full-system 128-bit security remain unestablished.

**New experimental milestone.** BQS has progressed from standalone cryptographic components and an interpreter harness to an isolated native node-level proof of concept. In the recorded CP8.4/CP8.5 experiments, a modified Bitcoin Core v32.1 node processed a BQS-authorized synthetic transaction through the Rust/C++ integration, confirmed it in a regtest block and preserved UTXO state across restart and controlled branch replacement. CP8 is frozen within this limited engineering scope; full Level 4 qualification is not established.

This dated section supersedes earlier snapshot-specific statements about CP5–CP8 progress and the active publication manifest, without changing the historical text, data, figures, or proof qualifications below. Stock Bitcoin does not enforce BQS witness-v3 authorization. No production deployment or funding is authorized.

#### 3.6.1. Mathematical and numerical qualification

The existing conditional H320 theorem is unchanged:

$$\mathrm{Adv}_{H320}(Q)\leq\varepsilon_{\mathrm{domain}}+\varepsilon_{\mathrm{duplicate}}+\varepsilon_{\mathrm{collision}}+\left(\sqrt{\varepsilon_{\mathrm{ref}}}+2Q'\sqrt{\pi_{\mathrm{avg}}}\right)^2.$$

Here $Q'=Q+34$ in the frozen V7 evaluation. CP5 adds an independent-language, GMP-backed C++ arithmetic implementation with conservative rational enclosures, not a new cryptographic proof. It reproduces the 50 V7 stress rows and all 107 numerical predicates. At the conservative $C=2^{20}$, $T=2^{40}$, $d=32$ corner, the upper bound is enclosed as follows:

$$5.9865457394298\times10^{-7}\leq U_{V7}\leq5.9865457394299\times10^{-7}<6\times10^{-7}.$$

The original conditional restricted-model result remains:

$$\mathrm{Adv}_{A1\text{-}R}(2^{128})\leq6\times10^{-7}<\frac12.$$

The approximately 369.80-bit conditional average leaf min-entropy and 334-bit sufficient threshold retain their original hypotheses, including the candidate Lemma K and independent seed policy. CP5 review preserves canonical A1–A4 as open, and no numerical result establishes a full-system security guarantee.

<div align="center">
<table align="center">
  <thead>
    <tr><th align="center">Evidence</th><th align="center">Recorded result</th></tr>
  </thead>
  <tbody>
    <tr><td align="left">CP5 C++ evidence-state regression</td><td align="center">18/18</td></tr>
    <tr><td align="left">CP5 C++ exact-rational arithmetic assertions</td><td align="center">10/10</td></tr>
    <tr><td align="left">V7 stress scenarios / numerical predicates</td><td align="center">50/50 · 107/107</td></tr>
    <tr><td align="left">CP6 synthetic C++ context regression</td><td align="center">17/17</td></tr>
    <tr><td align="left">CP7 standalone lifecycle diagnostics</td><td align="center">15/15</td></tr>
    <tr><td align="left">CP7 integrated workspace regression</td><td align="center">82/82 (57 historical + 25 lifecycle)</td></tr>
  </tbody>
</table>
</div>

#### 3.6.2. Rust and C++ native integration

The existing Rust cryptographic workspace and CP8B integration are retained, with the CP7 diagnostic lifecycle module added to `bqs-shield`. It validates synthetic lifecycle metadata; it is not an operational key manager. CP8.1 compiled the patched Core sources but failed linkage. CP8.2 resolved the missing static library linkage through a separate CMake amendment. CP8.3 executed the resulting node in an isolated network namespace; only ordinary chainstate was exercised in that run. CP8.4 then exercised native BQS authorization, and CP8.5 added a separate research-only logging amendment. The original executable remains distinct from the diagnostic executable.

<div align="center">
<table align="center">
  <thead>
    <tr><th align="center">Checkpoint</th><th align="center">Engineering evidence</th><th align="center">Qualification</th></tr>
  </thead>
  <tbody>
    <tr><td align="left">CP8.1</td><td align="center">Compilation; initial link failed</td><td align="center">PARTIAL</td></tr>
    <tr><td align="left">CP8.2</td><td align="center">Rust static library linked into bitcoind</td><td align="center">BUILT / LINKED</td></tr>
    <tr><td align="left">CP8.3</td><td align="center">110 regtest blocks; ordinary restart and restoration</td><td align="center">EXECUTED</td></tr>
    <tr><td align="left">CP8.4</td><td align="center">BQS block-level spend; state persistence</td><td align="center">LIMITED</td></tr>
    <tr><td align="left">CP8.5</td><td align="center">Native detail-code evidence; diagnostic build</td><td align="center">LIMITED FREEZE</td></tr>
  </tbody>
</table>
</div>

#### 3.6.3. Experimental block-level authorization

The CP8.4/5 runs funded six synthetic test outputs across mixed profiles, confirmed a BQS-authorized spend and inspected both spent and newly created UTXOs. The diagnostic node recorded `BQS-DIAG verify_input_v2 n_in=0 rc=0 detail=0`. The successful synthetic transaction S1 (not a mainnet transaction) has TXID:

<p align="center"><code>cf6bd61328c6ced24800b25e8b98111fcb45ae68be4219141ee7be437a0a28ca</code></p>

The recorded CP8.4 transaction measures 30,003 bytes, 30,285 weight units and 7,572 virtual bytes. A local relay-policy check still rejects this witness-v3 spend as nonstandard; the demonstrated confirmation is at block level, not standard mempool relay.

#### 3.6.4. Chainstate, restart and controlled branch replacement

The recorded experiments compare nonempty tip and UTXO hashes before and after restart, recover the original unspent output after forced block invalidation, build an alternative branch and re-include the authorized spend. CP8.4's restart snapshots use the same UTXO-set digest:

<p align="center"><code>f116cdb03e327e290c1719b19381048dde645acdbc4fc22ed4ab93d1e8a0aff2</code></p>

$$H_{\mathrm{UTXO}}^{\mathrm{before}}=H_{\mathrm{UTXO}}^{\mathrm{after}}.$$

This is observed equality in a bounded experiment, not a chainstate correctness theorem. Automatic competing-chain reorganization without forced invalidation remains open.

#### 3.6.5. Native diagnostics and regression evidence

<p align="center">
  <img src="docs/v0.2/figures/polished/fig7-cp8-functional-qualification.svg" alt="CP8.4 and CP8.5 recorded functional requirements" width="820">
</p>

<p align="center">
  <img src="docs/v0.2/figures/polished/fig8-cp8-runtime-counters.svg" alt="Observed native BQS execution counters" width="820">
</p>

<div align="center">
<table align="center">
  <thead>
    <tr><th align="center">Recorded evidence</th><th align="center">CP8.4</th><th align="center">CP8.5</th></tr>
  </thead>
  <tbody>
    <tr><td align="left">Requirements (executor classification)</td><td align="center">34</td><td align="center">36</td></tr>
    <tr><td align="left">PASS / PARTIAL / FAIL</td><td align="center">22 / 12 / 0</td><td align="center">32 / 4 / 0</td></tr>
    <tr><td align="left">BQS negative observations rejected</td><td align="center">11/11</td><td align="center">11/11</td></tr>
    <tr><td align="left">Matching observed detail codes</td><td align="center">0/11</td><td align="center">11/11</td></tr>
    <tr><td align="left">Ordinary Bitcoin negative tests</td><td align="center">6/6</td><td align="center">6/6</td></tr>
    <tr><td align="left">Signature verification calls</td><td align="center">13</td><td align="center">15</td></tr>
    <tr><td align="left">Context creations / destructions</td><td align="center">17 / 17</td><td align="center">19 / 19</td></tr>
  </tbody>
</table>
</div>

The two builds have identical observed rejection classes for 17 compared negative/repeat cases. Diagnostic agreement is empirical and does not establish implementation equivalence. Repeated witnesses are not independent cryptographic trials; aggregate context counts do not establish memory safety. The historical runners retain residual evidence-accounting limitations. Blocked native vector files, cache qualification, mempool compatibility, automatic reorganization, guard coverage, concurrency, upstream tag signature and independent binary reproducibility remain open. The reported requirement counts exclude unexecuted coverage.

#### 3.6.6. Scientific boundary and next objectives

The architecture remains **KEEP-CONDITIONAL**. The principal objective remains $\mathrm{QSEC}_{50}\geq128$ for the complete authorization architecture; **QSEC128-NOT-ESTABLISHED**. Restricted A1-R is a conditional candidate, canonical A1–A4 remain open, and there are zero machine-checked BQS cryptographic proofs at the CP8.5 boundary. CP9 starts with the A1-INC logical inclusion obligation, not a completed quantitative proof. D7, canonical key indexing, AMB-22, AMB-2, T2-DUP, seed-source qualification, post-disclosure security and implementation refinement remain unresolved.

- [Consolidated CP5–CP8.5 engineering report](docs/v0.2/publication/CP8-NATIVE-INTEGRATION.md)
- [Scientific claims, assumptions and remaining proof obligations](docs/v0.2/publication/CP8-SCIENTIFIC-BOUNDARIES.md)
- [CP8.4 recorded results](analysis/v0.2/cp8/level4-functional-completion-001/logs/results.json) · [CP8.5 recorded results](analysis/v0.2/cp8/diagnostic-qualification-001/logs/results.json) · [Native diagnostic records](analysis/v0.2/cp8/diagnostic-qualification-001/logs/debug-bqs-lines.log)
- [C++ arithmetic source and tests](analysis/v0.2/cp5/cpp-numerical-qualification-001/) · [Rust lifecycle module](crates/bqs-shield/src/lifecycle_metadata.rs) · [Frozen artifact identities](evidence/v0.2/cp8/artifact-identities.json)
- [Current public-tree SHA-256 manifest (CP8)](docs/manifests/PUBLIC-RELEASE-MANIFEST-V0.2-CP8.sha256) · [Publication provenance](evidence/v0.2/cp8/publication-provenance.json)

Verify the active snapshot from the repository root with `shasum -a 256 -c docs/manifests/PUBLIC-RELEASE-MANIFEST-V0.2-CP8.sha256` (Linux: `sha256sum -c`). Historical CP4-R2 verification instructions below apply to their original commit. All published results are historical observations unless explicitly labeled as a new reproduction.

## 4. Abstract

BQS investigates whether Bitcoin authorization can withstand quantum adversaries at a target of 128 bits of quantum query complexity. We reproduced a published Fireblocks PQB baseline, explored a bounded family of current-consensus alternatives, and built two research prototypes: BQS Native 320, an experimental consensus-change authorization architecture using standardized SLH-DSA-SHA2-256s, and BQS Shield V0.3.1, an offline synthetic-fixture risk assessment and migration-planning tool. Native is integrated into an isolated patched copy of the Bitcoin Core interpreter, not a running node. Six versions of numerical models support reproducible analysis. In the idealized common-domain H320 search model, the 50%-success iteration exponent is 158.65 for one target and 138.65 for 2^40 targets, providing a promising component-level margin toward the 128-bit objective. Ongoing work addresses full-authorization proof qualification and the separate current-consensus research objective. These figures are not a full-protocol security guarantee.

## 5. Research objectives and evidence convention

The principal objective is $QSEC_{50}\ge128$, with adversarial success probability at least 1/2 and a precisely specified oracle. We distinguish nominal exponents, query counts, Grover iterations, reversible primitive evaluations and quantum resources (QRES). Owner computation and miner fees are separate. A low-cost owner workflow is a design objective, not a demonstrated economic guarantee. The project uses Rust, C++ and Python. Labels in this report: **Measured** (isolated experiment), **Derived** (mathematical calculation), **Conditional** (assumptions required), **Estimated**, **Open**. Historical execution logs are not independent retests.

At equal success probability and resource units, the ratio of 128-bit to 64-bit attack work is

$$\frac{2^{128}}{2^{64}}=2^{64}=18,446,744,073,709,551,616.$$

This ratio is not an established BQS-versus-PQB security improvement.

## 6. Threat model

A quantum adversary may use Shor-type attacks against conventional elliptic-curve authorization and quantum search against hash-based constructions. The BQS mathematical model considers specified classical signing queries and quantum oracle access; assumptions differ by profile. Conventional Bitcoin outputs are not protected by BQS Native. The A1–A4 lifecycle distinguishes undisclosed authorization, disclosed authorization, repeated signing, and key/root reuse. Honest tree generation is assumed in the supported V0.1 research model; adversarial multi-party tree construction is excluded. See [`analysis/threat-model/`](analysis/threat-model/) and [`analysis/mathematics/SECURITY-DEFINITIONS-V0.7.md`](analysis/mathematics/SECURITY-DEFINITIONS-V0.7.md).

## 7. Fireblocks PQB baseline and current-consensus research

The baseline is Fireblocks PQB at commit [`e99da3d2ed5d7e248bfdadb6f935ca837214572d`](https://github.com/fireblocks-labs/pqb/tree/e99da3d2ed5d7e248bfdadb6f935ca837214572d). CP1 reproduced its strict-DER probability and security arithmetic, and CP2 tested selected inputs using an isolated Bitcoin Core interpreter. This is not an independent full-node or mainnet validation.

The baseline model gives $p\approx2^{-45.4259}$ (repository precision; analysis/baseline/BASELINE.md), with three rounds and multiplicities 6, 12, 4:

$$SEC=3(-\log_2 p)-\log_2(6\cdot12\cdot4)\approx128.10765,$$

$$QSEC_{nominal}=SEC/2\approx64.05383.$$

The modeled baseline assumes independent puzzle trials and other protocol assumptions. CP3 derived a sequential-renewal owner-work estimate of $2^{47.198}$ candidate tests; the roughly USD 3.06 GPU cost is an estimate, not a reproduced GPU benchmark. CP2 accounted for 199 of 201 counted operations in the examined fixture. CP3–CP4 explored script compression, hash-chain tables, direct hash selection and alternative layouts. The bounded search identified configurations reaching approximately 64.85 modeled quantum bits within 100× baseline owner work at measured costs. These findings informed the transition to a dedicated experimental Native authorization design; the current-consensus research track remains open. The conclusions apply only to the investigated family. See [`analysis/baseline/BASELINE.md`](analysis/baseline/BASELINE.md), [`evidence/checkpoints/CP2-REPORT.md`](evidence/checkpoints/CP2-REPORT.md), `CP3-REPORT.md` and `CP4-REPORT.md` (latter two in the same directory).

## 8. BQS Native 320 architecture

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

$$H_{320}(t,d)=\mathrm{Trunc}_{320}(\mathrm{SHA512}(|t|_{8}\parallel t\parallel d)).$$

Leaves and branches use different tags; branch children are sorted lexicographically. The verifier checks the commitment, leaf template, algorithm identifier and signature. The profile imposes a 33,000-byte experimental witness cap and a maximum proof depth of 32. The cap is a BQS rule, not a universal Bitcoin limit.

<div align="center">
<table align="center">
  <thead>
    <tr><th align="center">Component</th><th align="center">Status</th></tr>
  </thead>
  <tbody>
    <tr><td align="left">Rust cryptographic wrapper and experimental authorization</td><td align="left">Implemented (L1/L2)</td></tr>
    <tr><td align="left">C++ Core interpreter integration</td><td align="left">Historical isolated harness evidence (L3)</td></tr>
    <tr><td align="left">Node-path source patch</td><td align="left">Available for future build and validation</td></tr>
    <tr><td align="left">Regtest node, mempool, actual chainstate and reorg qualification</td><td align="left">Next engineering phase (L4)</td></tr>
    <tr><td align="left">Production key generation</td><td align="left">Future entropy and lifecycle qualification</td></tr>
  </tbody>
</table>
</div>

See [`crates/bqs-native/src/lib.rs`](crates/bqs-native/src/lib.rs), [`crates/bqs-native/src/ctx.rs`](crates/bqs-native/src/ctx.rs), [`crates/bqs-pqcrypto/src/lib.rs`](crates/bqs-pqcrypto/src/lib.rs), and [`scripts/native_harness/`](https://github.com/azenyxx/Bitcoin-Quantum-Shield/tree/f5dfa7a77b8917d72b873947d343516db4eb9e94/scripts/native_harness).

## 9. Signature and transaction binding

FIPS 205 parameters for the primary profile: n=32 bytes, h=64, d=8, a=14, k=22, w=16, WOTS length=67. The public key is 64 bytes. The signature-size calculation is

$$|SIG|=32\,[1+22(1+14)+64+8\cdot67]=29,792\ \text{bytes}.$$

The 138-byte BQSAM v2 message includes a versioned domain, algorithm and binding flags, transaction context, input index and leaf commitment. The context binds version, locktime, all input outpoints, spent values and scripts, sequences, and outputs. Witnesses and scriptSigs are intentionally excluded. Canonical serialization of the bound-field projection is distinct from the hash of that serialization, which is not mathematically injective. BQSAM v2 does not bind a chain identifier; cross-domain replay remains a future research item. The signature is verified under the profile-specific FIPS context. No FIPS module validation is claimed.

## 10. Shared context and validation scaling

CP8A introduced a shared immutable context for each transaction. In the measured family with fixed-size inputs, it avoids re-parsing the complete transaction per input. At 16 inputs, parsed bytes decreased from 7,667,872 to 479,242 (16×); one parse and context commitment remain, plus one signature verification per input. This is an operation-count improvement, not a 16× measured speedup of all validation.

<p align="center">
  <img src="docs/report/assets/charts/context-scaling.svg" alt="CP8A shared-context scaling" width="820">
</p>

The C ABI requires live handles and valid caller-owned pointers. Node cache isolation, context ownership, resource limits and startup guards remain unqualified on actual node execution.

## 11. BQS Shield V0.3.1

Shield is a separate offline Rust prototype for synthetic fixtures. It classifies recognized script templates, indexes evidence of key disclosure, identifies key reuse, evaluates conditional risk and builds migration estimates. It has no signing, broadcast or networking paths in the tested scope. It rejects unsupported/unactivated destinations and checks recognized spending scripts, amount limits, standard-policy weight limits, dust estimates and conservation:

$$\sum_i v_i=\sum_j v'_j+fee.$$

The active regression suite contains 57 tests. In the historical c12 conservation test, 274 of 300 synthetic scenarios yielded accepted plans, including 79 partial migrations with valid change. These are planning outputs, not spendable transactions or evidence of wallet readiness. The synthetic marker is not proof that input data contains no real information; only synthetic data is authorized. See [`crates/bqs-shield/`](https://github.com/azenyxx/Bitcoin-Quantum-Shield/tree/f5dfa7a77b8917d72b873947d343516db4eb9e94/crates/bqs-shield), [`analysis/shield/ACTIVE-REGRESSION-COVERAGE-V0.3.1.md`](analysis/shield/ACTIVE-REGRESSION-COVERAGE-V0.3.1.md) and [`docs/release/RESEARCH-LIMITATIONS.md`](docs/release/RESEARCH-LIMITATIONS.md).

<p align="center">
  <img src="docs/report/assets/charts/shield-scaling.svg" alt="Historical CP7 Shield performance" width="820">
</p>

The plotted CP7 benchmark is historical, not a benchmark of V0.3.1. Later versions impose stricter validation and reject overweight plans.

## 12. Quantum commitment analysis

In the idealized small-success-fraction model for uniform target search, with T targets in a common domain and b output bits, the fraction is approximately $p=T/2^b$ and Grover iterations at 50% success are approximately

$$q_{50}\approx\frac{\pi}{8\sqrt p},\qquad \log_2q_{50}\approx\frac{b-\log_2 T}{2}+\log_2(\pi/8).$$

<p align="center">
  <img src="docs/report/assets/charts/commitment-search.svg" alt="Idealized commitment search" width="820">
</p>

<div align="center">
<table align="center">
  <thead>
    <tr><th align="center">Targets</th><th align="center">H160</th><th align="center">H256</th><th align="center">H320</th></tr>
  </thead>
  <tbody>
    <tr><td align="right">1</td><td align="right">78.65</td><td align="right">126.65</td><td align="right">158.65</td></tr>
    <tr><td align="right">2^10</td><td align="right">73.65</td><td align="right">121.65</td><td align="right">153.65</td></tr>
    <tr><td align="right">2^20</td><td align="right">68.65</td><td align="right">116.65</td><td align="right">148.65</td></tr>
    <tr><td align="right">2^30</td><td align="right">63.65</td><td align="right">111.65</td><td align="right">143.65</td></tr>
    <tr><td align="right">2^40</td><td align="right">58.65</td><td align="right">106.65</td><td align="right">138.65</td></tr>
  </tbody>
</table>
</div>

These are idealized **log2 iterations**, not established attack costs or full authorization guarantees. Target distributions, query units, auxiliary information, and memory matter. A supervisor-verified fixed-target QROM bound from CFHL, Example 5.18 (k=1, M=2^320), is

$$\Pr[success]\le\frac{(\sqrt{10}q+1)^2}{2^{320}}.$$

It yields approximately $2^{-60.678}$ at $q=2^{128}$ for the stated independent fixed-target model. The idealized H320 results provide a 10.65-bit iteration-exponent margin over 128 at $T=2^{40}$. The next proof objective is to extend applicable bounds to hidden-input, dependent Merkle and multi-target BQS roots and to compose them with authorization-security terms. The fixed-target result and idealized search estimates are distinct, and neither is a full BQS authorization proof.

## 13. Signature proof margin and repeated signing

The isolated SM-UD term from Hülsing–Kudinov (2022/346) in the considered model is $12q/2^{n/2}$, where n is in bits. With the multiplicity w=16 and n=256, its threshold at advantage 1/2 is

$$\log_2q=127-\log_2(12\cdot16)\approx119.415.$$

This is a limitation of an isolated proof-bound expression. It is neither a constructive attack nor a lower bound for full BQS security. The full SLH-DSA quantum EUF-CMA bound, ITSR/DSPR assumptions, quantum lifting and SHA-2 instantiation remain open. Formal proof source was inspected historically, not re-executed.

The V5/V6 FORS covering model provides numerically enclosed conditional estimates under random-oracle and occupancy assumptions. At $2^{16}$ signatures per key, log2 of the conditional covering-probability upper bound is approximately -336.13063; at $2^{64}$ it is -249.44243. The corresponding idealized search-iteration estimates are 166.72 and 123.37. They are not full-signature security levels or qualified attacks. V5 introduced conservative numerical enclosures, and V6 preserves complete interval strings for reproducible analysis.

<p align="center">
  <img src="docs/report/assets/charts/fors-covering.svg" alt="FORS conditional covering search" width="820">
</p>

## 14. Exposure stages, entropy and composition

<div align="center">
<table align="center">
  <thead>
    <tr><th align="center">Stage</th><th align="center">Research focus</th></tr>
  </thead>
  <tbody>
    <tr><td align="left">A1: no prior disclosure</td><td align="left">Transfer commitment bounds to honest hidden roots and qualify complete authorization</td></tr>
    <tr><td align="left">A2: authorization disclosed</td><td align="left">Quantum signature and message-binding security</td></tr>
    <tr><td align="left">A3: repeated signing</td><td align="left">Conditional signature-history and key-lifecycle analysis</td></tr>
    <tr><td align="left">A4: key/root reuse</td><td align="left">Multi-target exposure; reuse prohibited by proposed policy</td></tr>
  </tbody>
</table>
</div>

A1 requires an applicable reduction from a successful authorization to events such as obtaining a valid opening, key recovery, leakage and verifier deviation. The candidate decomposition is

$$Adv_{A1}\le\varepsilon_{opening}+\varepsilon_{key}+\varepsilon_{leakage}+\varepsilon_{other}.$$

This remains incomplete; unknown terms cannot be assigned zero. The prototype accepts explicit seeds but has no qualified production entropy source. In an idealized uniform shared-domain seed search, the minimum space exponent at the 128-iteration-bit target is approximately $258.697+\log_2T$. This is not a production RNG specification, nor a primitive-query bound. The actual conditional entropy and cost of reversible key generation must be analyzed. The provisional $2^{16}$ signatures per key policy is not consensus enforced and is not a proven security threshold.

<p align="center">
  <img src="docs/report/assets/charts/seed-search.svg" alt="Conditional seed search" width="820">
</p>

## 15. Experimental comparison with Fireblocks PQB

<div align="center">
<table align="center">
  <thead>
    <tr><th align="center">Parameter</th><th align="center">Fireblocks PQB</th><th align="center">BQS Native 320</th></tr>
  </thead>
  <tbody>
    <tr><td align="left">Quantum security</td><td align="left">~64 nominal bits in reported/reproduced arithmetic model</td><td align="left">≥128 bits — research target</td></tr>
    <tr><td align="left">Commitment width</td><td align="left">160 bits</td><td align="left">320 bits</td></tr>
    <tr><td align="left">Architecture</td><td align="left">Hash puzzles</td><td align="left">SLH-DSA + H320</td></tr>
    <tr><td align="left">Owner computation</td><td align="left">~USD 3 GPU, estimated and not reproduced</td><td align="left">~0.54 s CPU signing median (CP6 historical measurement)</td></tr>
    <tr><td align="left">Spending transaction size</td><td align="left">1,508 vB (historical fixture)</td><td align="left">7,591 vB (synthetic historical fixture)</td></tr>
    <tr><td align="left">Repeated signing</td><td align="left">Restricted; exposure affects security</td><td align="left">Supported by the signature primitive; lifecycle security under research</td></tr>
    <tr><td align="left">Consensus changes</td><td align="left">Not required by PQB design; examined script nonstandard for relay</td><td align="left">Required; stock nodes do not enforce Native</td></tr>
    <tr><td align="left">Open source</td><td align="left">Yes</td><td align="left">MIT open-source research package v0.1.0-research</td></tr>
    <tr><td align="left">License</td><td align="left">MIT per pinned baseline</td><td align="left">MIT for BQS-owned material (Owner attestation recorded); NIST, Bitcoin Core and Fireblocks notices in <a href="docs/THIRD_PARTY_NOTICES.md">THIRD_PARTY_NOTICES.md</a></td></tr>
    <tr><td align="left">Full-protocol 128-bit proof scope</td><td align="left">Outside the reported ~64-bit nominal model</td><td align="left">Ongoing mathematical qualification</td></tr>
  </tbody>
</table>
</div>

<p align="center">
  <img src="docs/report/assets/charts/transaction-size.svg" alt="Historical transaction size comparison" width="820">
</p>

Native's example transaction is approximately 5.03× larger. At a hypothetical 10 sat/vB, transaction fees would be 15,080 and 75,910 sat, respectively; actual fees depend on network conditions and transaction shape. Owner GPU cost and CPU signing time are different measurement types; no directly measured monetary speedup is claimed. The two architectures do not operate under the same consensus rules.

## 16. Benchmarks and test evidence

<div align="center">
<table align="center">
  <thead>
    <tr><th align="center">Metric</th><th align="center">Value</th><th align="center">Evidence class</th></tr>
  </thead>
  <tbody>
    <tr><td align="left">SLH-DSA-256s keygen</td><td align="right">37.9 ms median</td><td align="left">CP5 historical isolated measurement</td></tr>
    <tr><td align="left">SLH-DSA-256s signing</td><td align="right">594.7 ms median; 540 ms in CP6</td><td align="left">Historical isolated measurement</td></tr>
    <tr><td align="left">SLH-DSA-256s verify</td><td align="right">0.666 ms median</td><td align="left">CP5 historical isolated measurement</td></tr>
    <tr><td align="left">Shared-context verification per input</td><td align="right">0.599–0.621 ms</td><td align="left">CP8E reported fresh isolated measurement</td></tr>
    <tr><td align="left">Native 320 spending size</td><td align="right">7,591 vB</td><td align="left">CP6/CP8A historical measurement</td></tr>
    <tr><td align="left">Schnorr comparator</td><td align="right">0.045 ms</td><td align="left">CP6 historical measurement</td></tr>
  </tbody>
</table>
</div>

<div align="center">
<table align="center">
  <thead>
    <tr><th align="center">CP8E suite</th><th align="center">Reported result</th></tr>
  </thead>
  <tbody>
    <tr><td align="left">CP5 (includes 56 ACVP sigVer vectors)</td><td align="right">118/118</td></tr>
    <tr><td align="left">CP6</td><td align="right">64/64</td></tr>
    <tr><td align="left">CP8A</td><td align="right">24/24</td></tr>
    <tr><td align="left">CP8B</td><td align="right">10/10</td></tr>
    <tr><td align="left">Shield</td><td align="right">57/57</td></tr>
    <tr><td align="left">Mathematical V6</td><td align="right">8/8 (independently reproduced in supervisor review)</td></tr>
  </tbody>
</table>
</div>

Counts overlap; they are not unique proven properties. Rust execution is supported by delivered logs, not independently rerun in the supervisor environment. C++ harness was not rerun in CP8E. No full-node, FIPS validation, side-channel or vulnerability-database qualification is claimed. The isolated benchmark does not establish network-wide DoS safety.

## 17. Research and engineering milestones

<div align="center">
<table align="center">
  <thead>
    <tr><th align="center">Research track</th><th align="center">Main contribution</th></tr>
  </thead>
  <tbody>
    <tr><td align="left">Baseline and current-consensus research</td><td align="left">Reproduced PQB arithmetic, selected interpreter fixtures and bounded script-layout research</td></tr>
    <tr><td align="left">Native cryptographic implementation</td><td align="left">Standardized SLH-DSA integration, H320 commitments and transaction-bound authorization</td></tr>
    <tr><td align="left">Native interpreter integration</td><td align="left">Rust/C++ interface, isolated Core validation and shared immutable transaction context</td></tr>
    <tr><td align="left">Shield</td><td align="left">Offline exposure classification, migration planning, policy checks and 57 active regression tests</td></tr>
    <tr><td align="left">Mathematical research</td><td align="left">Six model versions, finite fixed-target QROM analysis, entropy models and conditional FORS enclosures</td></tr>
    <tr><td align="left">Release engineering</td><td align="left">Consolidated technical documentation, portable evidence indices, MIT licensing and reproducible source package</td></tr>
  </tbody>
</table>
</div>

The research archive retains checkpoint reports, test evidence, mathematical models and historical records. See the [evidence index](docs/audit/RESEARCH-EVIDENCE-INDEX-V3.md) and [findings overlay](docs/audit/FINDINGS-DISPOSITION-OVERLAY-V0.1.md) for detailed provenance and scope. The findings inventory is not a count of confirmed vulnerabilities or an independent audit.

## 18. Reproducibility and software provenance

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

## 19. Future research and release constraints

1. Complete A1 QROM transfer proof for honest hidden commitments and dependent Merkle roots; bound complete authorization advantage.
2. Study quantum EUF-CMA, multi-user security and post-disclosure A2–A4; keep the strict QSEC-50 target.
3. Qualify a production entropy and key-lifecycle design; investigate message/chain-domain binding.
4. Complete experimental regtest-only L4 integration, including context/cache, actual UTXO and block validation, restart and reorg tests.
5. Investigate lower-overhead signatures and the original no-fork target independently.
6. Obtain independent cryptographic and implementation review before broader security or readiness claims.

The V0.1 research release makes the code, models and experimental results available for scrutiny. The next phase focuses on mathematical proof of the 128-bit objective across the authorization lifecycle, the separate current-consensus research track and full-node qualification. Independent review is planned before broader security claims. The research release is not intended for protecting real funds.

## 20. References

- [Fireblocks PQB](https://github.com/fireblocks-labs/pqb), pinned commit above; CP1–CP2 baseline evidence.
- [NIST FIPS 205, Stateless Hash-Based Digital Signature Standard](https://csrc.nist.gov/pubs/fips/205/final).
- [NIST FIPS 204, Module-Lattice-Based Digital Signature Standard](https://csrc.nist.gov/pubs/fips/204/final).
- [Hülsing and Kudinov, Recovering the Tight Security Proof of SPHINCS+ (2022/346)](https://eprint.iacr.org/2022/346).
- [A Tight Security Proof for SPHINCS+, Formally Verified (2024/910)](https://eprint.iacr.org/2024/910).
- [Breaking Category Five SPHINCS+ with SHA-256 (2022/1061)](https://eprint.iacr.org/2022/1061).
- [Chung, Fehr, Huang and Liao, On the Compressed-Oracle Technique (arXiv:2010.11658)](https://arxiv.org/abs/2010.11658).
- [Dubhashi and Ranjan, Balls and Bins: A Study in Negative Dependence](https://www.brics.dk/RS/96/25/).
- RC1 source evidence: [`docs/release/`](https://github.com/azenyxx/Bitcoin-Quantum-Shield/tree/f5dfa7a77b8917d72b873947d343516db4eb9e94/docs/release), [`docs/audit/`](https://github.com/azenyxx/Bitcoin-Quantum-Shield/tree/f5dfa7a77b8917d72b873947d343516db4eb9e94/docs/audit), [`research/mathematics/MODEL-OUTPUT-V5.md`](https://github.com/azenyxx/Bitcoin-Quantum-Shield/blob/f5dfa7a77b8917d72b873947d343516db4eb9e94/research/mathematics/MODEL-OUTPUT-V5.md), [`research/mathematics/MODEL-OUTPUT-V6.md`](https://github.com/azenyxx/Bitcoin-Quantum-Shield/blob/f5dfa7a77b8917d72b873947d343516db4eb9e94/research/mathematics/MODEL-OUTPUT-V6.md), [`evidence/checkpoints/`](https://github.com/azenyxx/Bitcoin-Quantum-Shield/tree/f5dfa7a77b8917d72b873947d343516db4eb9e94/evidence/checkpoints).

**Publication note:** Based on the frozen RC1 source and historical evidence, not a fresh audit of the referenced external literature. No independent cryptographic audit has been performed. Publication status: [PUBLICATION-CLEARANCE-REPORT](docs/public/PUBLICATION-CLEARANCE-REPORT.md).

## 21. Build, reproduce and contribute

Run from the repository root with the required Rust toolchain and locked dependencies already available. Use synthetic fixtures only.

```sh
# macOS
shasum -a 256 -c docs/manifests/PUBLIC-RELEASE-MANIFEST-V0.2-CP4-R2.sha256
# Linux: sha256sum -c docs/manifests/PUBLIC-RELEASE-MANIFEST-V0.2-CP4-R2.sha256
cargo build --release --workspace --locked --offline
cargo test --release --locked --offline -p bqs-shield
python3 -B -I analysis/v0.2/cp2f/bqs_qsec_models_v7.py
python3 -B -I analysis/v0.2/cp4b/cp4b_bounds.py
python3 -B scripts/release/reproduce_cp4_snapshot.py
```

The compact `analysis/` tree retains the model code, test code, numerical fixtures, registries and selected core documents. The [complete historical R1 snapshot](https://github.com/azenyxx/Bitcoin-Quantum-Shield/tree/f5dfa7a77b8917d72b873947d343516db4eb9e94) retains the original paths, detailed proof notes and checkpoint manifests. The historical reproduction helper runs path-bound checks in an isolated copy of that revision; it does not modify the active tree. See [repository layout and evidence provenance](docs/REPOSITORY-LAYOUT.md).

- [Reproducibility guide and Native suite commands](docs/release/REPRODUCIBILITY-GUIDE.md)
- [Chart generation source](docs/report/generate_charts.py)
- [Roadmap](docs/ROADMAP.md) · [Changelog](docs/CHANGELOG.md)
- [Contribution guidelines](docs/CONTRIBUTING.md) · [Security policy](docs/SECURITY.md)
- [MIT license](LICENSE) · [Third-party notices](docs/THIRD_PARTY_NOTICES.md) · [Owner attestation](docs/public/OWNER-ATTESTATION-B2.md)
- [Claims errata](docs/public/CLAIMS-ERRATA-V0.1.md) · [Research limitations](docs/release/RESEARCH-LIMITATIONS.md) · [Findings overlay](docs/audit/FINDINGS-DISPOSITION-OVERLAY-V0.1.md)

Historical evidence and checkpoint manifests describe their original source snapshots. The current public manifest describes this documentation revision. The original release commit and any existing release tag are preserved.

## 22. Support the research

Bitcoin Quantum Shield is an open-source research initiative by Cyberdyne Systems. If you find this work valuable and would like to support continued development, mathematical research, reproducibility and independent security review, voluntary contributions are welcome.

**BTC mainnet:** `bc1qrxegtdynmn2rnhnu24gqvljlsxn83h5jhhwkk9`
