# BQS Composition Security (CONDITIONALLY PROVEN sketch; not a theorem)

## Claim structure
Adv_BQS ≤ Adv_EUF-CMA,MU(SLH-DSA) + Adv_2PRE(H320, T) + Adv_BIND(SHA-512) + Adv_OTHER

## Reduction sketch
Take a successful forged spend of a protected UTXO with leaf L* and message m*.

1. **L* is not an honest leaf.** The path from L* folds into an honest root or revealed node. Somewhere along it, an H320 input differs while the output equals an honest node value: a second preimage or preimage against T fixed targets (B2). Leaf/branch confusion is excluded by tag separation, short of a cross-tag SHA-512 collision.
2. **L* is honest, and m* was never signed under that key.** This yields an SLH-DSA forgery on m* (B1, multi-user, with the log2 U loss).
3. **L* is honest, and m* equals a previously signed m.**
   - m* = m fixes idx and the leaf, and gives C* = C.
   - By injectivity, (tx*, spent*) ≠ (tx, spent) requires a SHA-512 second preimage, or a collision if the attacker shaped tx (B3).
   - Otherwise the "forgery" is the honestly authorized spend itself.
4. **Other (B4).** Encoding or parsing divergence, implementation bugs, and the Core-integration assumptions (F-72 O4; L4 unqualified). These are **not mathematical terms and are not bounded.**

All reductions are black-box and non-rewinding. Lifting them to quantum adversaries is plausible but **not proven here** (HYPOTHETICAL).

## Numerical status (bqs_qsec_models.py → composition)
- **S1 principal:** {signature: NE, H320 (T = 2^40): 140, SHA-512 second preimage: 254.65} → **INCOMPLETE**. No guarantee exponent is produced.
- **S6:** collision terms 106.67 (H320) and 170.67 (SHA-512) → outside scope.
- Union-bound aggregation is implemented in log2 form. When all terms are known, the guarantee is −log2 Σ 2^(−e_i), which is ≤ min e_i, not equal to it.
