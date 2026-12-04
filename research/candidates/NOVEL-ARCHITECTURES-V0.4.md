# Novel architectures v0.4 (H12–H17)

## L1 Information-flow lemma (legacy, no fork) [MATHEMATICALLY DERIVED over the enumerated opcode semantics; exhaustiveness HEURISTIC]
The only opcodes that read the transaction are CHECKSIG / CHECKSIGVERIFY / CHECKMULTISIG(VERIFY). Their outputs to the script are a boolean or an abort. A recovered key P (forced by a committed signature) is the only z-dependent *value* that can be put on the stack. On P and H(P), the script can only:
- **hash it.**
- **test equality:** the owner cannot predict a value; probability 2^−160/256.
- **check OP_SIZE:** the size is fixed.
- **cast to a boolean** (IF / NOTIF): false only with probability ≈ 2^−256.
- **run numeric opcodes:** these abort above 4 bytes.
- **use it as a key:** that needs a signature the owner can't make, while the quantum forger can.
- **DER-parse it via CHECKSIG with an empty key:** p ≈ 2^−45.4 (32 B) or 2^−46.4 (20 B).

**⇒ The DER-puzzle is the only low-entropy, owner-feasible z-predicate**, and hash-based one-time signatures *over z* (Lamport/WOTS) are impossible (no digit extraction). That is H14: BLOCKED BY CURRENT CONSENSUS.

## L2 Dial lemma [DERIVED]
Secret-gated digest variation can come from:
- **FindAndDelete** (legacy only). Scalable.
- **OP_CODESEPARATOR position.** Only the last executed one counts, so ≤ log2(#separators) bits for ≥ 1 op each.
- **The hashtype byte.** If fixed, there is no dial; if free, the forger has it too.
- **Transaction fields.** These are public.

⇒ FindAndDelete inside the CHECKMULTISIG that also forces the puzzle key is the **only scalable dial**. Each deleted item must be a counted signature that verifies, which costs ≥ 1 key-count op.

## H12 alternative stack architectures
- **(a) Non-executed-branch table** (`OP_0 OP_IF <entries> OP_ENDIF`): FindAndDelete still removes entries [EXPERIMENTALLY VERIFIED, CP4]. Costs 2 ops, **0 stack items**, removes the n ≤ 450 stack constraint. Status: **verified primitive**, not a construction.
- **(b) ScriptSig-supplied CMS operands over a branch table:** zero moves, but the items are public and ungated, so the forger holds the full dial. **CRYPTOGRAPHICALLY UNSOUND.**
- **(c) Branch table + hash gating (= DHS):** ≈ 4 ops/selection. Distinctness unenforceable (experimental). **NOT QUALIFIED.**
- **(d) Gating lower bound (HEURISTIC sketch):** hash-gated deletion needs hash (1) + key-count (1) + ≥ 1 placement move. Association-gated (layout L) needs 9 (measured). **Requirement (ASYMMETRY-ANALYSIS): s ≲ 2.** No known mechanism closes this gap.

## H13 transaction-binding literature (summaries; primary sources not re-fetched in CP4)
| Mechanism | Binding | Assumptions | Owner work | Status |
|---|---|---|---|---|
| Binohash (R. Linus) | signature-derived puzzles | upstream says its puzzle is quantum-breakable [UPSTREAM CLAIM] | GPU grind | not PQ per upstream |
| QSB (StarkWare) | hash-to-DER puzzle + per-round tables, 9-op signed selection | A2-like; ~2^59 Grover for config A [UPSTREAM CLAIM] | GPU grind | layout-L family |
| PQB (Fireblocks) | shared table, 7-op selection, menus | A1–A6 | 2^47.2 tests (BQS model) | C0 |
| Lamport via ECDSA sig size (OP_SIZE) | spender-ground nonces | secrecy of the spender's ECDSA key | — | not secure against A_q, who knows the dlog [HEURISTIC; source UNVERIFIED] |

## H15 commitment aggregation
Merkle or vector commitments need concatenation (OP_CAT is disabled), so they are **BLOCKED**. A hash chain commits to a *sequence* with one constant (used in H08). Set membership needs one constant per element (≥ 21–33 B).

## H17 execution architectures
- **SegWit v0:** no FindAndDelete (BIP-143). The only dial is the CODESEPARATOR position. **BLOCKED.**
- **Tapscript:** the key path falls to Shor (dlog of the output key, NUMS or not). There is also no FindAndDelete, CHECKMULTISIG is disabled, and BIP-340 keys can't be recovered. **CRYPTOGRAPHICALLY UNSOUND against A_q.**
- **Legacy:** the only viable host; MAX_OPS 201 binds.
