# CP2B — Multi-target hidden-input security (single level): statement and proof

**Status:** candidate, pending independent review. No verification status promoted. Not applied to real BQS leaves or to dependent Merkle trees.

## 1. Experiment MT(T)
- **Oracle.** H : X → Y is uniformly random, |Y| = M (M = 2^320), with quantum access O_H|z,w⟩ = |z, w ⊕ H(z)⟩.
- **Joint independence assumption (J).** The hidden inputs X⃗ = (x_1, …, x_T) and the auxiliary information r given to the adversary are **jointly independent of H**. They may be arbitrarily correlated with each other. r includes public data and any other oracles available to A.
- **Challenger.** Publishes y_i = H(x_i) for i = 1..T. These evaluations are not counted in Q.
- **Adversary.** A(y⃗, r) makes **Q total queries** and outputs (i, x′). It wins if H(x′) = y_i.
- **Distinct inputs.** U = {x_1, …, x_T} is the set of **distinct** hidden inputs, with T′ = |U| ≤ T. Duplicate inputs (x_i = x_j) give duplicate targets and are handled by working with U.
- **Query units.** A k-parallel query equals k sequential queries on separate registers, so any adversary with Q total queries is simulated exactly by a sequential one (k = 1, q = Q). **All bounds below are stated for that worst case.** For Q = 0, take q = 0.

**Events** (every win lies in their union):
- **E_rec:** x′ ∈ U. This covers recovering an original input and **cross-target openings**: outputting x_j with H(x_j) = y_i for j ≠ i, which arises from duplicates or honest target collisions.
- **E_alt:** x′ ∉ U and H(x′) ∈ {y_1, …, y_T}.

## 2. Lemma P2 (fixed target set; PO-H320-002)
For any fixed S ⊆ Y with |S| ≤ T and any sequential q-query algorithm B:

Pr[B outputs x′ with H(x′) ∈ S] ≤ T·(q·√(10/M) + 1/√M)².

**Proof.**
- Pr[H(x′) ∈ S] = Σ_{s∈S} Pr[H(x′) = s].
- For each fixed s, the oracle H ⊕ s is uniformly random and is simulated with one query per query, so "output a preimage of s" reduces to "output a preimage of 0".
- CFHL Example 5.18 (as read; supervisor-confirmed at p. 17; not hash-pinned) gives each term ≤ (q√(10/M) + 1/√M)². ∎

This union bound matches the direct application of CFHL Thm 5.17 with |S| = T term by term: T(10q² + 2q√10 + 1)/M in both cases. No precision is lost.

## 3. Lemma A_T (planted alternative preimages)
Under (J):

**Pr[E_alt] ≤ T·((Q + T)·√(10/M) + 1/√M)².**

**Proof (exact-distribution reduction, generalizing CP2A §3).**
1. B^G samples (X⃗, r), so U = {u_1..u_{T′}}. It also samples c₀ and d_1..d_{T′} uniformly and independently of everything else.
2. B makes T′ classical queries g_j = G(u_j). At most T rounds are added.
3. B runs A(y⃗, r) with y_i = c₀ ⊕ d_{j(i)}, where u_{j(i)} = x_i. It answers each query with one G query followed by oracle-free operations:
   - XOR c₀;
   - if z = u_j, XOR g_j ⊕ d_j.

   So H_sim(z) = G(z) ⊕ c₀ for z ∉ U, and H_sim(u_j) = c₀ ⊕ d_j.
4. **Distribution.** H_sim restricted to X∖U is a shift of uniform G by c₀, and the values at U are c₀ ⊕ d_j with d independent. Hence H_sim is uniform and independent of (X⃗, r), with y_i = H_sim(x_i). This is exactly MT(T).
5. **Success transfer.** If x′ ∉ U and H_sim(x′) ∈ {y_i}, then G(x′) ∈ S_ρ := {d_j}, a set fixed by B's randomness ρ and independent of G, with |S_ρ| ≤ T.
6. Apply Lemma P2 for each fixed ρ with q″ = Q + T′ ≤ Q + T, then average over ρ. ∎

No entropy is needed, and duplicates are harmless: S_ρ only shrinks.

## 4. Lemma R_T (multi-target recovery; direct hybrid)
Define

Π := E_r[ max_u Pr[u ∈ U | r] ] ≤ Σ_i Pred(x_i), where Pred(x_i) := E_r[ max_u Pr[x_i = u | r] ].

Then:

**Pr[E_rec] ≤ (1 + 2Q)²·Π.**

If H∞(x_i | r) ≥ s for every i and r, then **Pr[E_rec] ≤ (1 + 2Q)²·T·2^{-s}**.

Only marginal predictability of each x_i is used. Independence **among** the x_i is **not** required.

**Proof.**
1. Fix r. Let H̃ be uniform and c_1..c_{T′} uniform, all independent of U.
   - **World 1 (real):** H_U(z) = c_j if z = u_j, otherwise H̃(z). This is uniform with H_U(x_i) = y_i, so it has exactly the MT(T) distribution.
   - **World 0:** the base oracle is H̃ and the inputs are the same (y⃗, r). The states ψ_t in world 0 are **independent of U**.
2. **Query difference.** O_{H_U} and O_{H̃} differ only on query states z ∈ U, where both are unitary. Hence ‖(O_{H_U} − O_{H̃})ψ‖ ≤ 2‖P_U ψ‖, with P_U the projector onto z ∈ U.
3. **Hybrid.** ‖φ_Q − ψ_Q‖ ≤ 2Σ_{t=1}^{Q} b_{U,t}, where b_{U,t} = ‖P_U ψ_t‖.
4. **Success.** With a_U := ‖Π_U ψ_out‖ (output register in U), Pr[x′ ∈ U | U] ≤ (a_U + 2Σ_t b_{U,t})².
5. **Averaging over U.**
   - P_U ≤ Σ_{u∈U} P_u, so b_{U,t}² ≤ Σ_{u∈U} b_{u,t}². Likewise a_U² = Σ_{u∈U} a_u².
   - Therefore E_U[a_U²] ≤ π·Σ_u a_u² ≤ π and E_U[b_{U,t}²] ≤ π·Σ_u b_{u,t}² ≤ π, where π = max_u Pr[u ∈ U | r].
   - Minkowski's inequality in L²(U) gives E_U[(a_U + 2Σ_t b_{U,t})²] ≤ π·(1 + 2Q)².
6. Average over r. ∎

**Single-target case (supervisor's proposal confirmed).** T = 1 gives ε_rec ≤ (1 + 2q√k)²·Pred, improving CP2A's (1 + 4q√k)². It uses no marking oracle: the modified oracle is compared directly with the independent base oracle.

## 5. Theorem MT
Under (J), for Q total queries (Q ≥ 0):

**Pr[win] ≤ T·((Q+T)·√(10/M) + 1/√M)² + (1 + 2Q)²·Π**

**Honest target collisions** (H(u_a) = H(u_b) for a ≠ b) occur with probability ≤ T′(T′−1)/(2M) (≤ 2^-241 at T = 2^40). They are **not** subtracted: cross-target openings are already counted in E_rec.

## 6. Numbers (exact rational decisions; t2b_bounds.py; displayed log2 values are approximations rounded up)
Q = 2^128, M = 2^320, Π ≤ T·2^{-s}:

| T | log2 ε_alt ≤ | smallest s with total < ½ | smallest s with total ≤ ⅛ |
|---|---|---|---|
| 1 | −60.678070 | **260** | **262** |
| 2^10 | −50.678070 | 270 | 272 |
| 2^20 | −40.678070 | 280 | 282 |
| 2^30 | −30.678070 | 290 | 292 |
| 2^40 | −20.678070 | **300** | **302** |

The thresholds are **sufficient** conditions under these bounds, not necessary ones. A **1/8 commitment-layer budget at T = 2^40 needs s ≥ 302 bits of per-input conditional min-entropy**.

## 7. Applicability
- These are **abstract** results for single-level hidden-input commitments under (J). No claim is made about real BQS leaves: independence from the keygen oracles (PO-H320-006) and leaf predictability (T1-ENT) are open.
- No claim is made about dependent Merkle roots (T2).
- **Architectural assumption made explicit:** each published target is a **single-level** oracle output on a hidden input. Multi-level roots are outside (J), because their inputs are oracle outputs.
