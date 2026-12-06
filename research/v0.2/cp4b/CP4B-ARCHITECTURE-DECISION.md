# CP4B — Architecture decision gate (G6, G9)
## Recommendation: **KEEP-CONDITIONAL** (Owner decides after supervisor review)
**Insufficient evidence, not a proven limitation.** No published theorem certifies Adv_SIG(2^128) < ½ (or ⅛). No lower bound or impossibility is established.

**Exact proof obstacle:**
1. w·SM-UD (linear in q; ceiling 2^119.415).
2. Explicit quadratic constants (7·TCR + 2·PRE): ceiling ≈ 2^123.2 even without UD.
3. Unbounded ITSR, PRF and PRF_msg, plus openPRE p′.
4. FIPS 205/SHA-2 transfer (PO-SIG-004).
5. Shared-oracle obligations O-CP4A-DS1–3.

| Option (feasibility only) | Expected benefit | Unresolved constraint |
|---|---|---|
| K: keep 256s; pursue a new proof | Preserves standard parameters and existing implementation | Requires results beyond the published state of the art (items 1–3); high research risk |
| W: wider internal n (e.g. 320) | Published explicit terms < ⅛ at 2^128 (E5) | Non-standard; ITSR, PRF and instantiation unknown; 33,000 B witness cap. **Does not alone establish the objective** |
| C: AND-composite | Upper bound min(ε₁, ε₂) | Joint theorem OPEN; no component currently certified |
| L: lattice (ML-DSA) | Different hardness | No Q-model qualification method |

No option is selected and no implementation is authorized.
