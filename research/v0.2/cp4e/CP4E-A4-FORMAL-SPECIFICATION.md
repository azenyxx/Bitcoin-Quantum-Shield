# CP4E — Canonical A4 (multi-user and shared-key) experiment: formal specification
**Base:** `738afe3`. Documentation only; canonical definitions are restated, not changed. **A4 numerical qualification: NOT ESTABLISHED.**

**Frozen sources:**
- `BQS-SECURITY-OBJECTIVE-V0.2.md` (OBJ)
- `SECURITY-DEFINITIONS-V0.7.md` (DEF)
- `PQ-KEY-LIFECYCLE-POLICY-V0.2.md` (POL)
- CP4C / CP4D specifications

## 1. Definition
- **OBJ 1.3, row A4:** "A2/A3 with keys or roots shared across several UTXOs".
- **PO-A4-001:** Adv_A4(2^128) < ½ "under specified reuse".
- **DEF:** S4 covers U = 1 … 2^40 keys, fixed- versus any-target; S5 covers UTXOs sharing keys or roots, with keys, UTXOs, roots, revealed nodes and signatures counted separately.
- **Canonical A4 includes reuse.** POL item 11 prohibits key and root reuse **as policy**. That does not remove reuse from canonical A4. A no-reuse instance is labelled **RESTRICTED (A4-NR)**.

## 2. Roles and setup
| Element | Specification |
|---|---|
| Challenger | Generates keys from seeds under **A-ENT**, honest trees (A-HONEST-TREE) and T ≤ 2^40 commitments. The reuse pattern (which keys and roots are shared across which UTXOs) is part of setup: "specified reuse" (AMB-21) |
| Joint key distribution | Product of independent key distributions **only in A4-NR**. With reuse, the distribution places the same key object in several leaves or UTXOs. A-SEED-IND = RESTRICTED (F-V02-052) |
| Owner | Owner-authorization events (OA) and classical signing (A-CLASSICAL-SIGN); per-key budget q_s |
| Adversary | Quantum; adaptive target and request selection; counted precomputation; A-NO-ADVICE |
| Verifier | Specification-conformant BQS-320-HIGH (A-SPEC-CONFORMANT) |
| Oracles | H_512, H_256: whole-message ROs shared by all parties (F-V02-055) |

## 3. Public information and disclosure history
- Roots, amounts, outpoints, algorithms.
- Every returned signature and published transaction.
- A2-style disclosures for chosen targets.
- Disclosure state objects: see the population model §3.

## 4. Variants
- **Fixed-target:** the challenger designates the target UTXO.
- **Any-target:** success against any protected UTXO (OBJ 1.5).
- Both apply over the full reuse configuration.

## 5. Query accounting
- Q = adversary oracle queries (OBJ 2). q_s per key is counted separately.
- Reduction and simulation overhead (R-QA1–3), including keygen and signing simulation for every key **object** (not per UTXO), is stated separately.

## 6. Acceptance and win
- Adv_A4(2^128) < ½.
- **W-OBJ** and **W-DEF** are both preserved (AMB-2); W-DEF is stated per (tx, spent, index, leaf).
- With shared roots, a single opening may be accepted for several UTXOs. How wins are counted across UTXOs is AMB-19.

## 7. New A4 ambiguities
| ID | Ambiguity |
|---|---|
| AMB-17 | "Shared root": the same tree object, versus equal root **values** from distinct trees (object identity versus value equality) |
| AMB-18 | Game-level effect of disclosure on one UTXO for all UTXOs sharing its key or root. POL defines the stage transition; the game does not define disclosure propagation |
| AMB-19 | Win counting when one accepted opening serves several UTXOs sharing a root (per UTXO, per input, or per tuple) |
| AMB-20 | Repeated key references across leaves give identical leaf encodings (leaf = template ‖ pk): distinct leaf occurrences with equal encodings (T2-DUP) |
| AMB-21 | Who fixes the reuse pattern ("specified reuse"): challenger-fixed in advance, or adaptively influenced |
| AMB-22 | Referent of T ("honest authorization commitments"): trees, root values or UTXOs |

AMB-1…16 are carried unchanged.
