# Commitment security analysis (H08, CP3)
For w-bit commitments to uniformly random 256-bit secrets, against a Grover adversary [MATHEMATICALLY DERIVED, generic]:

| Property | 160-bit (HASH160 / SHA-1 menu) | 256-bit (SHA-256) | Relevance |
|---|---|---|---|
| Single-target preimage | 2^80 | 2^128 | gives one secret for a chosen entry |
| Multi-target preimage, n targets | 2^((160−log2 n)/2) ≈ 2^76.0–76.6 (n=109–272) | ≈ 2^124.4–124.6 (n=109–180) | gives one secret for *some* entry |
| Second preimage | = preimage (the adversary needs any opening value) | same | same consequence |
| Collision (BHT ≈ 2^(w/3)) | ≈ 2^53 | ≈ 2^85 | **Not used**: commitments are honestly generated; no adversary-chosen inputs [DERIVED; holds while the owner's software is honest] |

## Partial recovery ≠ authorisation
One extra secret lets the forger swap one selection: the round's tries go from 1 to C(t+1, t) = t+1, a gain of log2(t+1) SEC bits [HEURISTIC: assumes distinct selections give independent digests].
A full forgery still needs the joint puzzle search over tx'. The optimiser therefore uses

QSEC_eff = log2 min_{e,f} [ e·2^((w_t − log2 n)/2) + f·2^((w_m − log2 ΣK)/2) + 2^((SEC − G(e) − f)/2) ]

where G(e) is the greedy best gain from e extra table secrets and each extra menu entry gives 1 bit [HEURISTIC]. Results:
- **PQB:** 64.05 = nominal; preimages are not binding.
- **3-round (nominal 84.18):** 160-bit tables give 78.9–79.2; 256-bit table with 160-bit menu gives 82.3.
- **Nominal 146.94 (6 rounds, hypothetical s=4):** effective 129.0. **256-bit commitments do not by themselves give 128:** the multi-target bound (~124.5 per secret) means nominal QSEC must exceed 128 by a margin.
- **Multi-vault:** across V vaults the per-secret cost drops by ½·log2 V (not included above).
- **Adaptive adversaries:** included through the min over (e, f).
- **The co-signature counts as zero** post-quantum authorisation after its pubkey is revealed.
