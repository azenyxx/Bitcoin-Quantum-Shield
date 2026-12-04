# A1 Composition Security (F-119)

From the exhaustive event lemma (A1-SECURITY-GAME-V0.1):

**Adv_A1 ≤ Pr[E_OPEN] + Pr[E_KEY] + Pr[E_LEAK] + Pr[E_OTHER]**

This is a union bound. The events can overlap; overlap only loosens the bound, and nothing is double-subtracted. **No SIGNATURE term** appears in the primary game, because pk is hidden.

| Term | Definition | Status at q = 2^128 | Illustrative allocation | Condition to meet the allocation |
|---|---|---|---|---|
| OPENING | preimage / alternative opening of a hidden honest node | **UNKNOWN** (G1–G3; theorem not read) | ⅛ | c ≤ 2^(61 − log2 T) if the assumed form holds |
| KEY | recovering seeds that reproduce a target root | **CONDITIONAL** (idealized Grover over seed space; the quantum lower bound's constant was not read) | ⅛ | s ≥ 260.94 + log2 T_c |
| LEAKAGE | hidden values obtained outside the game | **UNKNOWN** (operational) | ⅛ | lifecycle policy (PQ-KEY-LIFECYCLE-POLICY-V0.2) |
| OTHER | implementation / consensus deviation | **UNKNOWN** (Native L3 isolated harness only; L4 blocked) | ⅛ | implementation assurance |

**Sum.** Four times ⅛ is **exactly ½**: the boundary, not strictly below it. A qualifying allocation would need the total strictly below ½ (for example ⅛ + ⅛ + ⅛ + ⅛ − ε).

**Model result (v6 `compose`):** INCOMPLETE. No unknown term was set to zero.

**Separation.**
- Cryptographic obligations: OPENING (G1–G3), KEY (Grover lower bound over a structured seed space).
- Implementation: keygen entropy, verifier conformance.
- Consensus integration: L4 and CP8B-R1 deferred.
- Operational security: LEAKAGE.

**Verdicts.** Mathematical: **QSEC128-NOT-ESTABLISHED** for A1 (OPENING is open). Implementation assurance: **NOT ESTABLISHED**.
