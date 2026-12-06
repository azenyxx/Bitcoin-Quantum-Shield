# BQS-V0.2-CP2A-001 — Report

**Result: PASS for the abstract Lemma T1 (pending independent review). BQS applicability: OPEN. QSEC128-NOT-ESTABLISHED (unchanged).**

**Baseline:** commit 77b0421607631220de2e75af6e779b50bb39f2d5 on branch v0.2-research; CP1 archive sha256 6ac299b0…bc38 verified; CP1 manifest 684/684 OK; fvmap VALID.

## Result (CP2A-T1-PROOF.md)
For x independent of a random oracle H with |Y| = M, y = H(x), and an adversary making q rounds of k parallel queries (Q = kq):

Pr[A outputs x′ with H(x′) = y] ≤ ((q+1)√(10k/M) + 1/√M)² + (1 + 4q√k)²·Pred(x)

- **Alternative preimage.** Proved by an exact-distribution reduction to CFHL Ex. 5.18 (fixed target 0), using the shift H = G ⊕ c with a point correction at x. It needs no entropy, so the target–oracle correlation gives no advantage.
- **Original-input recovery.** Proved self-contained (hybrid argument; two marking queries per oracle query).
- **At Q = 2^128, M = 2^320, k = 1:**
  - alternative term ≤ 2^-60.678;
  - recovery term ≤ 2^{260−s} (approximately);
  - the sum is below ½ iff s ≥ 262, and ≤ ⅛ iff s ≥ 264 (exact rationals, t1_bounds.py).

## Source
CFHL arXiv:2010.11658 (Thm 5.7, 5.17, Ex. 5.18). **SHA-256 not obtainable:** one shell download was refused (proxy 403) and not retried. Term A is therefore conditional on the statement as read.

## BQS applicability: not established
1. **Independence** of the H320 leaf oracle from the SLH-DSA SHA-512 calls used in keygen depends on PO-H320-006.
2. **Entropy (new obligation T1-ENT):** BQS needs Pred(leaf input | all other oracles and public data) ≤ 2^-262. Rigorously only 2^-256 (from PK.seed) is known, which is insufficient. PK.root's contribution needs a keygen preimage (max-load) argument. A single 256-bit master seed makes the term vacuous.
3. **Scope:** depth-0 trees and a single target only. T2 and T3 are untouched.

## Remaining obligations
- Independent review of T1. Status promotion to CONDITIONAL-PAPER is **not** made here.
- Hash-pinned CFHL.
- T1-ENT.
- PO-H320-006.
- T2/T3.
- A unit refinement for keygen cost (F-126).

## Assumptions
- **Used:** A-RO-SHA512, A-TRUNC, A-QUERY-MODEL, A-NO-ADVICE, independence of x from H, and correctness of CFHL Ex. 5.18.
- **Introduced:** the definition of Pred (average conditional predictability).

## Preservation
- Additions only under `research/v0.2/cp2a/`. No cryptographic source, frozen evidence or verification status changed.
- Delta manifest and git diff included.

## Resources
- Percentage consumption is unavailable.
- Wall time about 102 s of commands.
- Tool calls: 2 shell + 1 delivery = 3 of 8. No subagents, $0 spend.

## Interpretation calls
1. Total-query conversion is reported for the worst case k = 1.
2. Pred is used instead of worst-case min-entropy because A's auxiliary oracles are averaged in the reduction.
