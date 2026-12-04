# BQS Native — Pending Remediation Register v0.4 (CP8C, register only)

v0.1 to v0.3 are preserved unchanged.
- The Native source was not modified in CP8C (0-line diff vs afcd102).
- **CP8B remains BLOCKED:** the node was not built, chainstate validation and node cache qualification were not executed, and the regtest guard was not compiled or tested.
- F-71 was tested at Rust/FFI scope only. F-54 is OPEN. No 128-bit system-security claim is made.

| ID | Finding | Status |
|---|---|---|
| F-48 to F-56, F-71 to F-78 | as in register v0.3 | unchanged |
| F-79 | `BqsEncodeSpent` builds the full C++ spent-output buffer before MAX_SPENT_BYTES is enforced in Rust | PENDING (CP8B-R1): checked size accounting and a deterministic pre-allocation bound |
| F-80 | The optional `eprintln` diagnostic in `bqs_ctx_verify_input_v2` runs outside `catch_unwind` (a stderr write failure can panic across the FFI boundary) | PENDING (CP8B-R1): remove diagnostics from the consensus path |
| F-81 | The verifier checks wtxid, mode, index and the current spent output; other spent outputs are bound structurally (context creation and ownership) | PENDING (CP8B-R1): establish and test on the actual node |
| F-82 | The startup guard is not compiled or tested | PENDING (CP8B-R1): actual network isolation, outbound prevention and negative startup tests before node qualification |

## Owner resource-policy decision (recorded, not implemented)
- `MAX_SPENT_BYTES = 16_000_000` is kept as an explicit **experimental restriction**. It is not a stock Bitcoin consensus limit, and is pending mathematical and resource qualification.
- Future implementation must check it before the C++ allocation and again at the Rust boundary.
- It must never apply to transactions without covered Native inputs.
