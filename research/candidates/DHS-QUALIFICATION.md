# DHS (direct-hash selection): bounded qualification (CP4)
**Verdict: NOT QUALIFIED — CURRENT CONSTRUCTION.**

## Experiment (scripts/dhs_qualification.py; Core v32.1 VerifyScript; synthetic)
- **Hypothesis H-DHS-1:** CHECKMULTISIG + FindAndDelete cannot enforce distinct deletion sets.
- **Construction under test** (isolates semantics only, not a secure design): `OP_0 OP_IF <D_1..D_8> OP_ENDIF OP_CHECKMULTISIG`, with scriptSig-supplied signatures and keys. Keys are recovered per digest, so ECDSA is never the gate.

| Test | Result | Evidence |
|---|---|---|
| Control: 4 distinct deletion items | VALID | EXPERIMENTALLY VERIFIED |
| All 35 multisets of size 4 over 4 revealed items | **35/35 VALID; 15 distinct digests = 2^4 − 1; each digest ↔ exactly one deletion *set*** | EXPERIMENTALLY VERIFIED |
| Filler (non-table DER sig) + 3 table items | VALID; digest equals the 3-subset digest | EXPERIMENTALLY VERIFIED |
| Deletion from a **non-executed** IF branch changes the digest | yes | EXPERIMENTALLY VERIFIED (new primitive; see NOVEL-ARCHITECTURES) |

## Required questions
1. **Membership and distinctness.**
   - Membership: yes, by hashing (item = H(s)), but only if the owner grinds every secret so that H(s) parses as strict DER.
   - **Distinctness: no.** Duplicates and fillers are consensus-valid, so a forger holding t revealed items gets 2^t − 1 digest variants per round (≈ t SEC bits lost).
   - Enforcing distinctness needs ordering or position checks. No byte-string comparison opcode exists for 32-byte items (numeric opcodes are limited to 4 bytes), and position checks bring back layout-L costs.
2. **Transaction binding after one disclosure.** Binding comes only from the puzzle stages (CP3 N10), which DHS keeps. Cross-round reuse is also a problem: one script's rounds share the hash opcode, so revealed items from round j can be deleted in round k. Per-round distinct hashes give at most 3 atomic opcodes (SHA256, SHA1, RIPEMD160), because HASH160 and HASH256 are compositions. [MATHEMATICALLY DERIVED]
3. **Setup cost.** Each table entry needs ≈ 2^45.43 SHA-256 evaluations, so about n·r·2^45.4 ≈ 2^54–2^55 for n≈150–200 over 3 rounds. At the upstream rates (ESTIMATED) that is roughly $150–$300 per vault, against PQB's ~$3 spend. Impractical against the ≤ $5 target. [MATHEMATICALLY DERIVED; $ ESTIMATED]
4. **Improvement over baseline.** The best analytic case (3 rounds with distinct atomic hashes, t≈7, subset loss included) gives nominal QSEC ≈ 73. That is unverified: the ops are not implemented and 160-bit hashes cap it near ~76. It comes at ~100× setup cost. [HEURISTIC]

**Reasons preserved:**
- distinctness is unenforceable (experimental)
- cross-round leakage
- grinding setup cost
- marginal QSEC gain
