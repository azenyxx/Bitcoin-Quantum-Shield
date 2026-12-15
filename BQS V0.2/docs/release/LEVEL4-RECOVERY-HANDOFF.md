# Level 4 Deferred Recovery Handoff (CP8B-R1 preserved; no build authorized in CP8E)

**Status: BLOCKED / NOT QUALIFIED.** Written code ≠ compiled ≠ executed. Nothing at L4 has been compiled or executed.

| Item | Value | Evidence class |
|---|---|---|
| Pinned Core revision | Bitcoin Core v32.1, f0de87f040621468b956f01f526a43a010310501 (signed tag); isolated copy at /home/claude/btc/l4src (outside the repository; upstream tree clean) | recorded (CP8B) |
| Patch locations | `scripts/native_harness/interpreter-bqs-cp6.patch`, `interpreter-bqs-cp8a.patch`, `patch_interpreter*.py`, `bqs_native_ctx.h`, harness `.cpp` and `build*.sh`; CP8B node-path changes and `configure_cmd.txt` in evidence/checkpoints/cp8b/ | source in repository |
| CP8B evidence files | apt_install_attempt1_TIMEOUT.log apt_install_attempt2.log build_pass1_NOT_STARTED_no_makefile.log cargo_build_final.log cmake_options.txt compilecheck_bitcoind.log compilecheck_init.log compilecheck_interpreter_attempt1_FAILED.log compilecheck_interpreter_attempt2.log compilecheck_validation.log configure_attempt1_boost_missing.log configure_cmd.txt cp8a_harness_rebuild.log cp8b_rust_suite_run1_raw.txt dep_versions.txt fresh_binaries.txt patch_hash.txt reg_cp5.txt reg_cp6.txt reg_cp6_core.txt  | historical |
| Existing compile evidence | L3 isolated harness (patched interpreter copy) compiled and ran in CP6/CP8A. **The node binary was never built** | historical |
| Known build failure | node dependencies could not be provisioned (package installation blocked in the environment); see the excerpts below | historical |
| Remaining uncompiled code | CP8B node-path integration (validation hook, context lifetime, cache keys, regtest guard) | written only |

CP8B report excerpts (verbatim):
> **STATUS: BLOCKED.** Level 4 is unqualified: the experimental node could not be built because Boost and libevent could not be installed from the trusted repository. No production-readiness and no 128-bit system-security 
>    - Two apt attempts consumed about 1,000 s (bounded timeouts). No background process remains; no node was started.
> 3. **Build environment and dependencies.** g++ 13.3.0, ld 2.42, cmake 3.28.3, rust 1.97.0. libevent-dev and libboost-dev were NOT installed (apt rc=124 twice). See LEVEL4-BUILD-REPORT.md.
>    - Configure failed on Boost; the build never started.
>    - validation.cpp, bitcoind.cpp and init.cpp could not be compiled here.
>    - F-73: rule identity added to the cache key; not run.
>    - F-74: guard in source; **not compiled or tested**.
> 7. **Context and cache architecture.** NODE-INTEGRATION-SPECIFICATION, CONTEXT-IDENTITY-ANALYSIS, SCRIPT-CACHE-SAFETY.
> 8. **Regtest-only guard.** Implemented in ParseArgs (chain must be REGTEST; requires -listen=0 and -connect=0). UNVERIFIED.
> 9. **Actual UTXO integration.** In source only, using CCoinsViewCache to fill txdata.m_spent_outputs. Not executed.
> 16. **Remaining blockers.** Build prerequisites (Boost ≥ 1.74, libevent) unavailable from the trusted repository in this environment. Everything Level 4 depends on them.
> Interpretation call: I did not fetch Boost or libevent from non-repository sources (GitHub, the Core depends mirrors), because the spec limits installs to trusted package repositories.

## Required L4 acceptance gates (future)
1. **Build.** Reproducible build of the pinned tree plus patches with recorded dependency versions. No stale binaries.
2. **FFI integration.** One shared immutable context per transaction; destroyed after validation; no cross-transaction reuse; thread-safety under parallel script checks.
3. **Cache isolation.** Script-execution and signature caches must not accept BQS v3 inputs validated under a different context or rules (key the cache entries on the BQS context and flags).
4. **Regtest isolation.** The node refuses to start with BQS rules on mainnet, testnet, testnet4, signet, unknown chains, or regtest without `-listen=0 -connect=0` (CP8B guard plan).
5. **Actual UTXO and block acceptance tests.** Valid and invalid v3 spends in mempool and blocks; mixed conventional and native inputs; witness-cap and depth limits; budget enforcement.
6. **Reorg and restart.** Disconnect and reconnect blocks containing v3 spends; restart with the BQS context; cache coherence after restart.
7. **Differential.** The Rust L2 verdicts for the CP6/CP8A job files equal the node verdicts byte for byte.

A future audit can review this source; it **cannot certify unexecuted node behaviour**.
