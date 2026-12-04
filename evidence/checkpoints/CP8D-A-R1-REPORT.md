# BQS-001 / CP8D-A-R1 — CHECKPOINT REPORT

**STATUS: RESEARCH PARTIAL.** Substantive theorem analysis was done on partially extracted primary sources plus the verified EasyCrypt source. Full-text and hash-pinned verification of coefficients and FIPS 205 retrieval remain open.

**QSEC VERDICT: QSEC128-NOT-ESTABLISHED.**

1. **Resources.** The percentage cannot be measured. Wall time about 496 s of commands. Tool calls: 3 web reads, 3 shell calls, and 1 delivery call; 7 of 8 including delivery. No subagents, no spend.
2. **Baseline.** Archive 5b782849…33e8 OK; HEAD c801e51; clean tree. Frozen sources 0 diff.
3. **Sources.** See SOURCE-PROVENANCE-REGISTER-V0.2.md.
   - 2022/346, 2024/910 and 2022/1061 are PARTIAL PRIMARY.
   - The EasyCrypt repository is VERIFIED FORMAL PROOF SOURCE (commit a28e4c53…, proofs not re-run).
   - FIPS 205 was not retrieved; parameters were checked against implementation source and ACVP.
   - No hashes were fabricated.
4. **F-54.** All HK22 Thm 3 and EasyCrypt Thm 4 terms are mapped to PRF / PRF_msg / H_msg / F / H / T_l. SHA-256 is used only in F and PRF, each a single compression. ITSR and DSPR are conjectured. The SM-UD term reaches ½ at 2^123.4 (2^119.4 with ×w) → **SIGNATURE = UNKNOWN**. This is a guarantee limitation, not an attack.
5. **2024/910.** The machine-checked proof is a classical reduction structure over abstract tweakable hashes. There is no quantum or SHA-2 statement, so quantum lifting is OPEN.
6. **2022/1061.** NOT APPLICABLE UNDER STATED CONDITIONS to frozen 256s (T_l and H use SHA-512). The residual SHA-256 in F and PRF is OPEN.
7. **Multi-user.** No theorem exists. The hybrid costs log2 U / α. Attack estimates for keyed functions are unchanged by U.
8. **FORS.** High-probability conditional bound derived.
   - q = 2^16: ≥ 166.72 iterations.
   - q = 2^64: 123.73.
   - Classified CONDITIONAL; not a guarantee or an attack.
9. **Composition.** INCOMPLETE. SIGNATURE, BINDING and OTHER are UNKNOWN; COMMITMENT is a CONDITIONAL generic estimate.
10. **F-105 / F-106.** Resolved in model v4: {"passed": 26, "total": 26}. The first run was 22/26 because of harness defects; these are disclosed in the test results.
11. **Archive.** BQS-CP8D-A-R1-source.tar.gz. SHA-256 in CP8D-A-R1-ARCHIVE.sha256 and in the delivery message.
12. **Owner decisions.**
    - F-107 metric: a single 256-bit ideal search caps at 126.65 iterations at success ½.
    - Supply hash-pinned PDFs (FIPS 205, 2022/346, 2024/910, 2022/1061) for full-text verification.
    - Optionally authorize an EasyCrypt re-check environment (no Docker).
    - Authorize the next checkpoint.

**Interpretation calls.**
- "2h+1" is read as 2^(h+1) with h = 64.
- Lemma 3's q is read as adversary quantum queries.
- The A-NA citation comes from general knowledge.
- S7 is taken from SECURITY-DEFINITIONS-V0.7: conventional outputs, out of scope (corrected in a follow-up commit after lookup).
