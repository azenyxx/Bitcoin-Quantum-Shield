# BQS-V0.2-CP2C-001 — Report

**Overall: PASS for the restricted abstract model (candidate pending independent review). QSEC128-NOT-ESTABLISHED (unchanged).**

**G1.** Base fc40282 verified; CP2B-R1 delta sha256 c15606f8…8a5e matches; CP1, CP2A, CP2B and CP2B-R1 manifests OK. All earlier artifacts are byte-identical.

## Result (CP2C-DEPENDENT-MERKLE-PROOF.md)
Under I-DOM (independent leaf and branch random oracles) and the restrictions R1–R4 (disjoint trees, pairwise-distinct leaf inputs, no internal disclosure, joint independence):

**Pr[win] ≤ N(N−1)/(2M) + (√ε_ref + 2(Q+33)√π)²**

with ε_ref = T((Q+33)√(10/M) + 1/√M)², π = L·2^-s + 2B/M², and the verifier's ≤ 33 queries included.

**Method:**
- exact lazy-sampling form of the real experiment;
- coupling to an independent-label experiment (failure ≤ N(N−1)/(2M), with no conditioning);
- a programmed-vs-reference hybrid with explicit norm bounds, relying on the fact that no child label is a root;
- a reduction of reference-world success to the fixed-target-set bound.

## Verdicts
| Item | Verdict |
|---|---|
| Single-tree dependent Merkle lemma (T = 1) | **proved** (candidate) |
| Multi-tree extension (forest of T trees) | **proved** (candidate) |
| Duplicate / shared-subtree coverage | **not covered**; new obligation **T2-DUP** |
| Numerical qualification | see below |
| Actual BQS applicability | **not established**: needs PO-H320-006 (I-DOM transfer), T1-ENT (leaf entropy), R2–R3 as lifecycle guarantees, and T2-DUP |

**Numerical qualification** (exact or conservatively enclosed; full grid in output). For the ⅛ budget:

| T | d | s required |
|---|---|---|
| 1 | 0 | 262 |
| 1 | 32 | 294 |
| 2^40 | 0 | 302 |
| 2^40 | 32 (2^72 leaves) | 334 |

- Limiting term: leaf predictability L·2^-s.
- Qualifying envelopes at T = 2^40: s = 302 → L ≤ 2^40; s = 320 → L ≤ 2^58.

## Addendum (CP2B-R1-REVIEW-ADDENDUM.md)
- **F-V02-011:** the necessity claim is withdrawn.
- **F-V02-012:** the inequality now reads M > 1.
- **F-V02-013:** the hardcoded case is replaced by a computed check (PASS).
- **F-V02-014:** Π_K = E|U|/N verified for iid uniform inputs.

## Remaining obligations
- Independent review.
- **T2-DUP** (repeated leaves and shared subtrees).
- PO-H320-006 (shared SHA-512 to I-DOM).
- T1-ENT (s ≥ 262 + log2 L under the ⅛ budget).
- Hash-pinned CFHL.
- F-126 keygen query units.

## Preservation
Additions only, under `research/v0.2/cp2c/`. No source, frozen evidence or status changes.

## Resources
- Percentage consumption is unavailable.
- About 61 s of commands.
- 2 shell calls + 1 delivery = 3 of 8. $0 spend.

## Interpretation calls
1. Both the stress envelope and qualifying envelopes are reported. The objective is unchanged.
2. Topology is allowed to be public (in r).
