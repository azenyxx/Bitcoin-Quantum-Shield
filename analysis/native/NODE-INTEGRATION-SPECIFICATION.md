# Node Integration Specification (CP8B) — implemented in source, NOT built

Evidence class:
- STATIC SOURCE REVIEW of the pinned v32.1 sources.
- interpreter.h/.cpp: COMPILE-VERIFIED.
- Everything else: UNVERIFIED (no node build).

| # | Pinned location | Change | Purpose |
|---|---|---|---|
| 1 | `src/script/bqs_native.h` (new) | C ABI declarations; `BQS_NODE_MODE = 1`; `BQS_RULE_ID = "BQS-001/CP8B/BQS-320-HIGH-ONLY/v1"` | fixed compile-time rule identity |
| 2 | `script/interpreter.h`, `PrecomputedTransactionData` | `std::shared_ptr<const BqsCtx> m_bqs_ctx` | context lives exactly as long as the txdata that every queued `CScriptCheck` references |
| 3 | `BaseSignatureChecker` | `BqsTxData()`, `BqsInputIndex()`, `BqsWtxid()`. Defaults return nothing, so covered v3 fails closed | read-only identity of the input being checked; no new state |
| 4 | `GenericTransactionSignatureChecker<T>` | overrides return its own `txdata`, `nIn` and, for `T = CTransaction`, `txTo->GetWitnessHash()` | `CachingTransactionSignatureChecker` (used by `CScriptCheck::operator()`) inherits these |
| 5 | `VerifyWitnessProgram` (interpreter.cpp) | bare v3 → explicit checks, then `bqs_ctx_verify_input_v2(ctx, wtxid, BQS_NODE_MODE, n, spent_value, spent_spk)`. Any failure → SCRIPT_ERR_UNKNOWN_ERROR | F-72 correspondence; no fallback |
| 6 | `CheckInputScripts` (validation.cpp), after `txdata.Init(tx, spent_outputs)` and before the CScriptCheck loop | if `!txdata.m_bqs_ctx` and some chainstate prevout is bare v3: one `TX_WITH_WITNESS` serialization, one `bqs_ctx_create` (mode 1). Failure → `TX_CONSENSUS "bqs-context-create-failed"` | F-48, F-49, F-51, F-76 |
| 7 | same function, script-execution cache key | `hasher.Write(BQS_RULE_ID)` before wtxid and flags | F-73 |
| 8 | `ParseArgs` (bitcoind.cpp), after `common::InitConfig` | refuse any chain except REGTEST and unsupported chain names; require `-listen=0` and `-connect=0` | F-74: before AppInit, so before network, datadir lock and chainstate |
| 9 | `Shutdown` (init.cpp) | log Rust and Core BQS counters | statistics only |

## Prevout provenance (F-51)
- In the pinned `CheckInputScripts`, `spent_outputs` are read from `inputs` (a `CCoinsViewCache`) when `!txdata.m_spent_outputs_ready`. That is the chainstate view used by mempool acceptance and by `ConnectBlock`.
- The context is created from `txdata.m_spent_outputs` only. No RPC or fixture data is involved.

## Lifetime and threads (F-50)
- The context is created on the validation thread before checks are queued.
- It is owned by `txdata` (a `shared_ptr` to const), and is read concurrently by check-queue workers through `&self`.
- It is released when `txdata` is destroyed, which happens after `ConnectBlock`'s queue completes or after mempool acceptance returns.
- There is no global mutable state; statistics counters are atomics and never consulted.

## Intentionally retained stock behaviour
- P2SH-wrapped v3 is unchanged: anyone-can-spend under consensus, and discouraged by policy. It is NOT BQS-protected.
- All non-v3 scripts are unchanged.
- The context is prepared only when a bare-v3 prevout is present.
