# Signature-layer security (F-40) — SLH-DSA-SHA2-256s
| Aspect | Status |
|---|---|
| Single-key EUF-CMA | FIPS 205 targets NIST Category 5. The SPHINCS+ security argument rests on PRF / tweakable-hash properties (Bernstein et al., CCS 2019; later tight-proof work by Hülsing & Kudinov). These are recalled references, **not re-fetched in CP6** [UNVERIFIED]. Generic quantum forgery estimate ≈ 2^128 (n = 256-bit hash outputs) [HEURISTIC] |
| Multi-key / multi-target | per-key PK.seed and address (ADRS) domain separation are designed to block cross-key target pooling [UPSTREAM CLAIM]. BQS conservatively assumes possible −½·log2(#keys) degradation [HEURISTIC] |
| Adaptive chosen-message | covered by the EUF-CMA claim. BQS messages are owner-constructed (BQSAM) |
| Repeated exposure / number of signatures | stateless; parameter sets are designed for up to 2^64 signatures per key [UPSTREAM CLAIM]. Repeated or replacement signing is safe within that bound (unlike PQB's one-witness rule) |
| Hash instantiation | for categories 3 and 5, FIPS 205's SHA2 sets use SHA-512 for several functions and SHA-256 for F (recalled; re-check against FIPS 205 §11) [UNVERIFIED] |
| Classical vs quantum | classical ≈ 2^256 generic; quantum ≈ 2^128 Grover-type generic. **Category 5 ≠ proven QSEC ≥ 128.** No QROM-tight bound is claimed |

**Implementation (F-46):**
- RustCrypto slh-dsa 0.1.0, whose README states it "has never been independently audited".
- `signature` pinned to pre-release 2.3.0-pre.4 (pre.7 fails to build).
- Passing ACVP vectors ≠ CAVP/FIPS 140 validation; no validation claim.
- Benchmark-only dependency k256 0.14. sha2 0.11.3.
- All pins in Cargo.lock; no upgrades made.

**System QSEC (S1, single UTXO, 320 profile):** min(signature ≈ 128 [HEURISTIC], commitment 160) ≈ **128 as an attack-cost estimate**, bounded by the signature layer. Not demonstrated or proven. Multi-UTXO: the commitment layer stays ≥ 140 up to T = 2^40; the signature layer's multi-key behaviour decides.
