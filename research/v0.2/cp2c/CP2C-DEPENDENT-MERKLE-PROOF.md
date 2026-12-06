# CP2C — Dependent Merkle commitment security (T2 / PO-H320-004, forest extension toward PO-H320-005)

**Status:** candidate, pending independent review. No status promotion. Abstract model only.

## 1. Model and restrictions (explicit; not BQS lifecycle properties)

**Oracles (idealization I-DOM).** The leaf domain H_L and the branch domain H_B are **independent** uniformly random functions into Y, |Y| = M = 2^320. Transfer from the shared SHA-512 construction is PO-H320-006 and is **not** established here.

**Verifier (accepted opening language, `crates/bqs-native/src/lib.rs`).** An opening is (ver, ℓ, c_1..c_m) with ver = LEAF_VERSION_320, any byte string ℓ, and 0 ≤ m ≤ 32. The verifier computes:
- v_0 = H_L(ver ‖ compactsize(|ℓ|) ‖ ℓ);
- v_j = H_B(sort(v_{j−1}, c_j)) for j = 1..m;
- and accepts for target τ iff v_m = ρ_τ.

It makes V := m + 1 ≤ 33 oracle queries. **Paths of any length 0..32 and any topology are allowed**; the adversary is not restricted to the honest tree shape.

**Honest forest.**
- T disjoint trees. Tree τ has n_τ ≥ 1 leaves with hidden leaf inputs ℓ_{τ,i}, and is built by `merkle_320`: pairs are combined left to right, and an odd unpaired node is promoted unchanged.
- **L** = Σ n_τ leaf evaluations; **B** = Σ (n_τ − 1) branch evaluations; **N** = L + B node evaluations.
- Root labels ρ_τ are published. The topology (n_τ) may be public, as part of r.

**Restrictions.**
- **(R1)** Disjoint trees.
- **(R2)** Leaf inputs pairwise distinct across the whole forest, with probability 1.
- **(R3)** No internal-node value is disclosed.
- **(R4)** (leaf inputs, r) are jointly independent of (H_L, H_B).
- **Entropy:** s := min_{τ,i} H∞(ℓ_{τ,i} | r), worst case over r.

**Win.** The adversary A(ρ⃗, r) makes Q oracle queries and outputs (τ, opening). It wins if the verifier accepts for target τ.

## 2. Theorem T2 (single tree is T = 1)

**Pr[win] ≤ N(N−1)/(2M) + ( √ε_ref + 2(Q+33)·√π )²**

where:
- ε_ref = T·((Q+33)·√(10/M) + 1/√M)²
- π = L·2^{-s} + 2B/M²

## 3. Proof

### Step 1 — Exact lazy-sampling form of the real experiment (P)
Evaluate the forest bottom-up, sampling each oracle value lazily:
- each leaf input (distinct by R2) receives a fresh uniform label;
- each branch input receives a fresh uniform label unless the same branch input occurred earlier, in which case it reuses the earlier value;
- all other points are uniform.

This is exactly a uniformly random (H_L, H_B) together with honest evaluation. So **P ≡ real**, with no approximation.

### Step 2 — Independent node-label experiment (P*) and coupling
**P\*.** Sample independent uniform labels λ_{τ,i} for every leaf and μ_k for every branch node. Branch inputs are β_k := sort(labels of k's two children); promotion passes a child's label upward unchanged. Program
- H_L*(ℓ_{τ,i}) = λ_{τ,i},
- H_B*(β_k) = μ_k (if branch inputs repeat, the first one in canonical order wins),
- and use independent uniform base oracles H̃ elsewhere.

Publish ρ_τ, the label of each tree's top node (a leaf label λ if n_τ = 1).

**Bad event.** E_coll is the event that two distinct honest nodes receive equal labels in P*.
- Each branch node's two children are distinct nodes with exactly one parent. Hence two distinct branch inputs can coincide only if some label equality between distinct nodes occurs.
- Off E_coll, all branch inputs are distinct, no programming conflict occurs, and P and P\* coincide **sample-wise** under the natural coupling (same labels, same oracle).
- Therefore |Pr_real[win] − Pr_{P*}[win]| ≤ Pr[E_coll] ≤ N(N−1)/(2M).
- No conditioning on a good event is used.

### Step 3 — Predictability of the programmed set
Let S = {ℓ_{τ,i}} ∪ {β_k} (leaf and branch domains are disjoint). Condition on (ρ⃗, r). For any point z:
- **Leaf inputs.** These are independent of the labels, so Pr[ℓ_{τ,i} = z | ρ⃗, r] = Pr[ℓ_{τ,i} = z | r] ≤ 2^{-s}.
- **Branch inputs.** Under (R1), **no child of a branch node is a root of any tree**: roots have no parent, and trees are disjoint. So the two child labels of β_k are independent uniform labels, independent of ρ⃗. (They are distinct label variables; equal *values* are allowed.) Hence Pr[sort(a,b) = (z₁,z₂)] ≤ Pr[(a,b) = (z₁,z₂)] + Pr[(a,b) = (z₂,z₁)] ≤ 2/M², with 1/M² if z₁ = z₂.
- **Union bound:** max_z Pr[z ∈ S | ρ⃗, r] ≤ L·2^{-s} + 2B/M² = π.

**Where the assumptions enter.** Without (R1) a root label could be reused as a child label, and the input of some other tree's branch would no longer be independent of ρ⃗. Shared subtrees and repeated leaves violate (R1)/(R2). A count of nodes alone would not bound predictability; the 2/M² bound uses the independence of the two sibling labels.

### Step 4 — Quantum hybrid (programmed vs reference oracle)
**The algorithm B.** B runs A and then the verifier on A's output. It is sequential, with Q′ := Q + 33 queries, and the win event is a projector on B's final state. The verifier's queries are included because a genuine opening is accepted only through them.

**Two worlds.** World 1 uses the programmed oracle O_{H*}. World 0 uses the independent base oracle H̃, with the **same** (ρ⃗, r).

**Independence.** The world-0 states ψ_t are functions of (H̃, ρ⃗, r) only. Given (ρ⃗, r), S depends only on the leaf inputs and on the non-root labels, both independent of H̃. Hence **ψ_t is independent of S given (ρ⃗, r)**.

**Norm bounds.**
- O_{H*} and O_{H̃} differ only on query states z ∈ S, so ‖(O_{H*} − O_{H̃})ψ‖ ≤ 2‖P_S ψ‖, and ‖φ_{Q′} − ψ_{Q′}‖ ≤ 2Σ_t ‖P_S ψ_t‖.
- √Pr₁[win] ≤ √p₀ + ‖φ − ψ‖, where p₀ is the world-0 success probability (independent of S).
- Minkowski in L²(S | ρ⃗, r), with E_S‖P_S ψ_t‖² ≤ Σ_z ‖P_z ψ_t‖²·Pr[z ∈ S] ≤ π, gives
  E_S[Pr₁] ≤ (√p₀ + 2Q′√π)².
- Averaging over (ρ⃗, r, H̃) and applying Jensen (E[(√p₀ + c)²] ≤ (√E[p₀] + c)²) gives
  **Pr_{P*}[win] ≤ (√E[p₀] + 2Q′√π)²**.

Amplitudes (norms) and probabilities are combined only through these inequalities.

### Step 5 — Reference-world success
In world 0 the oracle H̃ (on the disjoint union of the two domains) is uniform and independent of ρ⃗, and ρ⃗ is a set of ≤ T values.

A win requires B's **final** verifier query, at the leaf input (m = 0) or at the last branch input, to output some ρ_τ. Outputting that final input therefore solves fixed-target-set preimage search. For each fixed ρ⃗, CP2B Lemma P2 (a union bound over CFHL Example 5.18; CFHL **not hash-pinned**) with Q′ sequential queries gives

**E[p₀] ≤ T·(Q′√(10/M) + 1/√M)² = ε_ref.**

### Step 6 — Composition
Pr_real ≤ Pr[E_coll] + Pr_{P*} ≤ N(N−1)/(2M) + (√ε_ref + 2Q′√π)². ∎

## 4. Coverage of the required cases
1. **Genuine opening recovery:** hybrid term (verifier queries on S).
2. **Alternative leaf or path:** reference term.
3. **Merging into an honest internal node:** hybrid term, via query mass on the branch inputs β_k.
4. **Cross-tree openings:** union over T roots in ε_ref.
5. **Repeated leaves or shared subtrees:** **excluded** by (R1)/(R2). Open obligation **T2-DUP**, which needs the R_K-style conditioning of CP2B-R1 together with label sharing.
6. **Accidental hash collisions:** E_coll.
7. **Variable-length paths:** any m ≤ 32 is allowed, at a cost of ≤ 33 queries.

## 5. Numbers (cp2c_eval.py; rational upper bounds on every square root; decisions are exact)
Full binary forest: L = T·2^d, B = T·(2^d − 1). Q = 2^128, M = 2^320.

| T | d | L | ε_ref (log2 ≤) | s for total < ½ | s for total ≤ ⅛ |
|---|---|---|---|---|---|
| 1 | 0 | 1 | −60.68 | 260 | 262 |
| 1 | 32 | 2^32 | −60.68 | 292 | 294 |
| 2^40 | 0 | 2^40 | −20.68 | 300 | 302 |
| 2^40 | 8 | 2^48 | −20.68 | 308 | 310 |
| 2^40 | 16 | 2^56 | −20.68 | 316 | 318 |
| 2^40 | 32 | 2^72 | −20.68 | **332** | **334** |

The full grid (T ∈ {1, 2^10, 2^20, 2^30, 2^40}, d ∈ {0, 1, 8, 16, 32}) is in cp2c_eval_output.txt.

- **Limiting term:** the leaf-input predictability L·2^{-s}. The requirement is roughly s ≥ 262 + log2 L for the ⅛ budget.
- **Negligible terms:** the collision term (≤ 2^-175 at N ≈ 2^73) and the branch term 2B/M².
- **Qualifying envelopes at T = 2^40 under the ⅛ budget:**
  - s = 302 → L ≤ 2^40;
  - s = 320 → L ≤ 2^58;
  - s = 336 → L ≤ 2^74.

The full stress envelope (2^72 leaves) needs **s ≥ 334**. The objective is not lowered. These are sufficient thresholds for the abstract model, not properties of BQS leaves.
