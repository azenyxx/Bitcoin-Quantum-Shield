# BQS-001 / CP6 — CHECKPOINT REPORT
**STATUS: PASS (combined: Level 3 + BQS-320-HIGH).** Scope: isolated harness; L4 (node) not done; transaction/block-level checks outside the verified scope. **No 128-bit system security is claimed as demonstrated.**

1. **Resources:** 5 tool calls after authorisation (+1 authorisation question); ~25 min; $0; no network, fork or real funds. Resource % not measurable.
2. **Baseline:** CP5 archive SHA-256 OK; 037fb13 clean; manifest 271/271.
3. **F-37–F-47:**

   | Finding | Resolution |
   |---|---|
   | F-37 | 320-bit profile; model table reproduced |
   | F-38 | 40-byte program |
   | F-39 | separate profiles, 128s forbidden in high |
   | F-40 | SIGNATURE-SECURITY-ANALYSIS |
   | F-41 | canonical parser + Core differential 9/9 |
   | F-42 | full-transaction tests (1-in, 2-native, mixed) |
   | F-43 | BQSAM v2 with a shared, cacheable context; v1 frozen; scaling measured |
   | F-44 | ACVP completeness guard + file SHA-256 pin + 4 negative cases |
   | F-45 | varied-message, invalid, malformed and multi-input benchmarks |
   | F-46 | dependency record (slh-dsa unaudited per its README; pre-release pin; no FIPS validation claim) |
   | F-47 | key-lifecycle requirements |

4. **Core integration [EXPERIMENTALLY VERIFIED]:** patched *copy* of the v32.1 interpreter (21-line patch) plus C ABI. **37/37 Core-harness checks match.** Every invalid authorisation is INVALID with the hook and **VALID on stock Core**, so the outcome depends on the PQ verifier.
5. **Levels:** L1 ✓, L2 ✓, **L3 ✓**, L4 ✗.
6. **BQS-320:** H320 = Trunc320(SHA-512) with length-prefixed tags; every commitment field 40 B; BQSAM v2 = 138 B.
7. **Security:**
   - Commitment Q(320, T) = 160/155/150/145/140 [DERIVED, conditional].
   - Signature layer ≈ 128 generic [HEURISTIC/UPSTREAM].
   - S1 system estimate ≈ 128, bounded by SLH-DSA. Not proven.
8. **Regression:** CP5 suite 118/118; CP5 vectors byte-identical; frozen v1 profile still validates the historical vectors.
9. **New tests:** suite6 **64/64** (run 1: 63/64). The run-1 failure was a test-specification defect: the Rust-scope expectation for a transaction whose *conventional* input is bad. Rust validates only native inputs; Core correctly rejected the transaction. Both runs are preserved.
10. **Parser:** canonical CompactSize (3 forms rejected), superfluous witness, unknown flag; Core differential 9/9 agree.
11. **Benchmarks:**

    | | BQS-320-HIGH | BQS-256-REF |
    |---|---|---|
    | Verify (median) | 0.734 ms | 0.793 ms |
    | Invalid signature | 0.718 ms (no early exit) | — |
    | Sign | 540 ms | — |

    Core-integrated ≈ 0.66–0.84 ms. Schnorr 0.045 ms. 320 spend 7,591 vB. Scaling linear per input. v1 message hashing grows quadratically; v2 cached is O(k).
12. **DoS:** about 24 ns/WU against Schnorr's ~196 ns/WU (HEURISTIC); one verification per input; **no network budget claimed**.
13. **Blockers:**
    - L4 node
    - UTXO-backed spent outputs
    - CheckTransaction/block checks
    - unaudited slh-dsa and pre-release pin
    - BIP-141/341/342/350/360 and FIPS 205 texts not re-fetched (recalled references marked UNVERIFIED)
    - signature-layer multi-key analysis unverified
    - multi-party trees out of scope (collisions ≈ 2^106.7)
14. **Archive:** BQS-CP6-source.tar.gz; SHA-256 in CP6-ARCHIVE.sha256.
15. **CP7 proposal:**
    - (a) L4: experimental regtest node build with the patched interpreter, the UTXO set and CheckTransaction.
    - (b) Pin the primary specification texts (FIPS 205, BIPs) and resolve the UNVERIFIED items.
    - (c) Signature-layer multi-key analysis.
    - (d) Or BQS Shield.
16. **Owner decision:** CP7 focus: (a)+(b) Native L4 qualification (recommended), or Shield.
