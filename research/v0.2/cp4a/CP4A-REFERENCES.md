# CP4A — Primary sources
| Source | Version / identifier | Used for | SHA-256 |
|---|---|---|---|
| NIST FIPS 205 (SLH-DSA), Aug 2024 | Table 2 (256s), Alg. 20 (sig size) | Parameters (formulas re-derived in script P1) | Not obtainable this checkpoint (no download); carried: unpinned (OPEN-OBLIGATIONS) |
| Hülsing, Kudinov, *Recovering the tight security proof of SPHINCS+*, ASIACRYPT 2022 / ePrint 2022/346 | iacr.org/archive/asiacrypt2022/137910192/137910192.pdf (stored copy via fetch tool) | Thm 3 (§7.2), Lemma 3 (§8.3), Table 1 (§8.1) | Not obtainable (fetch tool returns text only) |
| Barbosa, Dupressoir, Hülsing, Meijers, Strub, *A Tight Security Proof for SPHINCS+, Formally Verified*, ASIACRYPT 2024 / ePrint 2024/910 | Thm 4, lemma `EUFCMA_SPHINCS_PLUS`, commit a28e4c53 (frozen record) | Classical machine-checked structure | Frozen record only |
| Do, Nguyen, Trieu, Vu, *A tight security analysis of the FIPS-205 standard (SLH-DSA)*, ePrint 2026/632 | Abstract only | Newer result: PRE/openPRE instead of SM-DSPR | **Not audited**; to be read in CP4B |
| Bennett, Bernstein, Brassard, Vazirani (1997); Zalka (1999) | Standard results | Unstructured quantum search optimality, Θ(2^{n/2}) | n/a (textbook results, not re-fetched) |
| NIST FIPS 204 (ML-DSA) | Table 2 sizes | Alternative L sizes | **Recalled, not re-fetched** |
