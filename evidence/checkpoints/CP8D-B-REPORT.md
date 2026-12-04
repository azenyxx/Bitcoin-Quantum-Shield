# BQS-001 / CP8D-B — CHECKPOINT REPORT

**STATUS: PASS (CP8D-B scope).**

**QSEC VERDICT: QSEC128-NOT-ESTABLISHED (unchanged).**

1. **Resource use.** The percentage cannot be measured. Command wall time about 241 s. Tool calls: 1 pre-authorization question (excluded), 3 work calls (this report written in work call 3), 1 delivery call. No downloads attempted.
2. **Baseline integrity.** CP8D-A archive SHA-256 OK; HEAD bf31da8 clean; manifest 475/475.
3. **Native preservation.** Diff 0 lines. CP5 118, CP6 64, CP8A 24, CP8B 10; signed vectors byte-identical (CP8D-B-TEST-RESULTS.txt).
4. **Shield F-83 to F-88.** All reproduced by differential (s17–s21; F-86 and F-88 by command and API tests) and RESOLVED, EXPERIMENTALLY VERIFIED. See research/shield/SHIELD-RELEASE-REMEDIATION-V0.3.md. Output schemas bumped to v3.
5. **Test results.**
   - Active release command `cargo test --release -p bqs-shield` exits **0** (cp8c 15/15, cp8d_b 6/6).
   - Historical CP7 file preserved byte-identically (sha256 03aa8000…67e7) at historical/cp7_tests.rs. Run separately: 35/36 (c03, documented behaviour change).
6. **F-89 to F-98.**
   - Corrected: F-89, F-90, F-91, F-92 (scope), F-93, F-94, F-95, F-97 (reduction OPEN).
   - Registered: F-96, F-98.
   - Detail: research/mathematics/MATHEMATICAL-REMEDIATION-REGISTER.md.
7. **Revised mathematical results** (model v2: {"passed": 19, "total": 19}).
   - H320 success-1/2 iterations: 158.6515 / 153.6515 / 148.6515 / 143.6515 / 138.6515.
   - FORS at 2^64: mean and typical-history estimates both 126.655 iterations; reclassified as an idealized estimate, not a qualified attack. S3 is now OPEN.
   - Multi-user exponent loss is log2 U / α (illustrative, HYPOTHETICAL).
   - Typed composition rejects incompatible units, budgets and metrics, and returns INCOMPLETE when terms are missing.
8. **Remaining proof obligations.**
   - F-54: theorem mapping and coefficients.
   - Quantum lifting of the composition.
   - OTHER term (implementation and L4).
   - QRES gate, depth and QRAM costs.
   - F-92 non-Grover multi-user strategies.
   - F-97 txid-to-spend reduction.
   - 2022/1061 residual applicability.
   - Signing-count enforcement.
9. **Overall QSEC verdict.** QSEC128-NOT-ESTABLISHED. No profile is BELOW-TARGET on qualified evidence.
10. **Source-recovery handoff.** research/mathematics/SOURCE-RECOVERY-HANDOFF.md.
11. **Archive.** BQS-CP8D-B-source.tar.gz. SHA-256 in CP8D-B-ARCHIVE.sha256 and in the delivery message.
12. **Owner decisions required.**
    - Supply the source PDFs for CP8D-A-R1.
    - Accept the provisional 2^16 lifecycle policy as documentation-only.
    - Approve BQSAM v3 chain-domain binding as a future requirement.
    - Authorize the next checkpoint.
