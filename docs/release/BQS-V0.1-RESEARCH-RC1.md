# BQS V0.1 RESEARCH RC1

> **RESEARCH RELEASE CANDIDATE — NOT A PRODUCTION RELEASE — NOT A QUALIFIED FULL-NODE RELEASE.**
>
> - Experimental witness-v3 outputs must **never** be funded on any stock Bitcoin network (mainnet, testnet, signet).
> - **Stock nodes do not enforce BQS authorization.** To an unmodified node, a v3 witness program is an unencumbered future-version output.
> - No production addresses or real-fund workflows are provided or authorized.

| Component | Classification |
|---|---|
| Native L1 | standalone cryptographic implementation (Rust; SLH-DSA via RustCrypto slh-dsa 0.1.0, unaudited) |
| Native L2 | experimental transaction authorization (BQSAM v2, H320 commitments, witness v3 rules) |
| Native L3 | isolated Core interpreter integration (patched **copy** of the Bitcoin Core v32.1 interpreter in a C++ harness) |
| Native L4 | **BLOCKED / NOT QUALIFIED** (no experimental node was ever built or run; CP8B-R1 deferred) |
| Shield V0.3.1 | offline research prototype on synthetic fixtures |
| System QSEC | **QSEC128-NOT-ESTABLISHED** |
| A1 commitment security | **OPEN** for honest BQS targets |
| A1 entropy model | conditional research specification only |
| A2–A4 security | **NOT ESTABLISHED** |
| Original no-fork QSEC128 objective | **OPEN** |
| Production readiness | **NOT ESTABLISHED** |

**Frozen architecture.**
- Primary profile: BQS-320-HIGH (SLH-DSA-SHA2-256s, a standardized NIST FIPS 205 algorithm and not a BQS invention; H320 = Trunc320(SHA-512); BQSAM v2).
- Secondary product: BQS Shield V0.3.1.
- Historical comparator: BQS-256-REFERENCE.
- Deferred: alternative and composite signatures; wider non-standard parameters (outside the current implementation requirements); adversarial multi-party trees (outside the v0.1 model); CP8B-R1.

**Baseline identity.** Built from CP8D-A-R3 (archive 5d55c15b…c5a0, commit ae86f27) plus the CP8E release documentation and packaging utilities. No protocol-semantic change.

**Contents.**
- MASTER-ARCHITECTURE-V0.1, CONSOLIDATED-SECURITY-REPORT, CONSOLIDATED-BENCHMARKS, RESEARCH-LIMITATIONS, REPRODUCIBILITY-GUIDE, RESEARCH-CHANGELOG, DEPENDENCY-INVENTORY, BQS-WHITEPAPER-V0.1-DRAFT, LEVEL4-RECOVERY-HANDOFF.
- docs/audit/: CP9 handoff, unified findings register, evidence index.

**Blockers for any broader release:** Native L4 actual-node qualification; independent audit; resolution or explicit acceptance of material open findings; accurate final release claims. **This RC does not authorize public release or use with real funds.**
