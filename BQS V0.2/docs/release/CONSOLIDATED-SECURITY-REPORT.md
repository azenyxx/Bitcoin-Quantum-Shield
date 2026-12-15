# Consolidated Security Report (BQS V0.1 Research RC1)

This report supersedes earlier **claims**; earlier documents are preserved unchanged as history.

**Prohibited claims (none made here):** proven 128-bit BQS security; proven complete quantum resistance; production-ready wallet protection; native compatibility with unmodified Bitcoin; full-node qualification; FIPS module certification.

## 1. Current-consensus protection
- PQB baseline reproduced and consensus-verified (CP1–CP2).
- Restricted no-fork architecture search (CP3–CP4): **negative result** (no configuration reaches QSEC 128 within 201 ops; at most 0.8 bits above PQB within 100× owner work).
- The original no-fork 128-bit objective is **OPEN**.

## 2. Native cryptographic security
| Topic | Current position | Evidence |
|---|---|---|
| Parameters | SLH-DSA-SHA2-256s: n = 32, h = 64, d = 8, h′ = 8, a = 14, k = 22, w = 16, m = 47; pk 64 B; sig 29,792 B. Confirmed against implementation source, 56 ACVP sigVer vectors, and FIPS 205 (supervisor-verified Table 2) | CP5, CP8D-A-R1/R2 |
| Signature theorem | HK22 Thm 3 / 2024/910 Thm 4 mapped. ITSR and DSPR are conjectured. The isolated SM-UD term reaches ½ at 2^119.415 quantum queries (supervisor-verified). Quantum lifting of the formal proof is OPEN. **SIGNATURE term UNKNOWN** | SLH-DSA-THEOREM-MAPPING |
| Hash commitment (H320) | Idealized search 158.65 − ½·log2 T iterations at success ½. The fixed-target QROM bound (√10·q + 1)²/2^320 is published (CFHL, supervisor-verified, F-123). Transfer to hidden-input, multi-target and Merkle targets is **OPEN** (F-117/F-124) | H320-QROM-QUALIFICATION |
| Multi-user | Reduction-based multi-user guarantee not established in the retrieved literature (scoped wording, F-115). H320 is unkeyed, so multi-target search applies | MULTI-USER-SECURITY-V0.5, register v0.4 |
| Repeated signing / FORS | Certified numerics for a **conditional** covering bound: ≤ 2^-336.13063 at q = 2^16 and ≤ 2^-249.44242 at q = 2^64. Not SLH-DSA security levels | FORS-NUMERICAL-QUALIFICATION-V0.2, v6 |
| Exposure stages | A1 (pre-disclosure): SLH-DSA unforgeability not needed in the primary game; commitment layer OPEN. A2–A4: NOT ESTABLISHED | A1-*, NATIVE320-EXPOSURE-STAGE-SECURITY |
| Entropy | Joint H∞(SK.seed, PK.seed) requirement ≥ 258.7 + log2 T_c (idealized; illustrative, F-125). A single 256-bit master seed is below requirements. No production RNG exists | KEY-ENTROPY-ANALYSIS-V0.1 |
| Composition | Adv_A1 ≤ OPEN + KEY + LEAK + OTHER: INCOMPLETE. System composition: INCOMPLETE | A1-COMPOSITION-SECURITY, BQS-COMPOSITION-SECURITY-V0.3 |
| Metrics | QSEC-50 primary. Nominal, Grover iterations, oracle calls and reversible evaluations reported separately. Seed-search iterations are not hash-oracle queries (F-126). Exact (q+1) bounds are distinguished from logarithmic approximations (F-127) | QSEC-METRICS-V0.9 |
| QRES | NOT ESTABLISHED (no gate/depth/QRAM model) | — |

**Verdict: QSEC128-NOT-ESTABLISHED.**

## 3. Implementation security
- **Rust validation [IMPL]:** strict witness shape, length and depth checks; one verification per input; L1–L2 suites (CP5 118, CP6 64, CP8A 24, CP8B 10), all re-executed in CP8E.
- **FFI boundaries [SIM]:** read-only context handles shared across threads (CP8A C04); no node use.
- **Transaction binding:** BQSAM v2 injective on the canonical bound-field projection (F-95). Witnesses and scriptSigs are excluded by design. No chain domain (F-96/F-104).
- **Shared context [IMPL]:** O(k) hashing with v2 caching.
- **Core interpreter integration [SIM, L3]:** patched copy only.
- **Uncompiled full-node changes [PROP]:** the CP8B node-path code was never compiled.
- **Open obligations:**
  - cache isolation (script/sig caches must key on BQS context);
  - regtest startup guard (refuse non-regtest chains);
  - network-wide resource limits (only heuristic per-WU figures);
  - all L4 gates (LEVEL4-RECOVERY-HANDOFF).

## 4. Shield security
- **Supported scripts:** P2PK, P2PKH, P2WPKH, P2SH, P2WSH (known scripts), P2TR (key path), bare multisig.
- **Evidence:** exposure claims are only as complete as the supplied evidence; "not observed" is not proof.
- **Migration safety:** consensus and relay-policy checks (F-83/F-84); value conservation; witnessScript gate (c03); non-vacuous property test (c12).
- **Privacy:** free-form text hashed (F-87); public metadata echoed by design.
- **Scope:** synthetic inputs only; no signing, broadcast or networking.
- **Regression:** 57 tests (36 historical-equivalent, 15 CP8C, 6 CP8D-B), re-executed in CP8E. These overlap by design and are not 57 unique properties.
