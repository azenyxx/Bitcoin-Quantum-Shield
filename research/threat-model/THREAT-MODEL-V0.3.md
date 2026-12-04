# Threat model v0.3 (extends v0.2; v0.1 and v0.2 unchanged)
New in CP3:
1. **Transaction binding rests on the puzzle stages alone.** Test N10: a forger with the revealed values recomputes the recovered keys (public functions of z) for new outputs, and the selection component accepts it. Every quantum-relevant guarantee therefore depends on the DER-puzzle predicate and A2 [EXPERIMENTALLY VERIFIED for the component].
2. **Selection binding holds against hash-capable forgers without preimages** (N1–N7, N3/N4 rounds). Rejection reasons: EQUALVERIFY, non-canonical DER, consumption, DEPTH. None depends on ECDSA secrecy, because keys were recomputed by the "attacker". N8 is the only ECDSA-dependent control.
3. **Harmless malleability** (M1): a non-minimal index push is consensus-VALID with identical outputs and policy-INVALID. It changes the txid only. This is a pinning/descendant risk, not theft.
4. **Multi-target commitments:** 160-bit tables/menus cap per-secret cost at ~2^76–77.5. 256-bit gives ~2^124.5. Across V vaults: −½·log2 V. One secret = partial disclosure (≈ log2(t+1) bits), not authorisation.
5. **Secrets must be unique** across vaults and entries. A chain table reveals rungs ≥ k after round k. Two spends of one table give state 3c (UPSTREAM 44.94).
6. **A2 probe** (reduced predicate p=1/8, 60,000 deterministic samples): marginals, pairs and the triple are consistent with independence (|z| ≤ 1.67; triple 119 vs 117.2). Power: only deviations > ±18% (triple) or ±6% (pairs) are excluded. **This cannot establish full-strength or QROM independence.**
