# CP2E — SLH-DSA-SHA2-256s key-generation query inventory

**Parameters**, verified in pinned slh-dsa 0.1.0 `hashes/sha2.rs` l.356–365 (Sha2_256s = Sha2L35<U32,U47>): n = 32; WotsSigLen = len = 67; HPrime h′ = 8; D = 8; w = 16.

**Construction.** Key generation is FIPS 205 Algorithm 18 (supervisor-verified, printed p.34): `from_seed` computes PK.root = xmss_node(SK.seed, 0, h′ = 8, PK.seed, ADRS{layer = d−1 = 7, tree = 0}). Only the top XMSS tree is built.

| Oracle evaluations (message level) | Count | Oracle and message length |
|---|---|---|
| PRF (WOTS secret, type 5) | 2^8·67 = 17,152 | SHA-256, 118 B |
| F (chains: hash indices 0..14, so 15 per chain) | 2^8·67·15 = 257,280 | SHA-256, 118 B |
| T_l (WOTS+ public-key compression, type 1) | 2^8 = 256 | SHA-512, 2294 B |
| H (XMSS internal nodes, type 2) | 2^8 − 1 = 255 | SHA-512, 214 B |
| **Total C** | **274,943** (log₂ ≈ 18.07) | SHA-256: 274,432; SHA-512: 511 |

- No other oracle calls occur: there is no FORS, no H_msg and no PRF_msg, and SK.prf is unused.
- **C ≤ 2^20 is valid.**

**Compression-function calls** (physical cost, not random-oracle units):
- **Plain:** SHA-256 needs 2 blocks per call, SHA-512 H needs 2, and T_l needs 19. That is 548,864 SHA-256 compressions plus 5,374 SHA-512 compressions.
- **With a cached PK.seed‖0 midstate** (one block): SHA-256 needs 1, H needs 1, and T_l needs 18. That is 274,432 SHA-256 compressions plus 4,863 SHA-512 compressions.

**Address separation** (ADRSc = ADRS[3] ‖ ADRS[8:16] ‖ ADRS[19] ‖ ADRS[20:32]; `address.rs`):
- All C addresses within one execution are distinct. This is checked by enumeration in cp2e_eval.py.
- PRF and F messages share a length but differ at message byte 73 (type 5 vs 0).

This inventory supports Lemma K. It does **not** close F-126: adversarial key-search cost in query units, Grover iterations and reversible-circuit cost all remain open.
