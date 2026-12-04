# Composite Authorization Feasibility (Candidate D, conceptual)

**Construction (comparator).** The leaf commits to (pk_SLH, pk_MLDSA) with independent key generation and algorithm-separated context strings. Both signatures must verify over the same BQSAM message (fail closed).

**Mathematically derived property.** Suppose both components sign the same fresh message and keys are independent. Then a composite forgery yields a forgery against each component, so **Adv_composite ≤ min(Adv_SLH, Adv_MLDSA)**. The composite is at least as strong as the stronger component. This is **not** additive in exponents and **not** multiplicative.
- Neither component has an established QSEC-50 ≥ 128, so the composite does **not** establish one either.
- It provides hedging against the failure of one primitive.
- Shared dependencies stay single points of failure: the common BQSAM message, the SHA-512 txctx, the H320 commitment, and implementation and RNG.

**Overhead (estimates).**
- Witness ≈ 29,792 + 4,627 [G] + leaf (64 + 2,592 + opcodes) + control ≈ **37.1 kB**, above the 33,000-byte cap, so a consensus parameter change is needed.
- Verification ≈ 0.67 ms [M] plus ML-DSA verify (literature: sub-millisecond [G]).
- Owner signing ≈ 595 ms [M] plus ML-DSA signing.
- Two keys to generate, back up and rotate.
- Availability: losing either key makes the funds unspendable, so recovery paths are needed.

**Quantum composition assumptions.** The min-reduction is a straightforward black-box argument. It holds for quantum adversaries with classical signing queries if each component's EUF-CMA is quantum-secure, which is itself not established.

**Disposition: DEFER.** It offers resilience value but no QSEC-50 gain, and it requires consensus parameter changes.
