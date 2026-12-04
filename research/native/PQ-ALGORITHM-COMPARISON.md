# PQ algorithm comparison (CP5)
| Scheme | Status | pk / sig (B) | Keygen / sign / verify (median, this host) | 1-in/1-out vsize | Notes |
|---|---|---|---|---|---|
| SLH-DSA-SHA2-128s (FIPS 205) | NIST standard; executed | 32 / 7,856 | 29.5 ms / 262 ms / 0.294 ms | 2,058 vB | NIST Cat 1 (≠ QSEC; ≈ 64 Grover-bit generic estimate) |
| **SLH-DSA-SHA2-256s** (primary) | NIST standard; executed | 64 / 29,792 | 37.9 ms / 595 ms (p95 739) / 0.666 ms (p95 0.797) | 7,550 vB | NIST Cat 5; stateless; up to 2^64 signatures per key (FIPS 205 bound [UPSTREAM CLAIM]) |
| BIP-340 Schnorr (baseline) | Bitcoin consensus | 32 / 64 | — / — / 0.0425 ms (k256) | ~111 vB | Shor-breakable |
| Fireblocks PQB | current consensus | — | ~2^47 GPU tests (~$3 est) | 1,508 vB (UPSTREAM) | ≈ 64 Grover bits; one witness ever |
| ML-DSA (FIPS 204) | NIST standard | — | **not executed** (optional, out of budget) | — | lattice assumption; sizes not re-checked |
| SHRINCS / WOTS+ | research / one-time | — | **not executed** | — | stateful or one-time. Over a transaction this needs the message on stack ⇒ introspection (F-32). Primary sources not pinned in CP5 [UNVERIFIED] |

**Implementation:** RustCrypto `slh-dsa` 0.1.0 (pinned in Cargo.lock, with `signature` pinned to 2.3.0-pre.4, the version the crate declares; 2.3.0-pre.7 fails to compile). Validated against **NIST ACVP-Server @ c719d09** SLH-DSA sigVer vectors: 56/56 pass across 4 groups. Not independently audited.
