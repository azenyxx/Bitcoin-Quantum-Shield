# BQS Composition Security v0.2

The structure is unchanged from v0.1: SIGNATURE + COMMITMENT + BINDING + OTHER, with the classical black-box sketch. Quantum lifting remains HYPOTHETICAL.

## Typed interface (bqs_qsec_models_v2.py)
- Each term is either `advantage` (log2 Adv ≤ 0 at a stated query budget and unit) or `unknown`.
- `attack_cost` exponents are **rejected** (INCOMPATIBLE_METRIC).
- The union bound applies only at one budget and one unit.
- All four terms are mandatory. OTHER covers implementation, encoding and Core-integration assumptions, including the unqualified L4 integration.

## S1 status
**INCOMPLETE.** SIGNATURE is unknown (F-54) and OTHER is unknown (no implementation-assurance bound). No numeric system guarantee is produced.

The commitment and binding values in the S1 example are placeholders that exercise the interface. They are not claims.
