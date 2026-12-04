# Authorization message BQSAM v1 (consensus-computed; complete-binding mode only)
Serialised in this order; integers are little-endian; every variable field is length-prefixed, so parsing is unambiguous:

| Field | Encoding |
|---|---|
| magic | "BQSAM" (5) |
| version | 0x01 |
| domain | len(1) ‖ "bqs-native-x/synthetic-regtest" |
| alg_id | 1 byte |
| bind_mode | 0x00 = ALL (only mode) |
| tx.version | i32 |
| tx.locktime | u32 |
| n_inputs | u32 |
| per input | prev_txid(32) ‖ prev_vout(u32) ‖ **prevout amount**(u64) ‖ **prevout script** (u32 len ‖ bytes) ‖ sequence(u32) |
| n_outputs | u32 |
| per output | amount(u64) ‖ script (u32 len ‖ bytes) |
| input_index | u32 |
| leaf_hash | 32 (the executed policy commitment) |

- **No circularity:** witnesses are excluded.
- **Malleability:** scriptSig must be empty on native inputs.
- **Network separation:** the domain string; a real deployment would use a per-network value.
- **Protocol separation:** the FIPS 205 context string "BQS-NATIVE-X/v1".

**Measured binding** (EXPERIMENTALLY VERIFIED, both parameter sets): recipient, amount, own outpoint txid and vout, prevout amount, other inputs' prevout scripts, locktime, both sequences, added/removed/reordered outputs, version and other outpoints are all rejected by the PQ signature. Own prevout script is rejected by the commitment (B15), and is also signature-bound at message level (B16). Cross-input replay, wrong context, empty context, altered domain, algorithm-id substitution, raw-tx-as-message, wrong leaf and tampered path are all rejected.

## Digest options compared
1. **Existing 256-bit sighash digest, then sign:** inherits a 256-bit digest. If a third party can influence the message (multi-party), quantum collision search (BHT ≈ 2^85) applies [MATHEMATICALLY DERIVED, generic]. Rejected.
2. **Wider domain-separated digest (e.g. SHA-512):** collision resistance ≈ 2^170 (BHT). Adds a layer and a choice of hash.
3. **Direct signing of the canonical message (chosen).** SLH-DSA hashes internally with per-signature randomiser R and PK.seed. For the -256s set H_msg uses SHA-512 (FIPS 205; details not re-checked in CP5 [UNVERIFIED]).

A strong signature cannot compensate for a weak message. Here the message carries the complete transaction semantics. SHA-512 use does **not** by itself give 128-bit security for the whole transaction (see NATIVE-SECURITY-ANALYSIS).
