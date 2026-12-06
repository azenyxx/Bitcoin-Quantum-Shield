# H320 Hidden-Input Proof Investigation (V0.2-CP1)

## 1. The existing theorem and its exact assumptions
**Source:** CFHL, arXiv:2010.11658, read in V0.2-CP1 as a web-reader extract; not hash-pinned.
- **Thm 5.7.** For a relation R and a k-parallel, q-query quantum oracle algorithm outputting x ∈ X^ℓ, y ∈ Y^ℓ:

  √p ≤ [[⊥ ⇒^{k,q} P^R]] + √(ℓ/M) ≤ Σ_{s=1}^{q} [[¬P_{s−1} →^{k} P_s]] + √(ℓ/M), with P_0 = ¬⊥ and P_q = P^R.

- **Thm 5.17.** If ¬P → P′ is k-non-uniformly strongly recognizable by 1-local properties, then

  [[¬P →^{k} P′]] ≤ max_{x,D} √(10 Σ_i P[U ∈ L_i^{x,D}]).

- **Example 5.18.** Preimage of the fixed value 0: [[¬PRMG →^{k} PRMG]] ≤ √(10k/M), hence **p ≤ (q√(10k/M) + 1/√M)² = O(kq²/M)**.
- **Model:**
  - H is uniformly random X → Y with |Y| = M.
  - k queries per round, q rounds, Q = kq in total.
  - The relation is fixed in advance.
  - The compressed-oracle database starts at ⊥.
  - No initial database from a challenger, and no oracle programming.
- **In QSEC units (Q total, worst case k = 1):** p ≤ (√10·Q + 1)²/M. At Q = 2^128 and M = 2^320, **p ≈ 2^-60.678** (fixed target).

## 2. Mismatch with the BQS commitment experiment
1. **Target dependence.** The root r = H320(…) is an oracle output on **hidden honest inputs**. It is not a value fixed independently of H.
2. **Prior queries.** The challenger's classical honest queries (leaf, branch and keygen) populate the oracle before the adversary runs. CFHL starts from an empty database.
3. **Dependency.** In multi-leaf trees, the root input consists of oracle outputs on hidden inputs, up to depth 32.
4. **Two success modes.**
   - Recovering the original opening is an inversion, limited by the entropy of the hidden input.
   - Producing an alternative opening (x′ ≠ x with H(x′) = H(x)) is a second-preimage-type event.
5. **Multiple targets.** T ≤ 2^40 roots, any-target.
6. **Shared SHA-512 oracle.** SLH-DSA H, T and H_msg also use SHA-512 (PO-H320-006).
7. **Format constraints.** These restrict the adversary's admissible x′ and do not help it.

## 3. Required transfer lemma (T1, single level; PO-H320-003)
Let x ← D with H∞(D) ≥ s, sampled independently of H, and let y = H(x) be computed by a classical challenger query. Then for every adversary making Q oracle queries:

Pr[A(y) outputs x′ with H(x′) = y] ≤ ε_1(Q, M) + ε_2(Q, s)

with explicit ε_1 ≈ c₁Q²/M (second-preimage / fresh hit) and ε_2 ≈ c₂Q²/2^s (finding the hidden input itself). **Constants are not known and are not asserted.**
- **T2 (PO-H320-004):** extend by induction over d ≤ 32 levels, with an explicit per-level loss.
- **T3 (PO-H320-005):** T targets; the expected shape is a factor-T loss in ε_1.
- **Candidate (PO-H320-002):** Thm 5.17 with L_x = {D : D(x) ∈ S}, |S| = T, suggests (Q√(10T/M) + √(T/M))² for a **fixed** set S. It is unverified, and in any case it is not the hidden-input case.

## 4. Candidate reduction approaches
| Approach | Idea | Status / issues |
|---|---|---|
| A. Compressed oracle with an initial database | Start the database with the honest classical entries {x_j ↦ y_j}. The progress measure is "the database holds x′ ∉ {honest inputs} with D(x′) ∈ {honest outputs}", plus a guessing event for hidden inputs. The per-query local property has probability ≈ (#targets)/M | **Preferred.** Needs an extension of Thm 5.7 to non-empty initial databases with secret entries, and a treatment of the adversary querying a hidden point |
| B. O2H / semi-classical reprogramming | Reprogram H at the hidden points to fresh values, making the targets independent and uniform, then apply the fixed-target bound | Standard, but loses a square root. The expected term shape is of order Q^1.5·2^{-s/2} (general knowledge; constants **not** retrieved), which would demand much larger s. Fallback only |
| C. Direct union over hidden points | Bound "adversary queries some hidden input" by guessing, then condition on it not happening | Conditioning on a quantum event is not straightforward. Needs A or B to be rigorous |

## 5. Issues to resolve
- **Adaptive queries:** handled natively by the compressed oracle (A), and needs care in B.
- **Target distribution:** y is marginally uniform but correlated with H at x.
- **Oracle programming:** none in A; required in B.
- **Dependency:** internal nodes are oracle outputs whose min-entropy, from the adversary's view, is high only while their inputs are unqueried, so a recursive guessing argument is needed. A merging alternative opening must also reproduce hidden sibling values (predicting a 320-bit hidden output).
- **Domain separation:** PO-H320-006 candidate. Honest SLH-DSA SHA-512 inputs begin with PK.seed. They enter an H320 tag-prefixed subdomain only if PK.seed starts with one of three ≥ 16-byte prefixes, which has probability ≤ 3·2^-128 per key and ≤ 3T·2^-128 overall. Formal subdomain independence still needs a citation or proof.
- **Entropy linkage:** the guessing term ε_2 is the E_KEY event of the A1 lemma when x is derived from seeds. Its requirement s ≳ 256 + log2 c₂ + 3 (for budget ⅛) is consistent with KEY-ENTROPY-ANALYSIS. This is an expected shape only.

## 6. Verdict
A rigorous quantitative transfer is **not currently supportable**:
- The retrieved theorem covers neither prior challenger queries nor oracle programming.
- The full CFHL text was not read past the extract limit.
- No source for an initial-database extension has been retrieved.

**PO-H320-003/004/005 remain OPEN.** If T1–T3 hold with small constants (≤ 2^10), the T = 2^40 multi-target term would be about 2^-20.68 · c, leaving margin. This is conditional and not claimed.

## 7. Proof plan for CP2
1. Obtain hash-pinned CFHL (full text) and identify every lemma on databases and local properties.
2. State T1 formally in the compressed-oracle framework with an initial database of secret honest entries. Prove the progress bound per round, then compose with Thm 5.7.
3. Prove the fixed-set lemma (PO-H320-002) and check the recognizability conditions.
4. Prove T2 by induction over depth (d ≤ 32) and T3 for T targets, with explicit constants.
5. Formalize PO-H320-006 (subdomain independence plus the prefix probability).
6. Evaluate at Q = 2^128, T ∈ {1 … 2^40}, s per the entropy specification.
7. Insert the result into PO-A1-002 with the KEY, LEAK and OTHER terms still visible.

**Acceptance:** every step carries a written proof checked by an independent reviewer. Constants are explicit. There is no reliance on unread theorem text.
