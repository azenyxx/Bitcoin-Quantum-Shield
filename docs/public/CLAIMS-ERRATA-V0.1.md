# Claims Errata v0.1 (supersedes statements in RC1 documents; the RC1 documents remain unchanged as history)

| RC1 location | RC1 statement (paraphrased) | Current scoped statement |
|---|---|---|
| Whitepaper draft §10; ARCHITECTURAL-DECISION-MATRIX | No n = 256 standardized signature admits a reduction reaching 128 at success ½ | For the **isolated HK22 SM-UD term** analysed, the threshold is 2^119.415. No complete reduction for SLH-DSA-SHA2-256s reaching the target was identified **in the sources reviewed**. This is not a statement about all n = 256 signatures or all possible reductions |
| Whitepaper §1/§5/§10; master architecture §2 | No no-fork architecture qualifies | No configuration **within the investigated PQB-derived family and constraints** reached the target. This is not a universal impossibility result for Bitcoin Script |
| Whitepaper §8; A1 qualification report; security report | Pre-disclosure, SLH-DSA unforgeability is not needed | Within the primary A1 game, the qualitative event decomposition does not use a signature term. It is **not** a quantitative reduction (F-124), the commitment transfer is OPEN, and A1 authorization is NOT ESTABLISHED |
| Consolidated security report §3; master architecture §4 | BQSAM v2 is injective on the bound-field projection | The **canonical serialization** of the bound fields is injective. The **SHA-512 hash** of it is not injective; binding relies on collision resistance (an assumption) |
| Various (category 5, 158.65 for H320, FORS 166.72/123.37) | presented beside system verdicts | These are **primitive-level or idealized estimates**, not full-system BQS security levels |
| Consolidated benchmarks; the RC1 index of evidence/checkpoints/*-ARCHIVE.sha256 | archive-hash files in the repository | Archive-hash files were never tracked. Use docs/report/HISTORICAL-ARCHIVE-HASHES.sha256 (verified ledger) |
| LEVEL4-RECOVERY-HANDOFF | isolated Core copy at /home/claude/btc/l4src | an environment path, **not available** in the package. Use the pinned revision f0de87f… and the patches |
| docs/archive/README-CP1.md | third_party/pqb/ present | not included (untracked). Pinned by commit only |
| CP8E-TEST-RESULTS (fresh build) | build log cp8e/build.log | the log is **empty** (the quiet build printed nothing). Preserved unchanged. Build success is evidenced by exit code and binary hashes in cp8e/fresh_binaries.txt only |
