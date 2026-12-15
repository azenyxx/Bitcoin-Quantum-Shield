# BQS V0.2 — CP8 scientific boundaries and next proof obligations

**Cyberdyne Systems · CP8.5 frozen research boundary · KEEP-CONDITIONAL**

## 1. Principal security objective

For each canonical A1–A4 experiment, QSEC-50 is the base-2 logarithm of the minimum counted quantum oracle-query budget achieving success probability at least 1/2. The sufficient target is $\mathrm{Adv}_P(2^{128})<1/2$ for every applicable canonical profile $P$. Parallel queries count individually; adversarial precomputation and final verification count toward the budget. Classical signing queries and physical resource costs are separate. The claimed objective is not yet established.

The restricted A1-R candidate requires the original assumptions: independent quantum-accessible random-oracle SHA-512 and SHA-256, truncation model, honest trees, one independently generated/preassigned key per leaf, no key/subtree reuse or post-keygen selection, pre-disclosure, seed-independent initial auxiliary data/topology (except published-root-derived information), no oracle-dependent advice, and specification conformance. A-SEED-IND is stronger than a conditional seed entropy statement. Production seed source, joint independence, DRBG and key indexing remain open.

## 2. CP5 quantitative result (arithmetic only)

The frozen integrated candidate bound uses $M=2^{320}$, $Q'=Q+34$:

$$\begin{aligned}
\mathrm{Adv}_{H320}(Q)&\leq\varepsilon_{\mathrm{domain}}+\varepsilon_{\mathrm{duplicate}}+\varepsilon_{\mathrm{collision}}+\left(\sqrt{\varepsilon_{\mathrm{ref}}}+2Q'\sqrt{\pi_{\mathrm{avg}}}\right)^2,\\
\pi_{\mathrm{avg}}&\leq L\,\mathrm{Pred}_{\mathrm{avg}}(\mathrm{leaf}\mid R)+2B/M^2.
\end{aligned}$$

The conditional Lemma K candidate gives

$$\mathrm{Pred}_{\mathrm{avg}}(\mathrm{leaf}\mid R)\leq\frac{\big((C+2)(2C+3)(3C+4)\big)^{1/4}}{2^{384}}.$$

At $C=274943$, approximately 369.80 bits of averaged leaf min-entropy are conditional on this lemma (369 numerically certified); the conservative $C\leq2^{20}$ case gives approximately 368.35 bits. The sufficient stress threshold is 334 bits. At $T\leq2^{40}$, depth $\leq32$, $L\leq2^{72}$ and $Q=2^{128}$, the actual-C maximum is $5.97624543\times10^{-7}$; conservative-C upper enclosure is $[5.9865457394298,5.9865457394299]\times10^{-7}$. CP5 C++ reproduces 50/50 frozen rows and 107/107 arithmetic predicates, with ten numeric regression assertions. The exact-rational upper enclosure is a numerical check of the candidate formula, not a validation of its hypotheses or QROM proof.

$$\boxed{\mathrm{Adv}_{A1\text{-}R}(2^{128})\leq6\times10^{-7}<1/2}$$

Under the stated candidate assumptions only. Canonical A1 is not established. See the [frozen numerical output](../../../analysis/v0.2/cp5/cpp-numerical-qualification-001/scenarios.txt) and [reference implementation](../../../analysis/v0.2/cp5/cpp-numerical-qualification-001/).

## 3. Scientific review status

The CP5 review classified C1–C13; numerical arithmetic is accepted within scope, while CFHL external reference pinning, shared-domain and dependent-Merkle proof steps, fourth-moment/keygen accounting, integrated composition, canonical game mapping and implementation conformance require scientific review. The 50-row arithmetic evaluation is not independent peer review. The CP4 post-disclosure proof-route ceilings are not security levels or attacks. In particular the existing route $B_{UD}(q)=192q/2^{128}$ exceeds the admissible budget at $q=2^{128}$; the threshold near 119.415 bits is a limitation of that proof route, not a proven attack complexity. A2–A4 are open.

## 4. Open obligations and CP9 handoff

| Obligation | Frozen status |
|---|---|
| MT-K / dependent Merkle / domain separation / averaged predictability | Conditional candidates / independent review required |
| Lemma K / H320 composition | CONDITIONAL CANDIDATE |
| A1-R | CONDITIONAL CANDIDATE |
| Canonical A1–A4 | OPEN |
| T2-DUP, F-126, key indexing and AMB-22 | OPEN / UNRESOLVED |
| A-ENT, A-SEED-IND, PO-KEY-001, O-SEED-DRBG | OPEN |
| D7 / AMB-2 | BLOCKING / UNRESOLVED |
| A-AUTH-SIGN | NOT ADOPTED |
| PO-BIND-001 | CANDIDATE |
| PO-IMPL-001 / 002 | OPEN; empirical correspondence is not refinement proof |
| A1-INC / PO-A1-001 | CANDIDATE, first proposed logical formalization |
| Machine-checked BQS cryptographic proofs at CP8.5 | 0 |
| End-to-end security composition | NOT ESTABLISHED |

A1-INC concerns a logical event inclusion for a specification-conformant verifier in the applicable model. It is not itself a probability bound. Canonical probability mapping, probabilistic QROM proof, signature security and implementation refinement must be discharged separately. No CP9 work or proof assistant output is included in this release.

$$\boxed{\mathrm{QSEC}_{50}\geq128\quad\text{(research objective)}}$$

**Full-system qualification: QSEC128-NOT-ESTABLISHED.** The architecture remains KEEP-CONDITIONAL. No scientific claim is promoted on the basis of native-node testing.
