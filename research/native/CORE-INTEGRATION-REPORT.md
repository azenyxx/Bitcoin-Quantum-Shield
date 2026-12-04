# Core integration report (Level 3)
- **Source:** Bitcoin Core v32.1 (f0de87f, signed tag). The original `src/script/interpreter.cpp` is untouched. `scripts/native_harness/patch_interpreter.py` writes a patched *copy* (diff: `interpreter-bqs-cp6.patch`, 21 lines): a global hook pointer, plus at the start of `VerifyWitnessProgram`: `if (witversion == 3 && !is_p2sh && hook) return hook(...) == 0 ? success : SCRIPT_ERR_UNKNOWN_ERROR`.
- **Selection:** the hook is null by default (stock semantics); the harness sets it per run (explicit experimental mode).
- **Data flow:**
  1. Core deserialises the transaction (`TX_WITH_WITNESS`) and `VerifyScript` runs with consensus flags.
  2. Core dispatches to `VerifyWitnessProgram`, then to the hook.
  3. The hook dynamic_casts the checker to `BqsChecker`, which carries the Core-parsed transaction, input index and spent outputs.
  4. It checks that the witness equals the transaction's witness for that input (rc −101) and that the program equals the spent script's program (rc −102).
  5. Core re-serialises the transaction canonically and passes it with the spent-output encoding to `bqs_ffi_verify_input`.
  6. Rust (catch_unwind, null/length checks, bounded parsing) runs real SLH-DSA verification and returns rc/detail.
- **Why Rust re-parses** Core's canonical bytes: it avoids duplicating BQSAM in C++. The parser is canonical (F-41) and differential-tested against Core on 9 cases, all agreeing: non-canonical CompactSize, truncation, trailing bytes, oversized length, superfluous witness, unknown flag, witness overflow, 2 valid.
- **Results (EXPERIMENTALLY VERIFIED, `cp6_core_raw.txt`):** 37/37 match.
  - 22 input-level and 6 transaction-level jobs: Core-experimental verdict = expected = Rust verdict, with exactly 1 hook call per v3 input.
  - Every invalid case is INVALID under the hook but **VALID under stock Core**, so Core's result depends on the PQ authorisation result.
  - Policy flag DISCOURAGE_UPGRADABLE_WITNESS_PROGRAM rejects all of them in stock mode.
- **Transaction level:** H320 2-native-input VALID; second input corrupted gives the tx INVALID while input 0 stays valid; mixed native + P2WSH(OP_1) VALID; mixed with a bad conventional input INVALID (Core-scope).
- **Limitations:**
  - spent outputs come from fixtures, not a UTXO set
  - CheckTransaction and the block layer are not run
  - single process; no node (L4)
