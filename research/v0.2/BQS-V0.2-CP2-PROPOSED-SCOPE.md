# Proposed CP2 Scope (requires separate Owner authorization)

**Objective:** close or definitively bound PO-H320-002/003/004/005/006, i.e. the A1 commitment layer.

1. **Sources.** Hash-pinned CFHL full text, plus any initial-database / compressed-oracle extension source the Owner supplies or authorizes for retrieval.
2. **Proofs.** T1 (single-level hidden input), fixed-set lemma, T2 (depth ≤ 32), T3 (T ≤ 2^40), and domain separation, as written proofs with explicit constants.
3. **Numerics.** A new versioned model, v7, evaluating the bounds at Q = 2^128 with exact rational / outward-rounded arithmetic (F-127). Models v1–v6 stay unchanged.
4. **Verification map.** Update statuses only through the fvmap validator. CANDIDATE → CONDITIONAL-PAPER requires an independent review record. MACHINE-CHECKED requires a reproducible checker run.
5. **Optional.** A toolchain pilot: encode the T1 statement in a chosen tool, statement only, without a proof claim.

**Mathematical acceptance criteria.**
- Each lemma has a complete written proof with every assumption from the registry.
- Constants are explicit.
- An independent reviewer signs off.
- The A1 commitment term is evaluated at T = 2^40 and d = 32, with a margin inside its budget.
- KEY, LEAK and OTHER remain visible.

**Out of scope:** primitive, consensus or witness changes; SLH-DSA EUF-CMA (PO-SIG-*); L4.
