# BQS Shield — Limitations v0.2

1. **No post-quantum protection.** Every classical spend, including the migration spend, reveals keys before confirmation.
2. **Evidence is fixture-bounded.** NOT_OBSERVED and CONDITIONAL never prove non-exposure. Shield has no chain access and does not see off-chain disclosure.
3. **Key resolution.** A hash-only key (not present in the evidence) cannot be linked to the same key under another encoding or type, so key independence is then reported as NOT_ESTABLISHED. Cross-encoding and negation identity apply only to keys present in the evidence.
4. **Script coverage.** Supported: single-key, bare m-of-n, P2SH-P2WPKH. Not supported (unsupported or excluded, never estimated): Miniscript, timelocks, Taproot script paths, nested P2SH-P2WSH.
5. **Private material.** Recognised formats only: extended private keys and WIF-shaped base58 strings. A 32-byte hex secret is indistinguishable from an x-only key. Detection is not exhaustive.
6. **The synthetic flag is self-declared.** Shield cannot verify that data is synthetic.
7. **Weights are upper bounds.** They assume 73-byte ECDSA and 65-byte Schnorr signatures, uncompressed P2PKH keys when the key is unknown, and compressed P2WPKH keys (policy). Fee rate is an integer in sat/vB.
8. **Overweight plans are rejected, not split.** Plans above 400,000 WU are rejected (relay policy); splitting is not implemented.
9. **Research limits (F-69)** are tool limits, not Bitcoin rules. Collections are counted after a size-bounded JSON parse.
10. **Unaudited research code.** Not production-ready.
