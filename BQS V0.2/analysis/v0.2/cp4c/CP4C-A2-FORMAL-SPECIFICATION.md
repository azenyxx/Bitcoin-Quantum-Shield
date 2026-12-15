# CP4C — Canonical A2 experiment: formal specification
**Base:** `a3418e1`. Documentation only. Canonical definitions are restated, not changed. **A2 numerical qualification: NOT ESTABLISHED.**

**Frozen sources:**
- `research/v0.2/BQS-SECURITY-OBJECTIVE-V0.2.md` §1–3 (OBJ)
- `research/mathematics/SECURITY-DEFINITIONS-V0.7.md`, BQS-UNAUTH-SPEND (DEF)
- `research/native/BQS-320-SPECIFICATION.md` (SPEC)
- `research/mathematics/BQSAM-V2-SECURITY-ANALYSIS.md` (BQSAM)
- CP2F EXP-H320 §1 (CP2F)
- CP3A static facts C1–C3 and Theorem A1-INC (CP3A)

## 1. Participants and roles
| Role | Specification |
|---|---|
| Challenger | Generates U independent SLH-DSA-SHA2-256s key pairs and builds honest H320 trees and T ≤ 2^40 protected UTXOs `OP_3 0x28 <root40>` (DEF 1; OBJ 1.2) |
| Owner / signer | Produces owner-authorized BQSAM v2 signatures, classically (A-CLASSICAL-SIGN) |
| Adversary | Quantum algorithm with oracle access; adaptive target selection; counted precomputation; no non-uniform advice (OBJ 1.4) |
| Verifier | BQS-320-HIGH witness-v3 validation, specification-conformant (A-SPEC-CONFORMANT); dispatch and target binding per CP3A C1–C2 |
| Oracles | H_512 (SHA-512, truncation to 320 bits for H320) and H_256 (SHA-256): independent quantum-accessible random oracles, used by every party |

## 2. Public information
- **All profiles:** roots, amounts, outpoints, all algorithms (Kerckhoffs).
- **A2, for chosen targets:** the leaf, pk, authentication path and **one signature on an owner-authorized transaction** (OBJ 1.3).
- **DEF additionally lists:** "all previously published signatures and transactions".

## 3. Authorized operations
- A2: one owner-authorized signature per chosen target.
- The general DEF signing oracle (≤ q_s per key) is the A3 profile.

## 4. Assumptions
- A-RO-SHA512, A-RO-SHA256: independent; **whole-message** random oracles, not compression-function oracles.
- A-TRUNC, A-SEED-IND, A-NO-ADVICE, A-CLASSICAL-SIGN, A-SPEC-CONFORMANT, A-QUERY-MODEL.
- Single-chain context (BQSAM: chain identifier not bound).

## 5. Query budget
- Q counts **every** oracle query: parallel queries individually, precomputation and final verification included (OBJ 2).
- q_s is counted separately.
- Grover iterations, oracle queries and reversible evaluations are distinct units (F-126 open).

## 6. Acceptance condition
Adv_A2(2^128) < ½ is sufficient for QSEC-50 ≥ 128 for profile A2 (OBJ 2). The composition rule is a sum of upper bounds strictly below ½, with unknown terms never set to zero (OBJ 3).

## 7. Winning event
- **OBJ 1.5:** the adversary outputs (i, tx, w) such that w passes witness-v3 rules for target i on BQSAM_v2(tx), and **the owner never authorized tx**. Any-target, with a fixed-target variant.
- **DEF 3:** BQS-320-HIGH validation accepts, and the challenger **never signed that (transaction, spent outputs, input index, leaf)**.

## 8. Recorded ambiguities (not resolved here; no canonical change)
| ID | Ambiguity | Effect |
|---|---|---|
| AMB-1 | "One signature" per **target** (OBJ) versus per **key** | Coincide only with one key per leaf; differ under reuse (A4) |
| AMB-2 | Win predicate: tx-level "never authorized tx" (OBJ) versus tuple-level "never signed (tx, spent, index, leaf)" (DEF) | Different for multi-input transactions, other inputs and other leaves of the same tx. Must be fixed before any coverage proof |
| AMB-3 | Number and order of disclosed targets ("for chosen targets") | Adaptive disclosure is not formally bounded |
| AMB-4 | Trees with several leaves: status of **undisclosed branches of a disclosed target** | Not defined by OBJ or DEF |
| AMB-5 | Granularity of the owner-authorized set (transaction, input, or (tx, spent, index, leaf)) | Determines authorized-message tracking |
| AMB-6 | Who selects the authorized transaction in A2 (owner or adversary-influenced) | Unspecified |
| AMB-7 | DEF "all previously published signatures" versus A2 "one signature" | Profile boundary between A2 and A3 |
| AMB-8 | Transactions identical in all signed fields but differing in excluded fields: "distinct transactions" for the win predicate? | Interacts with §9 |
| AMB-9 | Cross-chain context excluded from the signed message; single-chain assumption is implicit | Recorded for CP6 (PO-BIND-003) |

## 9. Authorization semantics (D)
| Layer | Representation | Status |
|---|---|---|
| Transaction | Bitcoin transaction including witnesses and scriptSigs | — |
| Signed context S | BQSAM-v1 transaction-wide serialization: version, locktime, inputs (outpoint, prevout amount/script, sequence), outputs. **Excludes** witnesses, scriptSigs, chain identifier | Serialization injectivity: PO-BIND-001 CANDIDATE |
| Context digest C | SHA-512 with tag "BQS-320/txctx/v1" over S | Digest-level binding: PO-BIND-002 OPEN |
| Authorization message | BQSAM v2, 138 B fixed layout, binding alg, ctx, input index, leaf hash | Complete-encoding injectivity: proposed, not established |
| Authorization equivalence | **Not defined** canonically (AMB-8) | CP6 |
| Specification-level acceptance | Witness-v3 rules (SPEC) | Model layer |
| Implementation conformance | Verifier equals the specification | Separate layer: E_OTHER / PO-IMPL-*, unbounded |

**F-V02-051:** serialization injectivity (PO-BIND-001) does not imply hash-level message injectivity (PO-BIND-002), and neither implies authorization equivalence. All three remain distinct CP6 requirements.
