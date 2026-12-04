# BQS Threat Model v0.1 (CP1, draft, not reviewed)

## Asset and goal
A UTXO U locked by script L. Security goal (per-UTXO, consensus-enforced): an adversary who has seen everything public,
including **one** valid spend of U (in a mempool, at a miner, or reorged out), cannot get a different consensus-valid spend of U
mined at a cost below the claimed level. Protection must come from L's own consensus-valid spending paths only. Wallet-side rules don't count.

## Adversaries
| ID | Capabilities |
|---|---|
| A_cl | Classical. Unbounded GPU/ASIC budget up to the stated work. Miner-direct (relay policy does not bind). |
| A_q | A_cl + discrete-log oracle on secp256k1 (Shor) + Grover search over any efficiently computable predicate. Miner-direct. |
| A_q,par | A_q with k parallel quantum machines: Grover time ~ sqrt(N/k), total work ~ sqrt(N·k) (parallelism does not reduce total queries). |
| A_pre | Precomputation before L is published. For PQB-family it is useless for forgery, because puzzles depend on the attacker's own future tx digest. It is relevant to multi-target attacks on commitments across many vaults. |
| A_multi | Attacks many vaults at once (multi-target preimage on HASH160 / SHA-1 commitments across all published tables). |

## Exposure states
1. **Locked, never spent:** only hashes, fixed signatures and HASH160(co-sign key) are public.
2. **Spend in flight:** witness public (8+9 HORS values, one menu entry per stage, recovered keys, ECDSA pubkey + sig). This is the design point.
3. **Extra disclosure:** second witness (re-funded same script, refused broadcast, RBF re-grind), outsourced menu points, leaked seed.
4. **Long-term pubkey exposure:** the co-sign pubkey is revealed at spend. A_q gets its private key and it gives no further protection.

## Attack classes to be priced for every candidate (CP2 must fill all of them)
- Generic Grover on the forger's joint predicate over tx' (the PQB bound).
- Multi-target Grover second-preimage on table commitments (160-bit) → extra secrets → enlarged forger selection space.
- Menu leakage: SHA-1 preimage on menu commitments, or a dlog oracle on menu points if they are published.
- Alternative consensus-valid paths: other serialisations or recovery points (m), hashtype tricks (SIGHASH_SINGLE bug), FindAndDelete non-matching pushes, PICK/ROLL index shifting, stack padding (OP_DEPTH guard), DER-parsable commitments.
- Script-version paths: P2TR key path (Shor breaks NUMS and any internal key), P2SH 520-byte limit, P2WSH lacking FindAndDelete.
- Owner-side: secret reuse across outputs, interrupted signing that leaks secrets, RNG/seed derivation.
- Collision attacks (BHT, quantum ~2^(n/3) queries): upstream claims no property relies on collision resistance. This is **unverified** in CP1.

## Out of scope for v0.1
Consensus changes; relay or mining-pool trust (treated as availability, not security); side channels on the owner machine.
