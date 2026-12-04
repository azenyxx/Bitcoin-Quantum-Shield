# QRES references (CP4; bounded literature pinning)
| Reference | Identifier | Use | What was confirmed |
|---|---|---|---|
| Roetteler, Naehrig, Svore, Lauter, "Quantum resource estimates for computing elliptic curve discrete logarithms", ASIACRYPT 2017 | arXiv:1706.06752; IACR ePrint 2017/598 | EC arithmetic circuits | Shor-ECDLP over an n-bit prime field: ≤ 9n + 2⌈log2 n⌉ + 10 qubits, ≤ 448n³log2 n + 4090n³ Toffoli (confirmed from abstract via search) |
| Häner, Jaques, Naehrig, Roetteler, Soeken, "Improved quantum circuits for elliptic curve discrete logarithms" | arXiv:2001.09580 | improved EC circuits | identifier and title confirmed; figures **not retrieved** |
| Amy, Di Matteo, Gheorghiu, Mosca, Parent, Schanck, "Estimating the cost of generic quantum pre-image attacks on SHA-2 and SHA-3", SAC 2016 | arXiv:1603.09383; IACR ePrint 2016/992 | reversible SHA-256 Grover cost | SHA-256 pre-image circuit ≈ 2^153.8 surface-code cycles deep, ≈ 2^12.6 logical qubits, ≈ 2^166.4 logical-qubit-cycles; ≈ 2^128 queries (confirmed from abstract) |
| Grover-optimality (Zalka 1999), parallel-search accounting, NIST CFP MAXDEPTH, Jaques et al. AES Grover oracles | recalled identifiers (quant-ph/9711070; arXiv:1910.01700) | parallel search, depth limits | **UNVERIFIED** in CP4 |

## Symbolic oracle model (C0), Shor ≠ oracle
- Per stage the oracle needs one **variable-scalar fixed-base** multiplication u·G with u = −r⁻¹z in superposition: about n controlled additions of classical points 2^i·G.
- Shor-ECDLP needs about 2n controlled additions, plus QFT and windowing differences.
- So G_EC ≈ ½·(Shor Toffoli count) is a **HEURISTIC structural approximation, not an equivalence**. From the RNSL formula at n=256: 448·n³·8 + 4090·n³ ≈ 1.29·10^11 ≈ 2^36.9 Toffoli (full Shor), giving G_EC ≲ 2^35.9 [formula MATHEMATICALLY DERIVED; ½ factor HEURISTIC].
- G_SHA per compression: not extracted (Amy et al. reports full-attack costs). Kept **symbolic**.
- QRES(C0) ≈ (π/4)·2^64.05 · 2·Σ_stages[G_EC + (c_t + 2 + 1.5m)·G_SHA + G_mod]. **This is not QSEC**, and a high gate cost is not 128-bit query security.
