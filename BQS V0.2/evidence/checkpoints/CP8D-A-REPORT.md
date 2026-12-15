# BQS-001 / CP8D-A — CHECKPOINT REPORT

**STATUS: PARTIAL.** Primary sources could not be hash-pinned, and the SPHINCS+ proof texts could not be read.

**QSEC VERDICT: QSEC128-NOT-ESTABLISHED.**

1. **Resource use.** The percentage cannot be measured. Command wall time about 425 s. Tool calls: 1 pre-authorization question (excluded), 7 work calls (1 shell, 5 web reads, 1 shell; this report written in work call 7), 1 delivery call.
2. **Baseline integrity.** CP8C archive SHA-256 OK; HEAD 733c250 clean; manifest 447/447.
3. **Native and Shield preservation.** Frozen-scope diff: 0 lines. Regression results in CP8D-A-TEST-RESULTS.txt.
4. **Pending findings.** F-83 to F-88 registered in research/shield/PENDING-RELEASE-FINDINGS.md. The Native register is unchanged.
5. **Source retrieval.** curl to all primary PDFs was refused (403). Content was read through web-fetch extraction: FIPS 205 §§9–11 and App. A; the abstract pages of 2022/346, 2024/910 and 2022/1061. SP 800-230 was not retrieved. **No document hashes.** See SOURCE-PROVENANCE-REGISTER.md.
6. **FIPS 205 parameters.** Verified three ways (FIPS Table 2, the slh-dsa 0.1.0 source, and recomputation): n = 32, h = 64, d = 8, h′ = 8, a = 14, k = 22, lg_w = 4, m = 47, pk 64, sig 29,792. The cat-3/5 SHA2 instantiation is verified. BQSAM v2 = 138 bytes.
7. **Security definitions.** SECURITY-DEFINITIONS-V0.7.md.
8. **Proof applicability.** The 2022/346 tight proof (factor-w loss) exists per its abstract. Theorem, assumptions and QROM coverage are UNVERIFIED. 2024/910 is not treated as a QROM theorem.
9. **Historical cryptanalysis.** 2022/1061 (DM-SPR, about −40 classical bits at cat 5) motivated SHA-512 for H/T/H_msg/PRF_msg. Applicability to the FIPS 205 F/PRF (SHA-256) is neither shown nor excluded (OPEN).
10. **SLH-DSA single-key security.** Guarantee NE. Idealized generic attack ≈ 126.65 query bits (success 1/2) for any n = 256 preimage-type property.
11. **Multi-user.** Reduction loss log2 U (up to 40 bits; NE base). Generic per-user-keyed attacks gain nothing from U. H320 multi-target: 160 down to 140.
12. **Repeated signatures.** FORS exposure gives QSEC (success 1/2) = 126.66 at 2^64 signatures per key (CSEC 256.01), below 128 from about 2^63.75. BQS does not enforce one-time signing.
13. **H320.** Second-preimage/preimage terms 140–160 (QUALIFIED-CONDITIONAL, honest trees). Collision 106.67 is relevant only to S6 (OUT-OF-SCOPE).
14. **BQSAM v2.** Injective, fully bound except witnesses and scriptSigs (by design) and chain ID (cross-chain replay assumption). SHA-512 terms 254.65 / 170.67. Bitcoin txid second preimage (≈ 126.65) is a weaker system-level bound that BQS does not raise.
15. **Composition.** Four-term reduction sketch (CONDITIONALLY PROVEN, classical). Quantum lifting HYPOTHETICAL. Numerically INCOMPLETE because the signature term is NE.
16. **QSEC by profile.** S1 commitment and binding terms QUALIFIED-CONDITIONAL; S1/S2 signature OPEN; S3 BELOW-TARGET at q ≳ 2^63.75; S4/S5 OPEN; S6/S7 OUT-OF-SCOPE.
17. **QRES.** Parameterized formulas only. Numeric oracle costs NOT ESTABLISHED (sources not retrieved).
18. **Compact signatures (optional).** **NOT COMPLETED.** SP 800-230 not retrieved; no document produced.
19. **Model validation.** 14/14 checks passed (CP4 and CP6 reproductions, monotonicity, boundaries, log2, aggregation, unknown-term INCOMPLETE, bound direction, no underflow).
20. **Remaining proof gaps.**
    - F-54: the full QROM EUF-CMA theorem for SLH-DSA-SHA2-256s with coefficients
    - quantum lifting of the composition
    - whether one n = 256 preimage yields a forgery
    - QRAM and membership costs
    - 2022/1061 residual applicability
    - signing-count enforcement policy
21. **Archive.** BQS-CP8D-A-source.tar.gz. SHA-256 in CP8D-A-ARCHIVE.sha256 and in the delivery message.
22. **Recommended CP8D-B scope.**
    - Provide the primary PDFs, so they can be hash-pinned and their theorems transcribed.
    - Map the 2022/346 theorem terms to SHA2-256s.
    - Decide a signing-count policy (for example, a per-key cap far below 2^63.75).
    - Shield F-83 to F-88.
    - SP 800-230 review.
23. **Owner decisions required.**
    - Accept the QSEC definition (success-1/2 convention). Note that under strict query counting any n = 256 primitive sits at about 126.7 to 128, so ≥ 128 may require either a convention choice or larger-n primitives.
    - Whether S6 multi-party trees will ever be supported.
    - Source provisioning route.
