# Threat model v0.5 (BQS Native; earlier versions unchanged)
Unauthorised authorisation = a valid spend of U whose BQSAM-bound fields differ from every owner-signed message.

| Profile | Analysis | Estimate (attack cost, not a bound) |
|---|---|---|
| S1 single UTXO, no disclosure | forge SLH-DSA, or find a second preimage of the leaf/root commitment (256-bit tagged SHA-256) | 256s: ≈ 128 Grover-bit generic estimate for both layers. 128s: ≈ 64 |
| S2 after one valid authorisation | SLH-DSA is a stateless many-time scheme; disclosing signatures does not reduce the generic estimate up to the 2^64-signature bound. **Contrast:** PQB gives one witness, ever | unchanged [HEURISTIC + UPSTREAM CLAIM] |
| S3 interrupted signing / RBF / reorg | re-signing a replacement tx is safe (no one-time state). The deterministic variant used for fixtures should be hedged (opt_rand) in production | unchanged |
| S4 multi-target, T outputs | commitment layer: generic second preimage against any of T roots ≈ 2^((256 − log2 T)/2): **T = 1: 128; 2^10: 123; 2^20: 118; 2^30: 113**. Signature layer: SLH-DSA per-key PK.seed limits multi-key gains (design claim, UNVERIFIED); conservatively the same −½·log2 T | **< 128 for T > 1** [MATHEMATICALLY DERIVED, generic] |
| S5 quantum adversary | no classical path exists (no key path, no ECDSA). Downgrade: alg id is committed in the leaf and bound in the message. Parser ambiguity: strict template and exact lengths. Cross-protocol: FIPS 205 context + domain. Alternative paths: every leaf must pass the same rule; unknown versions/algs fail. Collisions: the message is owner-built; multi-party use is out of scope | see above |

Secrets: SLH-DSA sk (seed-derived in fixtures only). Real keys need hedged signing and secure storage.
