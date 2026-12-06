# CP2A — Lemma T1 (single hidden-input transfer): statement and proof

## 1. Setting and query units
- **Oracle.** X is a finite set, Y = {0,1}^n, M = |Y| = 2^n (n = 320 for H320). H : X → Y is uniformly random. Quantum access is O_H|z,w⟩ = |z, w ⊕ H(z)⟩.
- **Query model.** An adversary A runs q rounds; each round makes k parallel queries. **Q = kq** is the total query count, matching A-QUERY-MODEL.
- **Target.** D is a distribution on X; x ← D is sampled **independently of H**. The challenger publishes y = H(x). The challenger's evaluation is not counted in Q.
- **Prediction bound.** For the auxiliary randomness r in A's view, independent of H (A's other oracles, public data), let Pred := E_r[max_{x*} Pr[x = x* | r]]. If H∞(x | r) ≥ s for every r, then Pred ≤ 2^{-s}.
- **Events.** A(y) outputs x′.
  - E_rec : x′ = x (original-input recovery).
  - E_alt : x′ ≠ x and H(x′) = y (alternative preimage).
  - Win = E_rec ∪ E_alt, a disjoint union.

## 2. Lemma T1

**Pr[Win] ≤ ε_alt + ε_rec**, with:
- ε_alt = ((q+1)·√(10k/M) + 1/√M)²
- ε_rec = (1 + 4q√k)²·Pred ≤ (1 + 4q√k)²·2^{-s}

**In total-query units** (using q√k ≤ Q and (q+1)√k ≤ Q + √k):
- ε_alt ≤ ((Q + √k)·√(10/M) + 1/√M)²
- ε_rec ≤ (1 + 4Q)²·2^{-s}

The worst case is k = 1, where these become ((Q+1)√(10/M) + 1/√M)² and (1 + 4Q)²/2^s.

**Status of the two terms.**
- ε_alt is **conditional on CFHL Example 5.18 as read** (not hash-pinned; SOURCE-NOTE.txt). It needs **no entropy** and holds even if x is public.
- ε_rec is **self-contained** (proof below).

## 3. Proof of ε_alt: reduction to the fixed-target preimage of 0

**Source statement used** (CFHL Thm 5.7 + Thm 5.17 → Example 5.18):
- for a uniformly random G : X → Y, an empty initial database, the fixed relation "output x′ with G(x′) = 0", and any k-parallel q′-round algorithm,
- **Pr ≤ (q′·√(10k/M) + 1/√M)²**.

**Reduction B^G:**
1. Sample x₀ ← D and c ← Y uniformly, both independent of G.
2. Make one classical query to obtain g₀ = G(x₀). This is one round of one query, and 1 ≤ k.
3. Run A(c). Answer each of A's parallel queries |z,w⟩ with one G query, |z,w⟩ ↦ |z, w ⊕ G(z)⟩, followed by oracle-free unitaries:
   - XOR c into w;
   - if z = x₀, XOR g₀ into w (controlled on the z register).
   
   So A sees H_sim(z) = G(z) ⊕ c ⊕ [z = x₀]·g₀, i.e. H_sim(x₀) = c and H_sim(z) = G(z) ⊕ c for z ≠ x₀.
4. Output A's x′ with claimed value 0.

**Correct distribution.**
- The map (c, G|_{X∖{x₀}}) ↦ (H_sim(x₀), H_sim|_{X∖{x₀}}) = (c, G|_{X∖{x₀}} ⊕ c) is a bijection of uniform inputs, so H_sim is a uniformly random function. It is independent of x₀, with H_sim(x₀) = c = y.
- Hence (x₀, H_sim, c) has exactly the distribution of the real (x, H, H(x)).

**Success transfer.** If A outputs x′ ≠ x₀ with H_sim(x′) = c, then G(x′) = 0. So Pr[E_alt] ≤ Pr[B finds a 0-preimage of G].

**Query count.** B is k-parallel with q′ = q + 1 rounds. Example 5.18 therefore gives ε_alt. B's internal randomness is independent of G, and the bound holds for every fixed value of it. ∎

## 4. Proof of ε_rec: reduction to unstructured search (self-contained)

**Oracles.** F_x|z,b⟩ = |z, b ⊕ [z = x]⟩, and F_∅ = identity.

**Reduction B′:**
1. Fix randomness r = (H̃, c, and any oracles or public data of A independent of H). H̃ : X → Y is uniform and c ← Y. Only F queries are counted.
2. Simulate each query of A with **two** F queries:
   - compute b = [z = x] into a fresh ancilla;
   - XOR H̃(z) if b = 0, or c if b = 1;
   - uncompute b.
3. Under F_x, A's oracle is H_sim(z) = H̃(z) for z ≠ x and H_sim(x) = c. This is uniform with H_sim(x) = c = y: exactly the real experiment. Output A's x′.
4. B′ makes T = 2q rounds of k parallel F queries.

**Hybrid argument.**
- Let ψ_t be the state before F-round t when run with F_∅. It is **independent of x**.
- Let φ_t^x be the same state under F_x.
- Let P_x project onto basis states where some query register equals x. Then F_x^{⊗k} − F_∅^{⊗k} is supported on range(P_x) and has norm ≤ 2. Hence ‖φ_T^x − ψ_T‖ ≤ 2Σ_t b_{x,t} with b_{x,t} := ‖P_x ψ_t‖.
- Each basis state has at most k distinct query values, so Σ_x b_{x,t}² ≤ k.
- With a_x := ‖Π_x ψ_out‖ (the output-register projection, after the same final unitary), Σ_x a_x² ≤ 1 and Pr[x′ = x | x, r] ≤ (a_x + 2Σ_t b_{x,t})².

**Averaging.**
- Pr[E_rec | r] = Σ_x D_r(x)(a_x + 2Σ_t b_{x,t})² ≤ max_x D_r(x)·‖a + 2Σ_t b_t‖₂².
- By Minkowski, ‖a + 2Σ_t b_t‖₂ ≤ 1 + 2T√k = 1 + 4q√k.
- Averaging over r gives ε_rec. ∎

## 5. Tightness and numbers
Both terms are tight up to constants:
- ε_alt matches the Grover second-preimage rate Θ(Q²/M).
- ε_rec matches Grover search over the support of D, Θ(Q²·2^{-s}).

Exact-rational evaluation (t1_bounds.py; log2 rounded up) at Q = 2^128, k = 1, M = 2^320:

| Quantity | log2 upper bound |
|---|---|
| ε_alt | −60.678070 |
| ε_rec, s = 256 | +4.000001 (vacuous) |
| ε_rec, s = 263 | −2.999999 |
| ε_rec, s = 320 | −59.999999 |

**Sum < ½ requires s ≥ 262; sum ≤ ⅛ requires s ≥ 264** (integer s).

## 6. Applicability to BQS (single leaf, depth 0, one target): NOT established
**Mapping:**
- H = the H320 leaf-tag subdomain of SHA-512 (A-RO-SHA512, A-TRUNC);
- x = ver ‖ compactsize ‖ script(PK.seed, PK.root);
- y = root.

**Obstructions:**
1. **Independence.** PK.root is computed by SLH-DSA keygen with SHA-512 (H, T_l) and SHA-256 (F, PRF). If SHA-512 is one random oracle, x depends on that oracle. T1 applies only if the H320 leaf subdomain is an **independent** oracle (PO-H320-006, out of scope; CP1 candidate).
2. **Entropy (new obligation T1-ENT).**
   - What is needed is Pred(x | public, SHA-256, SLH-DSA SHA-512 domain) ≤ 2^{-262} (or 2^{-264} for budget ⅛).
   - Rigorously, only Pred ≤ Pr[guess PK.seed] = 2^{-256} is known, assuming PK.seed is uniform and independent. That is **insufficient**.
   - Bounding the contribution of PK.root requires the preimage structure of SK.seed ↦ PK.root under the keygen oracles (a max-load argument). This is unproven.
   - A **single 256-bit master seed** gives Pred ≥ 2^{-256}, so ε_rec is vacuous.
3. **Units.** Q counts H320 queries only. In total-query units (A-QUERY-MODEL), seed search also pays for keygen evaluations per candidate (F-126). T1 does not use this, so it is conservative in that direction.
4. **Auxiliary data.** Data computable from y and independent randomness (funding txid, amounts) is admissible. Wallet metadata or derivation leakage is excluded (E_LEAK).
5. **Scope.** Depth-0 trees and a single target only. T2 and T3 are open.
