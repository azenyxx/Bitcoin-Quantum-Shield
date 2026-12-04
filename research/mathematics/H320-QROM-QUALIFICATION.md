# H320 QROM Qualification (F-117)

## Sources (retrieved 2026-12-05)
Chung, Fehr, Huang, Liao, *On the Compressed-Oracle Technique, and Post-Quantum Security of Proofs of Sequential Work*:
- arXiv 2010.11658v4 (2021-07-09);
- ePrint 2020/1305 (EUROCRYPT 2021; last revision 2021-07-09).

Both reads returned the **ABSTRACT ONLY**. The abstract says the framework recovers known results such as the optimality of parallel Grover, and proves a bound for finding q-chains. It states **no bound expression, constant, target model, or Merkle-opening result**. No theorem text was read, so **no constant is used**. No further retrieval was attempted (budget).

## Required theorem shape and gaps
A1 needs Pr[E_OPEN] ≤ ε(q, T) at q = 2^128, for targets of the honest kind.
| Gap | Needed | Status |
|---|---|---|
| G1 | Explicit finite multi-target preimage bound in the QROM (constant c, the (q+1) term, verification queries counted in q, parallel-query model) for T **uniform** targets | NOT READ. Constant UNKNOWN |
| G2 | Transfer from uniform targets to targets H(x) with hidden x of min-entropy s (database / compressed-oracle or reprogramming argument). Introduces a q- and s-dependent term | NOT READ. Form UNKNOWN |
| G3 | Multi-level honest trees: the root is a hash of hidden hash outputs, so a chain or tree extension of G2 is needed. Distinguish recovering the original opening (inversion) from generating an alternative opening (second preimage of a hidden input) | OPEN |
| G4 | Domain separation of H320 leaf/branch from the other SHA-512 uses (assumption A-DS) | ASSUMPTION |
| G5 | Truncation: a truncated random oracle is a random oracle (320-bit outputs) | Standard in the ROM. Accepted within the model |
| G6 | Precomputation and oracle programming: targets generated after the oracle is fixed; non-uniform advice excluded; precomputation queries counted in q | Defined in the game |

## Conditional sensitivity (arithmetic CONFIRMED; bound form ASSUMED)
If Pr[E_OPEN] ≤ c·T·(q+1)²/2^320 held for honest targets, then at q = 2^128:

| T | idealized Grover iterations (success ½) | log2 c_max (≤ ½) | log2 c_max (≤ ⅛) |
|---|---|---|---|
| 1 | 158.652 | 63 | 61 |
| 2^10 | 153.652 | 53 | 51 |
| 2^20 | 148.652 | 43 | 41 |
| 2^30 | 143.652 | 33 | 31 |
| 2^40 | 138.652 | 23 | 21 |

The idealized iterations are **attack-cost estimates**, not guarantees. An asymptotic O(·) statement would not give a finite QSEC value.

**Verdict, A1 commitment layer: OPEN.** The applicability of any theorem to honest Merkle commitments (G2, G3) and its constant (G1) are not established.
