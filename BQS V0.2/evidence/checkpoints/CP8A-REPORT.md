# BQS-001 / CP8A — CHECKPOINT REPORT

**STATUS: PARTIAL.** Priority A: PASS. Level 4: BLOCKED (resource limits).

No production-readiness claim and no 128-bit system-security claim is made. The no-fork 128-bit objective remains OPEN.

1. **Resource consumption.**
   - The percentage of session resources cannot be measured from inside the session.
   - Wall clock at report time: ~998 s of the 30-minute cap.
   - Tool calls: 1 pre-authorization question (excluded), 5 work calls (this report written in work call 5), 1 delivery call.
   - Peak RSS: Rust suite VmHWM:     8856 kB; Core harness VmHWM:	   13860 kB.
   - No background processes, no nodes, no network beyond apt-get update.
2. **Baseline integrity.** CP7 archive SHA-256 OK; HEAD 529f591 clean; CP7 manifest 326/326.
3. **Register restoration.** research/native/PENDING-REMEDIATION-REGISTER-V0.2.md holds individual F-48…F-58 records. The CP7 register is preserved unchanged.
4. **F-48…F-58.** F-48, F-49 and F-50 are REMEDIATED-IN-HARNESS. F-51 PARTIAL. F-52 SPECIFIED. F-53 PARTIAL. F-54, F-55 and F-56 OPEN. F-57 RESOLVED. F-58 RESOLVED at prototype level. None is closed at node level.
5. **Shared context.** TxAuthContext (ctx.rs) computes the SHA-512 BQSAM v2 commitment once per transaction. BQSAM v2 bytes are unchanged (B01; CP6 fixtures byte-identical). Stale context, altered spent outputs, cross-input and cross-profile replay are all rejected (B03–B09). EXPERIMENTALLY VERIFIED.
6. **FFI architecture.** Opaque handle with create / verify / destroy, RAII on the C++ side, catch_unwind, bounds checks, fail-closed. See FFI-SAFETY-ANALYSIS. Null and length checks are not claimed to protect against invalid pointers.
7. **Deterministic activation and thread safety.**
   - The rule is selected at compile time in an isolated interpreter copy, with 0 global-hook references.
   - The context travels with the checker; a missing context fails closed (C02-core).
   - Parallel verdicts are deterministic (C03, C04, C03-core).
   - EXPERIMENTALLY VERIFIED in the harness. Node integration is UNVERIFIED.
8. **Experimental node build.** BLOCKED. A bounded readiness assessment was performed; no build was attempted (LEVEL4-QUALIFICATION.md).
9. **UTXO and chainstate integration.** Prevouts come only from an emulated UTXO map. Real chainstate is OPEN (F-51).
10. **Consensus and block-level tests.**
    - Core CheckTransaction rejects duplicate inputs and invalid amounts.
    - Missing and double-spent inputs are rejected.
    - An emulated block with an invalid PQ authorization is rejected with the UTXO set unchanged; no mempool exists.
    - Valid mixed and multi-input blocks connect.
    - Disconnect, revalidate and restart are emulated.
    - Core harness: SUMMARY total=84 pass=84. These are harness emulations, not node qualification.
11. **Historical regression.** CP5 SUMMARY pass=118 fail=0; CP6 SUMMARY pass=64 fail=0; CP6 fixtures byte-identical; CP6 Core harness SUMMARY total=37 match=37; Shield test result: ok. 36 passed; 0 failed; 0 .
12. **Validation-path scaling.**
    - Counters on the actual Core-to-Rust path give core_ser=1, rust_parse=1, txctx=1, sigv=k for k = 1..16.
    - This is O(M + k·C_verify), down from Θ(k·M) for the legacy path. Established by counters and source review.
13. **Resource and DoS findings.**
    - About 0.75–0.87 ms per verification; invalid signatures cost about the same.
    - Depth or format violations are rejected before any signature work.
    - At most about 132 native inputs per block, roughly 0.1 s of single-core verification.
    - No safe network budget is claimed (F-56 OPEN). MATHEMATICALLY DERIVED and HEURISTIC.
14. **Shield.** Frozen (0-line diff); 36/36. F-59…F-70 recorded for CP8B, with the F-70 correction.
15. **Remaining blockers.**
    - L4 node build and lifecycle
    - real chainstate, mempool, ConnectBlock and reorg/restart
    - script-cache flagging
    - regtest-only startup guard
    - F-54 security analysis
    - F-56 validation budget
16. **Archive.** BQS-CP8A-source.tar.gz. Its SHA-256 is in evidence/checkpoints/CP8A-ARCHIVE.sha256 (outside the archive) and in the delivery message.
17. **Recommended CP8B scope.**
    - L4 with a longer time budget: install dependencies, build, CheckInputScripts integration, script-cache flag, regtest guard, lifecycle 1–10, reorg/restart on a node.
    - Shield F-59…F-70.
    - Begin the F-54 analysis.
18. **Owner decision required.**
    - Authorize CP8B and its scope.
    - Accept or reject a raised time budget for L4.
    - Confirm the mode-2 reference-profile policy (research-only).

Test defects during CP8A, all preserved:
- Rust run 1, B06c: comparator defect.
- Core run 1: fixture defect.
- Run 2 of both suites: stale binaries after a build failure.
- Final run 3: Rust SUMMARY pass=24 fail=0; Core SUMMARY total=84 pass=84.
