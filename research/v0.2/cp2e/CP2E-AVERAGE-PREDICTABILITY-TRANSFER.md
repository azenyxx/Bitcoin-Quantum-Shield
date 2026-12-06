# CP2E — Average-predictability extension of CP2C (F-V02-023)

Status: candidate, pending review.

## Theorem T2-avg
This is CP2C with one change: the worst-case entropy condition is replaced by averaged predictability. The model and the restrictions R1–R4 are otherwise those of CP2C. R2 for model A comes from the CP2E §7 coupling.

Define π_avg := E_r[max_z Pr[z ∈ S | r]], where S is the programmed set (leaf inputs and branch inputs) and r is the adversary's auxiliary information, including R. Then:

**Pr[win] ≤ N(N−1)/(2M) + (√ε_ref + 2Q′√π_avg)²**, with

**π_avg ≤ Σ_i Pred_avg(ℓ_i | r) + 2B/M²**, where Pred_avg(X | r) = E_r[max_x Pr[X = x | r]].

## Proof (changes to CP2C Step 4 only)
1. CP2C Steps 1–3 hold unchanged for each fixed (ρ⃗, r). In P*, S is independent of ρ⃗ given r, since leaf inputs and non-root child labels are independent of the root labels. Define π(r) := max_z Pr[z ∈ S | r].
2. Conditionally on (ρ⃗, r, H̃), CP2C's calculation gives E_S‖P_S ψ_t‖² = Σ_z ‖P_z ψ_t‖²·Pr[z ∈ S | r] ≤ π(r).
3. Minkowski in L²(S) then gives E_S[Pr₁ | ρ⃗, r, H̃] ≤ (X + Y)², where X := √p₀(ρ⃗, r, H̃) and Y := 2Q′√π(r).
4. Average over the **joint** experiment. Minkowski in L² of the joint measure gives E[(X + Y)²] ≤ (√E[X²] + √E[Y²])² = (√E[p₀] + 2Q′√E[π(r)])². This needs no independence between X and Y. It replaces CP2C's Jensen step, which treated the second term as a constant.
5. E[p₀] ≤ ε_ref, because the CP2C Step 5 bound holds for every fixed (ρ⃗, r). H̃ is independent of r by R4, and R4 holds for model A by DS1 and the CP2D coupling.
6. For each r, a union bound gives π(r) ≤ Σ_i max_z Pr[ℓ_i = z | r] + 2B/M². The branch part holds pointwise. Taking E_r gives the second display. ∎

## Scope
- The averaged statement **implies** CP2C, since Pred_avg ≤ 2^-s_worst. The converse fails.
- The CP2C thresholds (260/262, 300/302, 332/334) now apply to s_avg = −log₂ max_i Pred_avg(ℓ_i | r), because the formula is identical in π_avg.
- The worst-case value for actual leaves is 256 bits (CP2E §5). The two notions are not interchanged.
- Under model A, with the per-key independence of A-SEED-IND, Pred_avg(ℓ_i | r) = Pred_avg(ℓ_i | R).
- QSEC-50 objective and the ⅛ commitment budget are unchanged.
