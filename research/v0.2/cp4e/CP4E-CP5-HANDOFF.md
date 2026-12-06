# CP4E → CP5 handoff — remaining A1, T2-DUP and entropy-policy obligations (substantive mathematics)
CP5 work is **pre-disclosure (A1)**. By CP2F (E_spend ⊆ E_open, verifier checks the opening first) **it does not depend on A-SIG**. All items below are independent of the unresolved signature assumption.

## 1. Established conditional H320 results (inputs, not re-proved)
| Result | Status | Scope |
|---|---|---|
| CP2F integrated theorem | CANDIDATE | A-RO-*, A-SEED-IND, R1 (disjoint trees), R2 (no reuse), R3 (pre-disclosure), A-NO-ADVICE |
| CP3A A1-COND: Adv_{A1-R}(2^128) ≤ 6×10^-7 | CANDIDATE | Restricted class G_A1[𝒜] |
| CP2B-R1 MT-K | CANDIDATE | Single-level hidden inputs. Thresholds s = 300/302 at T = 2^40 are **sufficient, not necessary**. Dependent Merkle roots (T2) not covered |
| CP2E | CANDIDATE | Model A: Pred_avg ≤ 2^-369.80 (369 certified). Model B (256-bit master) vacuous. Worst-case pointwise min-entropy exactly 256 bits (pointwise route unattainable) |

## 2. Open mathematical questions (prioritized)
1. **T2-DUP theorem** (PO-H320-004/005, F-V02-016/030): extend the hidden-input multi-target bound to dependent Merkle roots with duplicate leaves, shared subtrees and cross-UTXO reuse, i.e. reuse configurations 2–5 under A1. Success criterion: an explicit-constant bound in BQS Q units with exact or enclosed arithmetic at T ∈ {1 … 2^40}. Failure criterion: an identified precise missing lemma.
2. **A-ENT generalization** (PO-A1-002, F-V02-052): replace A-SEED-IND with the canonical stated-min-entropy assumption. Characterize which conditional-predictability statements (Pred_avg with Lemma K / Theorem E) survive under general A-ENT policies, including seed-correlated metadata.
3. **Model B / cost-aware key search** (F-126, PO-KEY-001): whether a 256-bit master-seed derivation can be qualified in query units. This requires an explicit reversible-cost model distinct from Grover iteration counts.
4. **O-SEED-DRBG computational reduction:** Pr_real ≤ Pr_ideal + Adv_DRBG for the entire EXP-H320 (CP2F seed policy).
5. **Multi-target population accounting:** restate the CP2F/MT-K terms in CP4E notation (R_val, L_occ, L_enc, N_tree; AMB-22) without assuming U = T.
6. **Canonical A1 beyond A1-R:** PO-A1-001 (CANDIDATE; A1-INC review) and the key-indexing ambiguity.

## 3. Implementation requirements (CP7; recorded only)
- A qualified entropy source (F-116/F-125, O-ENT-SRC).
- `generate_key_independent` with separate draws.
- Forbid master-seed derivation in the qualified profile unless item 3 succeeds.
- PK.seed uniqueness check (O-SEED-DOM, O-SEED-STAT).

## 4. Owner decisions
- Whether canonical A1 includes the master-seed model (Model B) or only independent seeds.
- Whether CP5 prioritizes T2-DUP (item 1) or A-ENT generalization (item 2).
- Reuse remains in canonical scope regardless (CP4E §1).

**CP5 readiness: READY** for substantive mathematical work on items 1–2 (A-SIG-independent). Recommended principal assignment: item 1 (T2-DUP), with item 5 as its accounting basis.
