# Shared Transaction-Authorization Context — Specification (CP8A)

Implementation: crates/bqs-native/src/ctx.rs (`TxAuthContext`). Experimental; regtest-style research only.

## 1. Contents (immutable after construction)
| Field | Definition |
|---|---|
| tx | `parse_tx(raw)`: canonical parse of the exact bytes Core serialized with `TX_WITH_WITNESS` |
| spent | `parse_spent(spent_bytes)`. Count must equal the number of inputs; otherwise creation fails (CountMismatch, rc −5) |
| mode | 1 = BQS320Only (experimental consensus mode); 2 = Research256And320 (historical reference profile, regression only). Any other value is rejected (rc −6) |
| txctx320 | `txctx_hash_320(tx, spent)`. This is the unchanged CP6 SHA-512 commitment (tag `BQS-320/txctx/v1`). It is computed once, and only if some spent output is BQS-320-HIGH |
| wtxid | SHA256d(raw tx bytes), equal to Core's `GetWitnessHash()` |
| binding | SHA-256(len‖`BQS-CTX-BIND/v1`‖mode‖wtxid‖SHA-256(spent_bytes)). This is a diagnostic identity, not used for authorization |

## 2. Authorization message
- BQSAM v2 bytes are unchanged: `auth_message_320_with_ctx(txctx320, idx, leaf_hash, alg)`, 138 bytes.
- B01 checks cached against uncached bytes for each input.
- CP6 fixtures, including signed BQSAM v2 bytes, regenerate byte-identically.
- CP5 vectors are byte-identical.

## 3. Binding and staleness rules
- **Exact transaction:** the caller passes the wtxid of the transaction it is validating. Any mismatch is rejected (ContextMismatch, rc −8). Tests: B07, B07-core.
- **Spent outputs:** a context built from any other spent set yields a different SHA-512 commitment, so the signature fails. Tests: B04a/b, B04-core.
- **Profile and domain:** BQSAM v2 domain `bqs-native-x/320-high`, ctx `BQS-NATIVE-X/320-HIGH/v1`, and leaf version 0xb3, all unchanged. BQS-256-REFERENCE outputs are rejected in mode 1 (ProfileNotPermitted, 104). Cross-profile replay cases from CP6 give identical verdicts (B06c).
- **Isolation:** each context owns its own copy, and there is no shared mutable state (B08, C04).

## 4. Per-input verification
`verify_input(expected_wtxid, idx)` checks, in this order:
1. magic
2. wtxid
3. index
4. spent[idx] is OP_3 with a 40-byte program
5. `verify_input_320_core(…, Some(txctx320))`, which applies the same checks in the same order as CP6:
   - empty scriptSig
   - witness ≤ 33,000 B
   - 3 witness items
   - control block
   - leaf version 0xb3
   - depth ≤ 32
   - 320-bit commitment
   - SLH-DSA-SHA2-256s only
   - signature length
   - verification

## 5. Error codes
- Codes 1–19 are NativeError codes, unchanged from CP6.
- 101 count mismatch
- 102 bad mode
- 103 context mismatch
- 104 profile not permitted
- 105 input index
- 106 bad magic
- 107 bounds
