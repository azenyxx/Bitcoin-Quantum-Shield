# BQS-001 / CP8C — CHECKPOINT REPORT

**STATUS: PASS (Shield hardening scope).**
- All of F-59 to F-70 are remediated and experimentally verified.
- The one historical CP7 test that deviates (c03) does so by design under F-60.
- No production-wallet readiness and no post-quantum protection claim is made; the 128-bit QSEC objective is unchanged.
- CP8B remains **BLOCKED**.

1. **Resource consumption.**
   - The percentage cannot be measured from inside the session.
   - Command wall time about 246 s.
   - Tool calls: 1 pre-authorization question (excluded), 4 work calls (this report written in work call 4), 1 delivery call.
   - No background processes; no network beyond the crates.io dependency fetch.
2. **Baseline integrity.** CP8B archive SHA-256 OK; HEAD afcd102 clean; CP8B manifest 400/400 before changes.
3. **Native preservation.** 0-line diff in crates/bqs-native, crates/bqs-pqcrypto, scripts/native_harness, scripts/l4 and tests/native. CP5 118, CP6 64, CP8A 24, CP8B 10; fixtures byte-identical.
4. **F-59 to F-70.** See research/shield/SHIELD-REMEDIATION-REGISTER-V0.2.md. All RESOLVED and EXPERIMENTALLY VERIFIED: original defects shown by the v0.1-vs-v0.2 differential, plus 15 positive/negative regression tests. F-66 is additionally enforced at type level (STATIC SOURCE REVIEW).
5. **Exposure indexing.** Validated x-coordinate identity covering both encodings and the negation, with provenance. Private known_scripts are no longer conflated with public exposure.
6. **Destination policy.** Restricted allowlist with a verified inner-script commitment. Unknown, unconditional, unactivated and BQS Native inner scripts are rejected. Key independence is reported as ESTABLISHED or NOT_ESTABLISHED and never overstated.
7. **Multisig semantics.** Slot-accurate threshold reachability under A_q. PARTIAL (HIGH) is distinguished from THRESHOLD (CRITICAL); duplicate keys are handled.
8. **Weight and money.**
   - Conservative templates; the unknown-key P2PKH weight is corrected by +128 WU.
   - Exact CompactSize, marker and empty-witness terms verified.
   - 400,000 WU boundary verified (1,464 inputs READY, 1,465 inputs REJECTED).
   - MoneyRange enforced on all amounts and aggregates; exact satoshi conservation.
9. **Input and privacy boundaries.** 16 MiB size limit checked before read and before parse; collection, script and descriptor limits with exact-boundary tests; strict schema; no input content echoed; recognised private formats refused (not exhaustive).
10. **New regression tests.** 15/15 (crates/bqs-shield/tests/cp8c.rs), plus the 16-scenario differential.
11. **Historical regression.** Original Shield suite 35/36 (c03 deviates by design: P2WSH change without its witness script). Native suites as in item 3. The C++ Core harnesses were not executed (not in scope).
12. **Performance.** Rejected-plan latency is not comparable with a generated plan; see CP8C-BENCHMARKS.

    | n | validation + index | scan | plan |
    |---|---|---|---|
    | 10,000 | 126 ms | 69 ms | rejected, 3,096,356 WU |
    | 1,000 | — | — | READY, 310,055 WU |
13. **Native pending findings F-79 to F-82.** Recorded in PENDING-REMEDIATION-REGISTER-V0.4 together with the MAX_SPENT_BYTES policy. Not implemented.
14. **Remaining blockers.** CP8B build prerequisites (Native Level 4). None for Shield in this scope.
15. **Archive.** BQS-CP8C-source.tar.gz. SHA-256 in evidence/checkpoints/CP8C-ARCHIVE.sha256 and in the delivery message.
16. **Recommended next checkpoint.** CP8B-R1, once build prerequisites are provisioned: F-79 to F-82 plus Native Level 4. Optionally, Shield plan splitting (F-64 option 2).
17. **Owner decisions required.**
    - Provisioning route for the CP8B-R1 dependencies.
    - Whether c03 should be updated to the v2 schema (adding the witness script) or kept as the historical record of the F-60 behaviour change.
    - CP8B-R1 authorization.
