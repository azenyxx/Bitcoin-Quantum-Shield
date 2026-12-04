# BQS Native architecture v0.1 (EXPERIMENTAL, ISOLATED HARNESS ONLY)
**Never fund these outputs.** The output type below is an unknown witness version on real nodes, which makes it anyone-can-spend.

## Programme structure
- **BQS Shield:** current-consensus defence (scanner, migration, PQB-vault option). Planned for CP6. No 128-bit claim.
- **BQS Native:** experimental native PQ authorisation (this document).

## Output: BQS-P2MR-X (key-path-free)
`scriptPubKey = OP_3 0x20 <root>`, with root = Merkle root of leaf hashes (tagged SHA-256):
- leaf = tagged("BQS/P2MR-X/leaf", ver ‖ compact(len) ‖ script)
- branch = tagged("BQS/P2MR-X/branch", sorted pair)

There is **no internal key and no key path**, so nothing exists for Shor to attack. Modelled on the BIP-360 P2MR idea (not activated; text not re-fetched in CP5).

## Spend rule (fail-closed)
1. Witness = exactly `[signature, leaf_script, control_block]`; scriptSig empty.
2. control_block = 0xb0 ‖ path (32·k bytes, k ≤ 32). Unknown leaf version ⇒ **reject**. There are no OP_SUCCESS / upgrade semantics.
3. Leaf hash folded along the path must equal the root.
4. Leaf script must match the strict template `0x01 <alg> <pk_len> <pk> OP_CHECKPQSIG_X(0xbb)`. Any other byte string is rejected.
5. alg ∈ {0x01 SLH-DSA-SHA2-128s, 0x02 SLH-DSA-SHA2-256s}; anything else is rejected. pk and signature lengths must be exact.
6. Message = BQSAM v1 (AUTHORIZATION-MESSAGE-V0.1), verified with FIPS 205 pure verification, context "BQS-NATIVE-X/v1".
7. Experimental mode is **disabled by default** and must be selected explicitly.

## Implementation levels (only 1–2 implemented)
| Level | Status |
|---|---|
| 1. Standalone cryptographic verification | **implemented + tested** (NIST ACVP) |
| 2. Integrated transaction-authorisation verification | **implemented + tested**: Rust verifier over real Bitcoin tx serialisation with spent outputs |
| 3. Modified Core interpreter execution | **not implemented** (the pinned Core v32.1 interpreter is untouched) |
| 4. Full experimental node consensus | not implemented |

Code: `crates/bqs-pqcrypto` (wrappers over RustCrypto slh-dsa 0.1.0) and `crates/bqs-native` (rule, message, suite, bench).
