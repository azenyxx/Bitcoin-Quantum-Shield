# A1 Qualification Report (CP8D-A-R3)

| Verdict | Result | Basis |
|---|---|---|
| **A1 commitment layer** | **OPEN** | QROM theorem not read (abstract only). Constant UNKNOWN. Gaps G1–G3: transfer to hidden-input targets and multi-level trees |
| **A1 entropy model** | **CONDITIONALLY QUALIFIED** (specification level) | joint H∞(SK.seed, PK.seed \| public) ≥ 258.7 + log2 T_c (≥ 299 at T_c = 2^40). Policy 1 (one 256-bit master seed) is BELOW REQUIREMENTS. No production generator exists, so implementation is OPEN |
| **A1 cryptographic authorization** | **QSEC128-NOT-ESTABLISHED** | OPENING, LEAKAGE and OTHER are UNKNOWN; budget INCOMPLETE |
| **A2–A4** | **NOT ESTABLISHED** | unchanged (signature reduction reaches ½ at 2^119.4) |
| **Implementation** | Native L3: isolated harness · Native L4: BLOCKED / DEFERRED · Shield V0.3.1: frozen research prototype | unchanged |
| **System** | **QSEC128-NOT-ESTABLISHED** | — |

## Positive findings (mathematically derived)
- In the primary A1 game, unauthorized spending requires E_OPEN, E_KEY, E_LEAK or E_OTHER. **SLH-DSA unforgeability is not required pre-disclosure.**
- A1 qualification therefore reduces to: one QROM theorem (G1–G3), an entropy specification, leakage control, and implementation assurance.

## Negative findings
- A single 256-bit master seed misses the target even for one target (126.65 iterations).
- Common-domain multi-target search across 2^40 commitments lowers it to 106.65.
- The 256-bit RBG security strength alone does not establish the requirement.

## FORS (preserved from v5)
Certified enclosures:
- q = 2^16: log2 covering probability ≤ −336.13063…
- q = 2^64: ≤ −249.44242…

These are numerical certifications of a **conditional** covering bound (ROM, negative association). The idealized iteration conversions (166.72, 123.37) are **not** SLH-DSA security levels, and the FORS result is not relevant to A1, which has no signatures.

## Single remaining prerequisite for a conditional A1 commitment result
The full text of a QROM multi-target preimage theorem with explicit constants, covering hidden-input and Merkle-root targets (for example the CFHL full paper, or an equivalent).

**This is not production readiness and not spend-lifecycle protection.** Per §17, an OPEN result does not automatically trigger another checkpoint.
