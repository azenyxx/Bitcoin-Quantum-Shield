# Source Provenance Register (CP8D-A)

**Retrieval method.**
- Direct downloads (curl) of all five primary PDFs were refused by this environment's network proxy (HTTP 403 CONNECT); see evidence/checkpoints/cp8d-a.
- No alternative route was attempted. **No document SHA-256 could be recorded.**
- Content was read through the session's web-fetch tool. That tool returns model-extracted text and summaries, not hashable bytes. Every statement below is therefore classified **TOOL-EXTRACTED, NOT HASH-PINNED**, and anything that needs a full proof text is **UNVERIFIED**.

| # | Title / authors | Identifier, version | URL | Retrieved | What was read | Applicability / limits |
|---|---|---|---|---|---|---|
| 1 | FIPS 205, Stateless Hash-Based Digital Signature Standard (NIST) | FIPS 205, published and effective 2024-08-13 | https://nvlpubs.nist.gov/nistpubs/FIPS/NIST.FIPS.205.pdf | yes (tool extract, 2 parts) | Table 2 row SLH-DSA-SHA2-256s (p.43); §11.2.2 SHA2 cat 3/5 definitions (p.46); Alg. 22 M′ (p.39); 2^64 signatures-per-key design bound (p.43); cat-5 claim for n=32 (p.44); App. A SHA-512 change rationale (p.51); hedged default / deterministic option (§9.2, p.36); ctx ≤ 255 bytes (§10.2) | Primary. Matches the slh-dsa 0.1.0 source exactly (table in SLH-DSA-PARAMETER-VERIFICATION) |
| 2 | Hülsing, Kudinov — Recovering the tight security proof of SPHINCS+ | ePrint 2022/346, latest revision 2022-08-19 (2 revisions) | https://eprint.iacr.org/2022/346 | abstract page only | Abstract: flaw (Kudinov–Kiktenko–Fedorov 2020) traced to the WOTS proof; WOTS-TW; tight proof with a factor-w loss; quantum query lower bounds for generic attacks on hash properties | **Theorem statements, assumptions, QROM coverage and coefficients NOT READ → UNVERIFIED** |
| 3 | Barbosa, Dupressoir, Hülsing, Meijers, Strub — A Tight Security Proof for SPHINCS+, Formally Verified | ePrint 2024/910, received 2024-06-07 | https://eprint.iacr.org/2024/910 | abstract page only | EasyCrypt formalisation of the 2022 proof; prior proofs flawed | Classical vs quantum scope not stated on the page → **UNVERIFIED**. Not assumed to be a QROM theorem |
| 4 | Perlner, Kelsey, Cooper — Breaking Category Five SPHINCS+ with SHA-256 | ePrint 2022/1061 (PQCrypto 2022), 2022-08-15 | https://eprint.iacr.org/2022/1061 | abstract page only | DM-SPR failure of the SHA-256 instantiation at cat 5 (Antonov); complete forgery, about 40 bits below claimed classical security; attack through WOTS+ public keys | Attack details and exact parameter sets NOT READ |
| 5 | NIST SP 800-230 ipd (additional SLH-DSA parameter sets) | draft | https://csrc.nist.gov/pubs/sp/800/230/ipd | **not retrieved** (curl 403; no fetch budget left) | — | Optional objective NOT COMPLETED |
| 6 | NIST PQC evaluation criteria, SPHINCS+ round specifications | — | — | not retrieved | — | not used |
| 7 | RustCrypto slh-dsa 0.1.0 | crates.io; Cargo.lock pinned | local registry source | **yes, hash-pinned** (evidence/checkpoints/cp8d-a/slh_dsa_crate_source_hashes.txt) | `src/hashes/sha2.rs`: Sha2_256s = Sha2L35<U32,U47>; parameters; H/T/H_msg/PRF_msg on SHA-512, F/PRF on SHA-256 | Implementation, unaudited |
| 8 | BIP-141/341/342 | — | — | not retrieved | — | Used only for structural comparison (STATIC); no claims depend on them |

Secondary sources (Grover, BHT, QROM bounds, multi-user security, SHA circuit costs) were **not retrieved**. Where the analysis uses textbook Grover/BHT query formulas, these are labelled MATHEMATICALLY DERIVED (idealized). Their published lower-bound theorems are cited as UNVERIFIED.
