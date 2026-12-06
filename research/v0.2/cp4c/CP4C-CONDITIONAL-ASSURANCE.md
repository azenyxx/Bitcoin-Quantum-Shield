# CP4C — Abstract conditional assurance structure for A2
No numerical values are assigned to unresolved contributions. No event coverage is claimed beyond what is established.

## 1. Evidence status
| Item | Status | Scope |
|---|---|---|
| CP3A Theorem A1-INC: a winning output yields an opening the CP2C/EXP-H320 verifier accepts for ρ_i, in any lifecycle state, for a conformant verifier | **Candidate, pending independent review** (logical inclusion only) | Usable as a structural fact for A2. No probability |
| CP2F integrated H320 theorem | Conditional; **pre-disclosure only** (R3: no leaf, pk or path given) | **Not applicable to A2 as stated** |
| CP3A A1-COND (A1-R ≤ 6×10^-7) | Conditional, restricted class G_A1[𝒜], pre-disclosure | **Not carried into A2** |
| CP4B published signature bounds | All vacuous at Q = 2^128 (½ and ⅛) | Negative qualification preserved |

## 2. Abstract events (one probability space: the canonical A2 experiment)
Let Win be the A2 winning event (OBJ 1.5, subject to AMB-2).
- **E_OPEN:** the accepted opening for ρ_i is not an honest opening of ρ_i.
- **E_HID:** the accepted opening is an honest opening of a leaf that was **not disclosed**.
- **E_SIG:** the accepted opening is an honest opening of a **disclosed** leaf, and the signature verifies under that leaf's honest key on a message the owner never signed.
- **E_MSG:** the signed message was owner-signed, but tx is not owner-authorized (message-to-authorization binding failure).
- **δ_SIM:** distance between the shared-oracle experiment and any idealized experiment used by a component bound (O-CP4A-DS1–3). This is a hybrid term, not an event.
- **E_IMPL:** verifier non-conformance. This is a separate assurance layer, outside the specification-level bound.

**Proposed lemma L-COV (NOT ESTABLISHED):** under A-SPEC-CONFORMANT, Win ⊆ E_OPEN ∪ E_HID ∪ E_SIG ∪ E_MSG.
Required before it can be claimed:
1. Resolution of AMB-2, AMB-4, AMB-5 and AMB-8.
2. A precise definition of "honest opening" covering variable path lengths, sorted branch encoding, odd-node promotion and duplicate leaves.
3. Use of A1-INC only after its independent review.

## 3. Conditions for a valid union-bound composition
Adv_A2(Q) ≤ Pr[E_OPEN] + Pr[E_HID] + Pr[E_SIG] + Pr[E_MSG] + δ_SIM holds only if all of the following hold:
- (U1) All events are defined on the single canonical A2 probability space.
- (U2) L-COV is proved.
- (U3) Each term is an **upper bound** with the same Q accounting, including reduction simulation queries.
- (U4) Every hybrid distance is added explicitly.
- (U5) No independence is assumed.
- (U6) Unknown terms stay symbolic.

E_IMPL is reported separately (OBJ 5).

| Term | Status | Obligation |
|---|---|---|
| Pr[E_OPEN] | OPEN (post-disclosure binding; disclosed leaf/path are oracle-dependent, so fixed-target theorems are not directly applicable) | O-CP4B-BIND1, PO-H320-003…005 |
| Pr[E_HID] | OPEN (A1-R entropy and independence must be re-established given disclosed information) | O-CP4C-HID1 |
| Pr[E_SIG] | **A-SIG(ε_sig, Q, q_s, U): UNRESOLVED** | PO-SIG-001…005 |
| Pr[E_MSG] | OPEN (CP6) | PO-BIND-001…003 |
| δ_SIM | OPEN | O-CP4A-DS1–3 |

**Result:** Adv_A2(Q) ≤ B_OPEN + B_HID + ε_sig + B_MSG + δ_SIM, with **every term symbolic**. No residual signature budget is computed, because no non-signature term is bounded.

## 4. A-SIG — unresolved signature assumption (C)
| Field | Requirement |
|---|---|
| Experiment | Multi-key EUF-CMA for SLH-DSA-SHA2-256s over the BQSAM v2 message space |
| Users | U honest keys under A-SEED-IND (U ≤ T for A2; AMB-1) |
| Signing | A2: one owner-authorized signature per chosen target (A3: q_s per key) |
| Query budget | Q total, BQS units, whole-message ROM. Includes reduction simulation queries |
| Public keys | Honest keygen distribution (FIPS 205 Alg. 18; slh-dsa 0.1.0) |
| Auxiliary information | Roots, leaves, paths, other targets' disclosures, published transactions |
| Shared oracle | H_512 shared with H320 leaf/branch, txctx, H_msg/MGF1, PRF_msg (HMAC) and ADRS-tweaked H/T_l. The theorem must hold in this shared model or carry δ_SIM |
| Evidence required | A theorem with explicit constants in BQS units; FIPS 205 applicability; a multi-user statement or justified reduction; shared-oracle reduction |
| Status | **UNRESOLVED.** CP4B: every evaluated published bound is vacuous at 2^128. No value is assigned and it is never set to zero |
