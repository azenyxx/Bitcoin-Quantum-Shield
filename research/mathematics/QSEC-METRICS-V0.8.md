# QSEC Metrics v0.8 (owner policy: target ≥ 128 at success ≥ 1/2, unchanged)

Reported separately for every search:
1. **Nominal asymptotic exponent:** log2(1/p) / 2.
2. **Grover iterations at success s:** for s = 1/2 this equals the nominal exponent + log2(π/8), i.e. −1.3485 bits.
3. **Phase-oracle invocations:** equal to the iterations.
4. **Forward cryptographic evaluations:** about 2 × iterations (compute plus uncompute), not counting extra verification.
5. **Logical resources** (qubits, gates, T/Toffoli, depth, QRAM): NOT ESTABLISHED.
6. **NIST category:** SLH-DSA-SHA2-256s is category 5, a classification, **not** a QSEC value.
7. **Reduction-based guarantees:** NE (F-54).

One Grover iteration is **not** equated with one SHA evaluation.

## H320 (success 1/2, idealized)
| T | nominal | iterations |
|---|---|---|
| 1 | 160 | 158.6515 |
| 2^10 | 155 | 153.6515 |
| 2^20 | 150 | 148.6515 |
| 2^30 | 145 | 143.6515 |
| 2^40 | 140 | 138.6515 |

These are idealized search figures, not protocol guarantees. All widths are in MODEL-OUTPUT-V2.md.
