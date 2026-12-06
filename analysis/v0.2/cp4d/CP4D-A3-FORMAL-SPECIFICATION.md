# CP4D — Canonical A3 (adaptive signing) experiment: formal specification
**Base:** `597780b`. Documentation only; canonical definitions are restated, not changed. **A3 numerical qualification: NOT ESTABLISHED.**

**Frozen sources:**
- `BQS-SECURITY-OBJECTIVE-V0.2.md` §1–3 (OBJ)
- `SECURITY-DEFINITIONS-V0.7.md` (DEF)
- `PQ-KEY-LIFECYCLE-POLICY-V0.2.md` (POL)
- CP4C spec and assurance documents (CP4C)

## 1. Roles
| Role | A3 specification |
|---|---|
| Challenger | T ≤ 2^40 honest commitments; keys from seeds with stated conditional min-entropy (**A-ENT**); honest trees (A-HONEST-TREE); witness-v3 programs (OBJ 1.2) |
| Owner / signer | Answers **classical** signing queries (A-CLASSICAL-SIGN). DEF: on (target, transaction, spent outputs, index), returns an honest BQSAM v2 signature; **up to q_s per key** |
| Adversary | Quantum; adaptive choice of signing requests and targets; counted precomputation; A-NO-ADVICE |
| Verifier | Specification-conformant BQS-320-HIGH witness-v3 validation (A-SPEC-CONFORMANT) |
| Oracles | H_512, H_256: independent quantum-accessible **whole-message** random oracles shared by all parties (F-V02-055) |

## 2. Profile content (OBJ 1.3, row A3)
- Up to q_s classical signing queries per key, **including replacements and abandoned transactions**.
- DEF S3 lists "repeated or adaptive signing (RBF, abandoned txs, reorgs, recovery)".
- Superposition signing queries are out of scope (DEF). No further exclusions are introduced.

## 3. Public information and disclosure
- All-profile public data: roots, amounts, outpoints, algorithms.
- Every returned signature and every published transaction.
- Disclosure through signing (the leaf, pk and path revealed by a witness): **AMB-14**.

## 4. Query accounting (OBJ 2; F-V02-054)
- **Q** = the adversary's oracle queries, including precomputation and final verification. q_s is counted separately.
- **Reduction and simulation costs are not part of the adversary's Q.** Requirements:
  - R-QA1: any theorem states its reduction budget Q_red = Q + overhead explicitly.
  - R-QA2: the overhead covers honest keygen simulation (CP2E inventory: C = 274,943 oracle evaluations per 256s key), signing simulation (per-signature cost not inventoried; OPEN) and verification.
  - R-QA3: F-126 and F-V02-047 (primitive-oracle conversion) remain OPEN.

## 5. Acceptance and win
- **Acceptance:** Adv_A3(2^128) < ½, sufficient for QSEC-50 ≥ 128 for A3 (PO-A3-001, OPEN).
- **Win (both definitions preserved, AMB-2):**
  - **W-OBJ:** witness-v3 acceptance for target i on BQSAM_v2(tx), and the owner never authorized tx.
  - **W-DEF:** BQS-320-HIGH acceptance, and the challenger never signed that (tx, spent outputs, input index, leaf).
  - Neither is selected as canonical; reconciliation requires CP6 and Owner approval.

## 6. Population quantities (F-V02-053)
Counted **separately**, with no equalities assumed: keys U, leaves L, trees, roots, UTXOs, disclosed targets, signatures (total, and per key/leaf/target/UTXO). DEF S5 already requires separate counting.
- OBJ bounds T ≤ 2^40 commitments. DEF S4 ranges U over 1 … 2^40.
- **No structural restriction implies U ≤ T**, so none is assumed.

## 7. Entropy assumption (F-V02-052)
- **Canonical:** A-ENT (stated conditional min-entropy).
- **Restricted:** A-SEED-IND (CP2F independent-seed policy) is one sufficient instance. Results proved under it are labelled **RESTRICTED** and do not narrow the canonical experiment.

## 8. A2–A3 relationship
| Aspect | A2 | A3 |
|---|---|---|
| Signatures | One owner-authorized signature per chosen target | Up to q_s adaptive classical queries per key |
| Message choice | Owner-authorized transaction (selector: AMB-6) | Adversary-chosen requests |
| Disclosure | Leaf, pk, path for chosen targets | Through returned signatures and published transactions (AMB-14) |
| Shared assumptions | A-RO-*, A-TRUNC, A-ENT, A-HONEST-TREE, A-NO-ADVICE, A-SPEC-CONFORMANT, A-QUERY-MODEL | Same, plus adaptive A-CLASSICAL-SIGN and signing-randomness requirements (AMB-13) |

**Proposed relation P-REL (PROPOSED):** security in A3 with q_s ≥ 1 implies security in A2, i.e. Adv_A2 ≤ Adv_A3(q_s ≥ 1). Conditions:
- (a) every A2 disclosure and authorized signature is realizable by A3 oracle queries (AMB-6);
- (b) identical win predicate (AMB-2);
- (c) identical disclosure rules (AMB-14);
- (d) identical Q accounting.

The converse is **not** implied. A3 may be proved directly, without a completed A2 proof (F-V02-056).
