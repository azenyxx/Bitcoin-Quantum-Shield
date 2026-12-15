# BQS-001 / CP8B — CHECKPOINT REPORT

**STATUS: BLOCKED.** Level 4 is unqualified: the experimental node could not be built because Boost and libevent could not be installed from the trusted repository. No production-readiness and no 128-bit system-security claim is made; the no-fork 128-bit objective remains OPEN.

1. **Resource consumption.**
   - Percentage not measurable from inside the session; about 1823 s of the 60-minute cap at report time.
   - Tool calls: 1 pre-authorization question (excluded), 5 work calls (this report written in work call 5), 1 delivery call.
   - Two apt attempts consumed about 1,000 s (bounded timeouts). No background process remains; no node was started.
2. **Baseline integrity.** CP8A archive SHA-256 OK; HEAD 966233b clean; CP8A manifest 358/358; pinned Core f0de87f0 clean.
3. **Build environment and dependencies.** g++ 13.3.0, ld 2.42, cmake 3.28.3, rust 1.97.0. libevent-dev and libboost-dev were NOT installed (apt rc=124 twice). See LEVEL4-BUILD-REPORT.md.
4. **Actual build results.**
   - CMake option names verified against the pinned source.
   - Configure failed on Boost; the build never started.
   - Patched interpreter: a compile defect was found and fixed (attempt 2 rc=0).
   - validation.cpp, bitcoind.cpp and init.cpp could not be compiled here.
5. **F-48 to F-56.** F-48, F-49, F-50 and F-51 are implemented in source on the actual node path (CheckInputScripts / PrecomputedTransactionData) but not built (STATIC). F-52 is enforced in the hook. F-53 PARTIAL. F-54 OPEN (CP8D). F-55 OPEN. F-56 OPEN (preliminary bound).
6. **F-71 to F-78.**
   - F-71: remediated in Rust and the C ABI v2; 10/10 tests on a fresh binary.
   - F-72: explicit program, spent-output, index and wtxid checks; witness correspondence is structural.
   - F-73: rule identity added to the cache key; not run.
   - F-74: guard in source; **not compiled or tested**.
   - F-75: designed; not run.
   - F-76: analysed. **MAX_SPENT_BYTES can reject mixed transactions that are valid under stock rules** (owner decision).
   - F-77: at most 133 BQS-320 inputs per block (derived).
   - F-78: applied.
7. **Context and cache architecture.** NODE-INTEGRATION-SPECIFICATION, CONTEXT-IDENTITY-ANALYSIS, SCRIPT-CACHE-SAFETY.
8. **Regtest-only guard.** Implemented in ParseArgs (chain must be REGTEST; requires -listen=0 and -connect=0). UNVERIFIED.
9. **Actual UTXO integration.** In source only, using CCoinsViewCache to fill txdata.m_spent_outputs. Not executed.
10. **Full node lifecycle.** NOT EXECUTED (steps 1–10).
11. **Negative transaction and block tests.** NOT EXECUTED at node level. Intended boundaries are documented.
12. **Reorganization and restart.** NOT EXECUTED.
13. **Historical regression (fresh binaries).**
    | Suite | Result |
    |---|---|
    | CP5 | SUMMARY pass=118 fail=0, vectors identical |
    | CP6 | SUMMARY pass=64 fail=0 |
    | CP6 fixtures | identical |
    | CP8A Rust | SUMMARY pass=24 fail=0, jobs identical |
    | CP8A Core harness | SUMMARY total=84 pass=84 |
    | CP6 Core harness | SUMMARY total=37 match=37 |
    | Shield | 36/36 |
14. **Resource and DoS findings.**
    - At most 133 PQ verifications per block, about 0.12 s single-core (derived and heuristic).
    - The MAX_SPENT_BYTES experimental restriction (above).
    - No network-wide DoS-safety claim.
15. **Shield preservation.** Source diff 0 lines; 36/36. F-59 to F-70 preserved for CP8C.
16. **Remaining blockers.** Build prerequisites (Boost ≥ 1.74, libevent) unavailable from the trusted repository in this environment. Everything Level 4 depends on them.
17. **Archive.** BQS-CP8B-source.tar.gz; SHA-256 in evidence/checkpoints/CP8B-ARCHIVE.sha256 and in the delivery message.
18. **Recommended CP8C scope.**
    - Provision dependencies first (a pre-provisioned image, or a verified offline package bundle from a trusted mirror), then repeat CP8B's Level 4 procedure unchanged.
    - Shield F-59 to F-70 as authorized.
19. **Owner decisions required.**
    - How to provision the build prerequisites.
    - Whether a further time budget is granted.
    - The MAX_SPENT_BYTES policy (F-76).
    - The CP8C scope.

Interpretation call: I did not fetch Boost or libevent from non-repository sources (GitHub, the Core depends mirrors), because the spec limits installs to trusted package repositories.
