# CP2D — Real-to-ideal transfer to the CP2C model

## Experiments
**REAL.**
- H = SHA-512 (A-RO-SHA512) and h₂₅₆ = SHA-256 (A-RO-SHA256), independent.
- Seeds → SLH-DSA keygen^{H, h₂₅₆} → leaf inputs. Honest forest via H320 = H on D_L / D_B truncated. Publish roots ρ⃗.
- The adversary A gets initial auxiliary data r₀ (independent of everything else), root-derived public data, and quantum access to H and h₂₅₆, with Q queries in total to H.

**IDEAL.** As REAL, except that every **keygen** SHA-512 call whose message lies in D_L ∪ D_B ∪ D_tx is answered by an independent uniform function h* instead of H.

## Coupling
Use the same randomness in both experiments. Off Ov they are identical sample-wise, so

**|Pr[Win_REAL] − Pr[Win_IDEAL]| ≤ Pr[Ov] ≤ K·(2^-128 + 2^-136 + 2^-144).**

- No conditioning on ¬Ov is used.
- The marginal distribution of the leaf inputs is unchanged, since keygen sees a uniform oracle in both cases. Leaf entropy is therefore defined in IDEAL without loss.

## IDEAL → CP2C
**Auxiliary information.** Set r := (r₀, h₂₅₆, h_O, g, h*).
- In IDEAL, the leaf inputs are a function of (seeds, h₂₅₆, h_O, h*).
- By DS1, (leaf inputs, r) is jointly independent of H_LB = (H_L, H_B). This is CP2C (R4).

**Reduction.** The CP2C adversary B gets ρ⃗ and r. It runs A, simulating full-width H with the DS2 simulator (Q + 1 queries to H_LB), and provides h₂₅₆ from r. Root-derived public data is computed by B from (ρ⃗, r) — for example, funding transactions and txids via h₂₅₆. A's accepted opening is B's.

**Result (candidate).**

**Pr[Win_REAL] ≤ Bound_CP2C(Q′ = Q + 1 + 33; T, L, B, s) + K·(2^-128 + 2^-136 + 2^-144)**

- s = min_i H∞(ℓ_i | r) is the **T1-ENT** quantity. It is conditional on r₀, on the full SHA-256 and SHA-512-outside-commitment functions, and on g and h*. **No value is assumed.**
- CP2C restrictions R1–R3 (disjoint trees, pairwise-distinct leaf inputs, no internal disclosure) still apply. **T2-DUP** remains open.

## Admissible auxiliary data (F-V02-018)
- **(i) Initial data independent of all oracles and seeds (r₀)** is admissible.
- **(ii) Data generated after publication** is admissible only if computable from ρ⃗ and r (e.g. funding transactions, txids, amounts).
- **(iii) Any other data** depending on leaf inputs, internal nodes, seeds or derivation metadata is **not** admissible (E_LEAK).

## Numbers (cp2d_eval.py; exact or rationally enclosed; exits nonzero on failure)
- Domain term: ≤ 2^-55.99 at K = 2^72 keys and ≤ 2^-87.99 at K = 2^40.
- With Q′ = Q + 34 and K = L, the sufficient leaf-entropy thresholds are **unchanged** from CP2C:

  | T | d | s for total < ½ | s for total ≤ ⅛ |
  |---|---|---|---|
  | 1 | 0 | 260 | 262 |
  | 2^40 | 0 | 300 | 302 |
  | 2^40 | 32 | 332 | 334 |

The domain term leaves ample margin inside a ⅛ commitment budget. **This is not A1 or BQS qualification.**

## Supervisor findings recorded
| Finding | Disposition |
|---|---|
| F-V02-015 | Full-width SHA-512 access is covered by DS2 (exact, +1 query) |
| F-V02-016 | T2-DUP open |
| F-V02-017 | Actual leaf entropy (T1-ENT) open |
| F-V02-018 | Auxiliary-data classes (i)–(iii) above |
| F-V02-019 | cp2d_eval.py returns a nonzero exit code on any failed check |
| F-V02-020 | L is the number of honest leaf evaluations used by the bound. T·2^d is only the architectural maximum for full trees of depth ≤ d; thresholds should be evaluated at the actual L |
