# BQS-V0.2-CP2B-001 — Report

**Result: PASS (abstract multi-target single-level result; candidate pending independent review). BQS applicability: not claimed. QSEC128-NOT-ESTABLISHED (unchanged).**

**Baseline:** CP2A head fd4b2b3 (CP1 77b0421 is an ancestor). CP2A delta sha256 7251c9b0…417a verified; CP2A delta manifest OK.

## Results (CP2B-MULTI-TARGET-PROOF.md)
- **Assumption (J):** the hidden inputs and A's auxiliary information are jointly independent of H. The inputs may be mutually correlated.
- **Fixed target set (PO-H320-002):** ≤ T·(q√(10/M) + 1/√M)², by a union bound over targets plus CFHL Ex. 5.18. This equals the direct Thm 5.17 form.
- **Planted alternative preimages:** ≤ T·((Q+T)√(10/M) + 1/√M)². The CP2A shift reduction generalizes, with T extra classical queries. No entropy is needed, and duplicates are harmless.
- **Recovery** (including cross-target openings): ≤ (1+2Q)²·Π, with Π ≤ Σ_i Pred(x_i). This uses a direct hybrid and needs no independence among the inputs.
- **Honest target collisions:** ≤ T²/(2M); already covered by the recovery event.
- **Sequential worst case:** parallel queries are simulated exactly by sequential ones. Q = 0 is handled separately.

| T | ε_alt (log2 ≤) | s for total < ½ | s for total ≤ ⅛ |
|---|---|---|---|
| 1 | −60.68 | 260 | 262 |
| 2^40 | −20.68 | 300 | 302 |

Decisions are exact rational comparisons; displayed logs are approximations.

## CP2A addendum
- Joint independence clarified.
- Query conversion justified by sequential simulation; Q = 0 handled.
- Tightness qualified.
- Exact vs displayed values distinguished.
- **The supervisor's improved recovery constant (1+2q√k)² is confirmed**, and the thresholds **260 / 262** are confirmed exactly. This remains a candidate pending review.

## Remaining obligations
- Independent review of the CP2A/CP2B lemmas.
- Hash-pinned CFHL.
- T2 (dependent roots).
- PO-H320-006.
- T1-ENT: BQS leaf predictability ≤ 2^-302 per input at T = 2^40, for the ⅛ budget.
- Keygen-cost query units (F-126).

## Preservation
Additions only, under `research/v0.2/cp2b/`. The CP1 and CP2A files are byte-identical. No source, frozen evidence or status changes.

## Resources
- Percentage consumption is unavailable.
- About 52 s of commands.
- 2 shell calls + 1 delivery = 3 of 8. $0 spend; no subagents.

## Interpretation calls
1. The union bound over a fixed set is used instead of re-deriving the Thm 5.17 recognizability for sets. The two are numerically identical.
2. Single-level targets are stated as an explicit architectural assumption.
