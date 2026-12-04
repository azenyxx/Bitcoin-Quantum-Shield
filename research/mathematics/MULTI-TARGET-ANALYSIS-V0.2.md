# Multi-target analysis v0.2 (F-37)
Generic model Q_commitment(T) ≈ (n − log2 T)/2 [MATHEMATICALLY DERIVED; conditional estimate, not a lower bound]. Reproduced by suite6 M1:

| n \ T | 1 | 2^10 | 2^20 | 2^30 | 2^40 |
|---|---|---|---|---|---|
| 256 | 128 | 123 | 118 | 113 | 108 |
| 288 | 144 | 139 | 134 | 129 | 124 |
| **320** | **160** | **155** | **150** | **145** | **140** |
| 384 | 192 | 187 | 182 | 177 | 172 |
| 512 | 256 | 251 | 246 | 241 | 236 |

**Caveats:**
- **(i) Membership oracle.** The multi-target speed-up assumes a quantum-accessible membership test over T targets (QRAM or a size-T circuit). That cost is excluded, so the table is conservative for the defender.
- **(ii) Intermediate commitments.** Proof elements are witness data, so the attacker may target *any* publicly known node whose upward path is known, not only roots. T_eff = unspent roots + nodes revealed by earlier spends of reused roots. **Root reuse enlarges T.**
- **(iii) Structured preimages.** The leaf template leaves 64 B of pk freedom, so it is no harder than a random preimage.
- **(iv) Domain separation.** Distinct length-prefixed tags stop cross-use between leaf, branch and context hashes. Truncating SHA-512 to 320 bits is assumed random-oracle-like (HEURISTIC).
- **(v) Collisions.** These matter only if an attacker contributes leaves to a tree (multi-party). BHT ≈ 2^(n/3): 2^85 at 256 bits, **2^106.7 at 320 bits**, so multi-party trees are **out of scope / capped near 107**.
- **(vi)** A successful commitment second preimage *is* full spending authority (the attacker's own pk).
- **(vii)** The signature layer is analysed separately (SIGNATURE-SECURITY-ANALYSIS).

**Do not read 160/145 as system security.**
