# CP4A → CP4B handoff: one prioritized quantitative proof strategy (G9)

**Main theorem to establish (T-CP4B):** an explicit-constant QROM bound
Adv^{EUF-CMA}_{SLH-DSA-SHA2-256s}(Q, q_s) ≤ Σ_j c_j·f_j(Q, q_s)
in BQS query units (every H_256/H_512 query counted; shared H_512 included). Evaluate it at Q = 2^128, q_s ∈ {1, 2^8, 2^16, 2^64} and U ∈ {1, …, 2^40}.

**Strongest usable results:** HK22 Thm 3 (structure), Lemma 3 (UD); EasyCrypt Thm 4 (classical, machine-checked structure, (w−2)·UD); 2026/632 (PRE/openPRE replacing DSPR, to be audited first); CP2D/CP2E inventories; PO-FORS-001 numerics.

**Weakest term:** w·sm-ud(F), linear in q (192 at 2^128). Next: the unconstanted Θ(q²/2^n) TCR/PRE terms, then ITSR and DSPR (conjectured).

**Query accounting:** q_i ≤ Q per term, with a 2q reduction overhead where stated (Lemma 3). F-126 must be resolved for the signature layer (iterations versus queries versus reversible evaluations).

**Assumptions:** A-RO-SHA256/512, A-TRUNC, A-SEED-IND, A-CLASSICAL-SIGN, PO-SIG-004 transfer, O-CP4A-DS1–3.

**Obligations:** PO-SIG-001…005, PO-FORS-001, PO-A2/A3/A4-001, PO-BIND-001…003, F-126.

**Success criterion:** explicit constants with Σ_j c_j f_j(2^128) < ½ (exact or enclosed arithmetic) for A2 at U = 1. Then extend to A3 and A4 with the stated losses.

**Failure criterion (decisive):** if the best explicit-constant bound for any single Θ(q²/2^n) term at n = 256 alone reaches ≥ ½ at Q = 2^128, or if the term count makes Σ c_j < ½ unattainable with proven constants, record a rigorous negative result for n = 256 and route the decision to the Owner (Option W or an alternative). **No architecture change starts in CP4B without separate Owner approval.**
