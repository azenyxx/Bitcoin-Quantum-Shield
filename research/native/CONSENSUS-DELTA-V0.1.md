# Consensus delta v0.1 (required for BQS Native; NOT authorised for any network)
1. New output type: witness version 3, 32-byte program = Merkle root (key-path-free). Today, unknown witness versions are **anyone-can-spend**.
2. Spend validation as in NATIVE-ARCHITECTURE §Spend rule. Fail-closed on unknown leaf versions and algorithms. This deliberately drops the Taproot-style upgrade-via-unknown semantics; new algorithms need a new rule.
3. **Witness items (F-33):** the signature item is consumed directly by the rule and never pushed on a script stack. It is therefore **exempt from MAX_SCRIPT_ELEMENT_SIZE (520 B)**, and its length must equal the algorithm's size exactly (7,856 or 29,792 B). Stack-element (1,000) limits do not apply because no script runs.
   - Rejected alternative: chunking into ≥ 58 items of ≤ 520 B. It would need in-script concatenation (no OP_CAT) and introduces parser ambiguity.
4. Per-input witness cap 33,000 B; control depth ≤ 32; exactly one PQ verification per input.
5. The verifier needs **all spent outputs** (amounts and scripts), as for the BIP-341 sighash.
6. Weight: standard witness discount. A 256s 1-in/1-out spend is 30,197 WU (< 400,000 standardness limit).
7. **DoS (HEURISTIC, isolated microbenchmark only):**
   - SLH-DSA verify time is data-independent: 0.67 ms per ~30.2 kWU ≈ 22 ns/WU (256s), and 0.29 ms per ~8.2 kWU ≈ 36 ns/WU (128s).
   - Schnorr (k256 pure Rust): 0.0425 ms per ~230 WU key-path input ≈ 185 ns/WU.
   - So weight-proportional budgeting appears sufficient; proposed conservative budget is one verification per input with the witness ≥ the signature length.
   - **No safe network-wide budget is claimed.**
