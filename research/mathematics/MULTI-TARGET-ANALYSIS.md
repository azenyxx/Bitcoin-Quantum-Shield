# Multi-target analysis (F-34)
Generic Grover second preimage against any of T independent 256-bit commitments: QSEC_T ≈ (256 − log2 T)/2 [MATHEMATICALLY DERIVED].

| T | QSEC (commitment layer) |
|---|---|
| 1 | 128 |
| 2^10 | 123 |
| 2^20 | 118 |
| 2^30 | 113 |

- The attacker's freedom (choice of pk, 32–64 B) makes structured leaves no harder than random preimages.
- Recovering an intermediate value, i.e. a colliding leaf for one root, *is* full spending authority for that UTXO, because the attacker's own pk then signs. So there is no partial/complete gap at this layer.
- **Mitigations (consensus-level, HYPOTHETICAL):** a wider commitment (e.g. 384/512-bit program), or per-output salting committed at creation. Salting does not resist a search over all targets unless it is keyed by unpredictable, output-specific data that is checked at spend.
- **Conclusion:** BQS Native as specified reaches the ~128 estimate for **single-UTXO** security only. Multi-user security at T = 2^20–2^30 is ~113–118. Meeting 128 at population scale needs a wider commitment.
