# CP4B — Explicit-constant published upper bound for SLH-DSA-SHA2-256s (G4, G5)

**Strongest published route (Cor. 10 of 2026/632, with HK22 L3 for UD), for all Q_eff ≥ Q:**
Adv_SIG(Q, q_s) ≤ 16·12·Q_eff/2^128 + 7·[8(2Q_eff+1)² + 16·Q_eff²]/2^256 + 32(Q_eff+½)²/2^256 + ε_openPRE + ε_ITSR(q_s) + ε_PRF + ε_PRFmsg(q_s)

| Term | Classification | Value at Q = 2^128 (cp4b_bounds_output.txt) |
|---|---|---|
| w·SM-UD | Established QROM bound (HK22 L3) × proof-specific factor w | ≥ 2^7.585 (192) |
| 7·SM-TCR | Established order; explicit constant via secondary citation (conditional) | ≥ 2^8.392 |
| SM-PRE | Established (2026/632 §3.1); phase-one-classical condition | ≥ 2^5 |
| SM-openPRE | Conditional (Prop. 8); explicit constant unavailable (p′) | ≥ SM-PRE (lower part only) |
| ITSR(H_msg) | Unproved assumption | UNKNOWN |
| PRF, PRF_msg | Unproved instantiation assumptions | UNKNOWN |

**Results (exact arithmetic; log2 display only):**
- **Acceptance at Q = 2^128:** not established against ½ or ⅛ for any q_s ∈ {1, 2^8, 2^16, 2^64}.
- **Published proof-route ceilings** (the largest Q at which the explicit terms alone stay ≤ the threshold):

| Terms | Ceiling at ½ | Ceiling at ⅛ |
|---|---|---|
| Explicit partial sum | 2^119.407 | 2^117.413 |
| w·SM-UD | 2^119.415 | 2^117.415 |
| One TCR instance | 2^124.708 | — |
| PRE | 2^125.000 | — |

  These are **ceilings of the proof route**, not security levels.
- **Hypothetical E6:** if a future proof removed w·SM-UD, the remaining published constants still put the ½ ceiling at ≈ 2^123.2. Reaching 2^128 would need those constants reduced by the factor printed in the output (≈ 2^9.6).
- **Multi-user (RESTRICTED):** the guessing hybrid U·Adv_SU is vacuous for all U. No published multi-user theorem exists.
- **Hypothetical n = 320 (E5):** explicit terms < ⅛, but unknown terms remain. **Not a qualification.**

## Necessary versus sufficient (§6)
- SM-UD, SM-TCR, SM-PRE and openPRE are **sufficient assumptions of this reduction**. None is shown necessary for EUF-CMA.
- The factor w is a **proof-specific loss** (HK22 WOTS-TW repair).
- The 12q/√2^n form is **linear in q**: a limitation of the bound, not an established property of F.
- **No fundamental generic limitation is established** (F-V02-041).

**Classification of the negative result:** A (specific bounds fail), B (every evaluated published bound fails), C (no established proof). **Not D or E.** No lower bound on adversarial success was computed. Vacuity is not insecurity.
