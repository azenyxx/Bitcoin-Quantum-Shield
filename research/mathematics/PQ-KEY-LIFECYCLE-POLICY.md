# PQ Key Lifecycle Policy (provisional research policy; F-98)

- **Policy.** q_policy ≤ 2^16 signatures per SLH-DSA key, with fresh independent keys preferred for new UTXOs.
- **Not a proven security threshold and not enforced by consensus.** Under the idealized FORS model, 2^16 signatures give 176.65 iterations. That is a margin indicator, not a guarantee.
- **Why consensus cannot observe signing.**
  - Signatures are produced off-chain. Only the confirmed spend becomes visible.
  - Abandoned transactions, RBF and fee-bump variants, PSBT rounds, failed broadcasts and reorg re-signing all create signatures that never confirm.
- **Hazards.**
  - Key reuse across UTXOs or wallets.
  - Restoring from a backup with stale counters (counter rollback).
  - Several devices signing under one key without a shared counter.
  - Recovery tooling that re-signs.
  - Deterministic signing: identical messages re-sign identically, but any change to the transaction is a new message.
- **Availability failure.** Exhausting a counter or losing its state can leave funds unspendable under a strict policy. Wallets need migration and rotation paths.
- **Status.** Documentation only. No wallet signing implementation is authorized or provided.
