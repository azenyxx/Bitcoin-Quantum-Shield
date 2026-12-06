# CP4A review addendum (supervisor findings F-V02-041 … 046)
CP4A artifacts are frozen and not modified. This addendum supersedes the listed CP4A wording.

| Finding | CP4A wording superseded | Corrected position |
|---|---|---|
| F-V02-041 | ARCH-DECISION items 2–3 and ATTACK-BOUNDARY §1 ("no reduction can deliver margin"; "zero exponent margin against generic attacks") | Q²/2^n = 1 at Q = 2^128 shows only the absence of exponent margin **for that expression**. Unstructured-search optimality is not a lower bound on SLH-DSA forgery. Status: categories A–C only; D and E NOT ESTABLISHED |
| F-V02-042 | "Option W is the only route" | Wider n is one option. A new proof (quadratic or UD-free, with improved constants) is not excluded. Wider n alone does not establish the objective (ITSR, PRF and instantiation remain unknown; CP4B E5) |
| F-V02-043 | "every q_i := Q" | Target counts versus queries reconciled in CP4B-QUERY-ACCOUNTING; vacuity conclusions unchanged by monotonicity |
| F-V02-044 | "Adv ≤ min(ε₁, ε₂)" presented as the composite bound | min(ε₁, ε₂) is a valid upper bound only. A stronger joint bound is neither established nor excluded: **OPEN**. No additive exponents; no products without a joint theorem |
| F-V02-045 | "2026/632 recorded from abstract" | Source-based audit done (CP4B-FIPS205-LITERATURE-AUDIT): conditional applicability; w·SM-UD retained |
| F-V02-046 | ATTACK-BOUNDARY "alternative-key generation: NOT APPLICABLE, excluded by A1 commitment" | Withdrawn. Post-disclosure, verifying the disclosed key ≠ verifying a *new accepted commitment opening*. Acceptance does not by itself identify the original key. New obligation **O-CP4B-BIND1**: post-disclosure binding of the H320 opening (with leaf and path disclosed) in the QROM. H320 research is not reopened |

CP4A architecture verdict ARCHITECTURE-CHANGE-CANDIDATE → **superseded by CP4B KEEP-CONDITIONAL**.
