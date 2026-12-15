# CP2B-R1 — Recovery lemma remediation (F-V02-010)

**Status:** candidate, pending independent review. No status promotion.

## 1. Counterexample (reproduced)
Take T = 2 and Q = 0. With probability ½, X⃗ = (a, a); with probability ½, X⃗ = (b, c), where a, b, c are distinct. The adversary outputs a if y₁ = y₂ and b otherwise.

Pr[E_rec] = ½·1 + ½·(1 − 1/M)·1 + ½·(1/M)·0 = **1 − 1/(2M)**,

while the CP2B quantity Π = max_u Pr[u ∈ U] = ½. Since 1 − 1/(2M) > ½ for every M ≥ 1, the CP2B bound (1+2Q)²·Π fails.

Exact enumeration over all H : X → Y (r1_checks.py, case 1) confirms this for M = 2, 3, 4, 8.

## 2. The invalid step
**CP2B §4, step 1:** "The states ψ_t in world 0 are independent of U."

In world 0 the adversary receives y⃗ with y_i = c_{j(i)}, where j(i) is the class of index i under the equality partition K. So **ψ_t depends on K**, and K is a function of the indexed vector X⃗.

Whenever K is not a.s. constant given r, ψ_t is correlated with U. That invalidates the averaging step, which used max_u Pr[u ∈ U | r] with no conditioning on K.

**Scope.**
- Every other step of CP2B §4 (query-difference norm, hybrid, P_U ≤ Σ_u P_u, Minkowski) is unaffected.
- CP2B Lemmas P2 (fixed set) and A_T (planted alternatives) are **unaffected**: in A_T the reduction samples X⃗ itself, so K is known to it.

## 3. Lemma R_K (general duplicate patterns)
**Definitions.**
- K is the equality partition of indices: i ~ j iff x_i = x_j.
- Π_K := E_{r,K}[ max_u Pr[u ∈ U | r, K] ].

**Claim.** Under assumption (J) — (X⃗, r) jointly independent of H — for Q total queries:

**Pr[E_rec] ≤ (1 + 2Q)²·Π_K.**

**Proof.**
1. **Condition on (r, K = κ).** Then the number of classes T′ is fixed. Index the classes canonically (by smallest member), with representatives u_1..u_{T′}. Given κ these are pairwise distinct.
2. **Sample** H̃ uniformly and c_1..c_{T′} iid uniform, independent of everything. Equal values c_j = c_l (accidental collisions between distinct classes) are allowed.
3. **World 1.** H_U(u_j) = c_j and H_U(z) = H̃(z) otherwise, with y_i := c_{j(i)}. Given (X⃗, r), the values of a uniform H at the distinct points u_j are iid uniform and independent of H on the remaining points. Hence (H_U, y⃗) has exactly the real joint distribution of (H, (H(x_i))_i).
4. **World 0.** The oracle is H̃, with the same y⃗ and r. The adversary's state ψ_t is a function of (H̃, c⃗, r, κ) only. Since (H̃, c⃗) is independent of X⃗, **ψ_t is independent of U conditional on (r, κ)**. This is exactly the property that failed in CP2B, now restored by conditioning on κ.
5. **Steps 2–5 of CP2B §4,** applied conditionally on (r, κ), give Pr[E_rec | r, κ] ≤ (1+2Q)²·max_u Pr[u ∈ U | r, κ].
6. Average over (r, K). ∎

**Remarks.**
- No information is granted to the adversary: K is only conditioned on in the analysis. The bound also holds for an adversary that is additionally given K, because world-0 states then depend on (r, κ) in the same way.
- **Consistency with the counterexample:** Π_K = 1, which is ≥ 1 − 1/(2M).

## 4. Formulation A (pairwise distinct or fixed pattern)
If K is a.s. a function of r — in particular when the inputs are **pairwise distinct with probability 1**, or follow a **fixed duplicate pattern** — then Π_K = Π, and the original CP2B bound (1+2Q)²·Π is **valid**.

The necessary and sufficient structural condition for the CP2B argument is that y⃗ in world 0 carries no information about U beyond r. Given independent (H̃, c⃗), that holds iff K is determined by r.

## 5. Entropy conditions
1. **Conditioned on r and K:** if H∞(x_i | r, K = κ) ≥ s for every i and every (r, κ) in the support, then Π_K ≤ T·2^{-s}.
2. **Pairwise distinct / fixed pattern:** conditioning on K costs nothing, so the condition is H∞(x_i | r) ≥ s, giving Π_K = Π ≤ T·2^{-s}.
3. **Entropy loss from disclosing K (proved).** For any designated partition κ*: Π_K ≤ Π + Pr[K ≠ κ*].
   - *Proof:* Π_K = E_r Σ_κ max_u Pr[u ∈ U, K = κ | r]. The κ* term is ≤ max_u Pr[u ∈ U | r]; every other term is ≤ Pr[K = κ | r].
   - **Example:** with independent inputs (H∞(x_i | r, x_j) ≥ s) and κ* the discrete partition, Π_K ≤ (T + T(T−1)/2)·2^{-s}.
   - This route is **sufficient but pessimistic**; a tighter treatment of chance duplicates is open.
