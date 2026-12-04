# Multi-User Security v0.4

- **Probability loss vs exponent loss.** Adv_MU(q) ≤ U·Adv_SU(q′) is a loss of probability. Its effect on the query exponent depends on how Adv_SU scales with q.
- **Illustrative model (HYPOTHETICAL):** Adv ≤ c·U·q^α / 2^n. Queries for success 1/2 satisfy log2 q = (n − 1 − log2 c − log2 U)/α.

  | n = 256, c = 1 | U = 1 | U = 2^40 |
  |---|---|---|
  | α = 1 | 255 | 215 |
  | α = 2 | 127.5 | 107.5 |

  Neither row is an SLH-DSA theorem.
- **Generic attacks.** "No multi-user gain" is scoped to idealized per-user-keyed Grover search (F-92). Other strategies are OPEN.
- **H320** commitments are not keyed per user. Multi-target applies directly (MODEL-OUTPUT-V2 commitment table).
