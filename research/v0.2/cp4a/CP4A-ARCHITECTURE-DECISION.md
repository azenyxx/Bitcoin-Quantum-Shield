# CP4A — Architecture decision gate (G8)

## Verdict: **ARCHITECTURE-CHANGE-CANDIDATE** (recommendation only; no change authorized; the Owner decides after supervisor review)

**Basis.** This is a substantiated feasibility problem, **not** a demonstrated attack:
1. Every published SLH-DSA bound is vacuous at Q = 2^128 (SM-UD×w = 192). Three summands have no bound at all (DSPR, ITSR, PRF).
2. At n = 256, even optimal-order generic terms are Θ(1) at 2^128 (BBBV/Zalka optimality). No reduction, however sharp, can deliver exponent margin. Certification would need explicit constants whose sum over ≥ 7 Θ(1) terms is < ½, and none is published.
3. Generic attack work at n = 256 is of the same order as the target, so the objective has zero exponent margin against generic attacks (F-126 constant accounting open).

KEEP is rejected (no credible proof route). KEEP-CONDITIONAL is rejected: its premise, that there is no substantiated feasibility problem, fails on items 2 and 3, although no attack is demonstrated. BLOCKED is rejected: the evidence suffices for the decision.

## Alternatives (feasibility level only)
| Option | Rationale | New assumptions | Sizes / witness | Verify cost | Consensus / format | Fit with objective |
|---|---|---|---|---|---|---|
| **W: wider internal n (288–384)** | Moves the generic boundary to 2^{n/2} ≥ 2^144. SM-UD×w clears ½ at n ≥ 288 (P3) | Non-FIPS parameter sets; F/PRF at width n (SHA-512-based); unpinned implementation | sig 37,440–64,896 B (WIDER table) → **exceeds 33,000 B witness cap** | ≈ ∝ n·len, k | New witness version and cap change | Only option with a plausible proof route inside the hash-based model. Conflicts with the "no custom crypto / FIPS-only" requirements → **Owner trade-off** |
| **S: other standardized hash-based** (FIPS 205 sets, SP 800-208 LMS/XMSS) | — | — | — | — | — | All have n ≤ 32 bytes, so the same boundary applies. **Not a remedy** |
| **L: standardized lattice** (ML-DSA-87, FIPS 204) | Different hardness; category 5 | Module-LWE/SIS; QROM Fiat–Shamir-with-aborts reductions (loose); not expressible in the pure-RO Q model | pk 2,592 B, sig 4,627 B (FIPS 204; recalled, **not re-fetched**) | Low | New AlgId and witness profile | Q-model qualification method does not exist → OPEN |
| **C: independent composite (256s AND ML-DSA-87)** | Forging both implies forging each: Adv ≤ min(ε₁, ε₂) (P5) | Both component sets plus composite binding | ≥ 34,419 B signatures → exceeds cap | Sum | New format | Never additive. Helps only if one component is certified in the Q model, which is currently none |
| **X: model changes** (exposure windows, query caps) | — | — | — | — | — | **Excluded:** weakens the canonical model |

**Recommended direction for the Owner:** Option W is the only route compatible with the unchanged objective *and* a hash-based proof. It requires the Owner to relax one stated requirement: FIPS-only parameters, no custom cryptographic implementation, or the 33,000 B witness cap. CP4B (below) is designed to settle the n = 256 question definitively either way.
