# PQ Key Lifecycle Policy v0.2 (conceptual; no wallet implementation)

Supersedes the scope of v0.1 and adds exposure stages. q_policy ≤ 2^16 signatures per key remains **documentation only**: it is not a proven threshold and not enforced by consensus.

**A1 → A2 transition.** A key moves to A2, permanently, at the **first moment any of the following leaves the owner's trusted boundary**:
- a signature, the leaf script / pk, a Merkle path or sibling, or a seed or derivation label;
- this includes handing anything to a signing device, coordinator, PSBT peer, broadcast node or backup service outside that boundary.

**A disclosed key is never relabelled A1.** That holds after an abandoned transaction, RBF replacement, a failed broadcast, or a reorg that removes the spend.

1. **Fresh keys.** Each new UTXO gets a fresh, independent key generated under the KEY-ENTROPY-ANALYSIS specification.
2. **Unique commitments.** One commitment per UTXO; no root reuse. A deliberately shared root is one target, and all its UTXOs change stage together.
3. **Undisclosed leaf metadata and paths.** Store them encrypted. Never log, index or send them to watch-only services. Merkle paths are revealed only at spend.
4. **Off-chain signature disclosure.** Any off-chain sharing (coordinators, previews) counts as disclosure.
5. **Spend.** Broadcast moves the key to A2. Spend the whole UTXO, with change to a fresh A1 commitment.
6. **Replacement / abandonment.** Each replacement is a new signature, so q rises. The key stays A2. Re-sign only to the same destination set where possible; migrate the funds to a fresh A1 commitment once confirmed.
7. **Confirmation delay and reorgs.** Exposure lasts from broadcast until (and beyond) confirmation. A reorg does not restore A1. After a reorg, re-broadcast or move to a fresh commitment.
8. **Backup and restore.** Backups must not lower the seed's min-entropy. Restoring must not reset signing counters, which would roll them back.
9. **Multiple devices.** Use a shared monotonic signing counter, or exactly one designated signer per key.
10. **Counter rollback.** If rollback cannot be excluded, retire the key: migrate to a fresh commitment.
11. **Key and root reuse.** Prohibited by policy (A4 is not established).

Not established for A2–A4. This policy reduces exposure; it does not create security beyond the stage verdicts.
