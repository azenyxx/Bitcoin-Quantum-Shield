# CP3A — Seed, lifecycle and qualification boundary (F-V02-033, F-V02-036)

## Primary qualified key model
- **One independently generated key, preassigned to each leaf: K = L.**
- Each leaf position is bound to a key-generation slot **before** any seed is drawn. The key at a position is never chosen after seeing keys, roots or oracle outputs.
- **Post-keygen selection is not covered.** Examples: generating K > L keys and committing those with chosen roots, or selecting by vanity or by a property of PK.root. Selection that depends on oracle outputs can concentrate the committed leaves' distribution and break the Pred_avg bound.
- **If K > L is ever used,** the only admissible procedure is a selection map fixed before keygen or driven solely by randomness independent of seeds and oracles. Then each committed key's marginal is the A-SEED-IND marginal, and ε_domain is charged over all K generated keys. This is not used in the CP3A theorem.

## Seed-distribution limitations
- A-SEED-IND is a **joint** distributional statement about the whole vector (SK.seed_i, PK.seed_i), i = 1..K, together with independence from the oracles and r₀.
- O-SEED-STAT therefore requires a bound on the **joint statistical distance** of that whole vector from the ideal product distribution. **Bitwise or marginal statistics** (bias tests, per-byte frequencies, health tests) neither bound nor imply joint distance.
- **512 bits of assessed source entropy per key do not establish uniform independent outputs.** Min-entropy of a raw source is not uniformity. One of the following is still needed:
  - a proven extractor or conditioning step with an explicit statistical-distance bound, with seed and source independence stated;
  - a computational DRBG reduction (O-SEED-DRBG), for which the information-theoretic Pred_avg bound no longer applies directly.

## Remaining obligations (none closed by CP3A)
| Obligation | Status |
|---|---|
| A-SEED-IND enforcement | `keygen_from_seeds` enforces nothing (F-V02-027) |
| O-ENT-SRC | Qualified production entropy source: open |
| O-SEED-DRBG | Computational reduction for a real generator; obstruction like model B / F-126: open |
| O-SEED-DOM | Separation of a SHA-2-based DRBG from the random oracles: open |
| O-SEED-STAT | Joint statistical distance: open |
| T2-DUP | Intentional reuse, shared subtrees, cross-UTXO reuse: open |
| F-126 | Key-search cost in query units; standalone E_KEY: open |

## Lifecycle exclusions
These are proof assumptions and are **not** enforced by protocol. A policy that forbids a behavior does not make the experiment secure while the system still permits that behavior.
- Repeated leaves and shared subtrees (T2-DUP).
- Intentional cross-UTXO key reuse.
- Previously disclosed public keys, leaves, paths or siblings.
- Any signature: repeated signing and signature leakage are A2+.
- Nonuniform, correlated or derived seeds (model B, a single DRBG instance).
- Seed-correlated wallet metadata.
- Actual SHA-2 versus the random-oracle idealization.
- Bitcoin Core integration and consensus (L4 BLOCKED).
