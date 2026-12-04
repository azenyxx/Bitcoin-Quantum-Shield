# FFI Safety Analysis — Context-Handle ABI (CP8A)

Header: scripts/native_harness/bqs_native_ctx.h. Rust: crates/bqs-native/src/ctx.rs.

| Function | Contract | Return codes |
|---|---|---|
| `bqs_ctx_create(tx,len,spent,len,mode,out,detail)` | `out` non-null. `tx` and `spent` non-null and readable for their lengths. 0 < tx_len ≤ 4,000,000. spent_len ≤ 16,000,000 | 0 ok (*out = handle) · −1 null · −2 bounds · −3 parse · −5 count mismatch · −6 bad mode · −9 panic. On any failure *out = NULL and nothing leaks (C05) |
| `bqs_ctx_verify_input(ctx,wtxid32,n,detail)` | `ctx` is live (created and not yet destroyed); `wtxid32` points to 32 readable bytes | 0 valid · 1 invalid (detail = code) · −1 null · −7 bad magic · −8 stale/mismatch · −9 panic |
| `bqs_ctx_destroy(ctx)` | Called exactly once per handle, after all verifications that use it have finished. NULL is a no-op | — |
| `bqs_counters_snapshot/reset` | Statistics only. Never consulted for authorization | — |

## Ownership and lifetime
- `Box::into_raw` on create and `Box::from_raw` on destroy.
- The C++ side owns the handle through `BqsCtxPtr`, a `unique_ptr` with a deleter, created per transaction.
- The checkers hold non-owning `const BqsCtx*` and are scoped inside the owner's lifetime (harness `Validate`).
- In a node, the owner must outlive every `CScriptCheck`. The intended design (UNVERIFIED) is a `shared_ptr<const>` held by the check objects.

## Thread safety
- `TxAuthContext` has no interior mutability and is `Sync`. Verification takes `&self`.
- Counters are relaxed atomics and never affect verdicts.
- Tested: 8 Rust threads and 4 FFI threads on one handle; Core harness with 1, 2 and k threads; 3 repetitions each; identical verdict vectors (C03, C04, C03-core).

## Panic containment and determinism
- Every entry point is wrapped in `catch_unwind`, mapping to −9.
- Error results are pure functions of the input bytes.

## Limits (not claims)
- Null and length checks cannot detect dangling, misaligned or short buffers. Those remain caller obligations.
- `CTX_MAGIC` is a best-effort tripwire. Use after destroy and double destroy are **undefined behaviour**.
- Allocation is bounded by the tx/spent length limits, about 3× the input size in the worst case (parse copies). Node-level allocation qualification is OPEN (F-53).
