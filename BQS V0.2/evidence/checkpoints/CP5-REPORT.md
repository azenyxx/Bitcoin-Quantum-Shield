# BQS-001 / CP5 — CHECKPOINT REPORT
**STATUS: PARTIAL.** Levels 1–2 are implemented and pass. Level 3 (modified copy of the Core interpreter) is not implemented. Interpretation call: §10 asks for the harness to use a Core-interpreter copy/adapter.

1. **Resources:** 7 tool calls after authorisation (plus 1 authorisation question before it); ~30 min; $0; no subagents, no network deployment, no real funds. Resource % not measurable.
2. **Baseline:** CP4 archive SHA-256 OK; c91b1d0 clean; manifest 242/242.
3. **F-29–F-35:** corrected in NATIVE-SECURITY-ANALYSIS and MULTI-TARGET-ANALYSIS. F-35 reconciled: 44.94 = level, 19 = loss.
4. **Crypto:** RustCrypto slh-dsa 0.1.0 (FIPS 205), signature 2.3.0-pre.4 pinned. **NIST ACVP sigVer 56/56** [EXPERIMENTALLY VERIFIED].
5. **Architecture:** BQS-P2MR-X key-path-free output, strict leaf, fail-closed, disabled by default.
6. **Message:** BQSAM v1, direct FIPS 205 signing with context.
7. **Source:** crates/bqs-pqcrypto, crates/bqs-native (lib + suite/bench binary). No hand-written primitives, no mocks.
8. **Crypto tests:** C1–C12 ×2 parameter sets PASS.
9. **Binding/policy/resource tests:** **118/118 PASS overall.** Includes 17 binding mutations, cross-input replay, domain/context/alg substitution, leaf/path, missing/empty/extra witness, unknown alg/version, non-minimal leaf, OP_1-ending leaf, non-empty scriptSig, size/depth/parse bounds, and disabled-by-default. No test relies on ECDSA failure.
10. **Measurements:**

    | | 256s | 128s |
    |---|---|---|
    | Keygen (median) | 37.9 ms | 29.5 ms |
    | Sign (median / p95) | 595 / 739 ms | 262 ms |
    | Verify (median / p95) | 0.666 / 0.797 ms (1,502/s) | 0.294 ms |
    | Spend size | 30,197 WU / 7,550 vB | 2,058 vB |

    Schnorr verify (k256) 0.0425 ms. VmHWM 2.8 MB.
11. **vs PQB:**

    | | 256s | PQB |
    |---|---|---|
    | Size | 5.0× larger | 1,508 vB |
    | Owner compute | ≈ $0 (0.6 s CPU) | ~$3 GPU |
    | Fee at 10 sat/vB | 75,500 sat | 15,080 sat |
    | QSEC estimate | ≈ 128 (S1) | ≈ 64 |
    | Repeated signing | yes | no (one witness) |

    **Requires a consensus change; PQB does not.**
12. **QSEC/QRES:**
    - S1 ≈ 128 (estimate, not a proof).
    - **S4 = 123 / 118 / 113 at T = 2^10 / 2^20 / 2^30** ⇒ population-scale 128 is not met with 256-bit commitments.
    - QRES symbolic.
13. **Consensus changes:** CONSENSUS-DELTA-V0.1 (new witness version, rule, 520-B exemption for the signature item, budgets, spent-outputs requirement).
14. **Shield plan:** docs/BQS-SHIELD-IMPLEMENTATION-PLAN.md.
15. **Blockers:**
    - Level 3/4 not implemented.
    - BIP-346/347/360/361 and SHRINCS texts not fetched or pinned.
    - ML-DSA not executed.
    - slh-dsa 0.1.0 is unaudited, and its pre-release signature pin is fragile.
    - Multi-target commitment gap.
    - No network-wide DoS budget.
16. **Archive:** BQS-CP5-source.tar.gz; SHA-256 in CP5-ARCHIVE.sha256.
17. **CP6 proposal:**
    - (a) Level 3: a CHECKPQSIG adapter in a *copy* of the Core v32.1 interpreter via the Rust staticlib, with the same suite.
    - (b) A wider-commitment variant for S4.
    - (c) Pin BIP texts and FIPS 205 constants; ML-DSA comparator.
    - (d) Or BQS Shield.
18. **Owner decision:** choose the CP6 focus: **(a)+(b) Native qualification** (recommended) or **Shield**.
