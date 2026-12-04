# Native Validation Architecture v0.3 (CP8A)

## Harness implementation (EXPERIMENTALLY VERIFIED)
```
UTXO map (emulated chainstate) --prevout lookup--> spent[]
CheckTransaction(tx) -> input existence / MoneyRange / in>=out (harness) -> PrecomputedTransactionData::Init(tx, spent)
  -> ONE TX_WITH_WITNESS serialization + ONE spent encoding -> bqs_ctx_create (ONE parse, ONE SHA-512 txctx) -> BqsCtxPtr (RAII)
  -> for each input (1..T threads): Bqs8Checker{TransactionSignatureChecker + BqsContextProvider(ctx, own wtxid, n)}
       -> VerifyScript(consensus flags) -> patched VerifyWitnessProgram: bare v3 -> bqs_ctx_verify_input (read-only)
  -> ctx destroyed when the owner leaves scope (after all verifications have joined)
```

## Node integration design (UNVERIFIED — L4 blocked)
1. In `CheckInputScripts`, after `txdata.Init(tx, std::move(spent_outputs))`, where the spent outputs come from `CCoinsViewCache`: build the context once from `txdata.m_spent_outputs`. Do this only in the experimental regtest-only build.
2. Store `std::shared_ptr<const BqsCtx>` alongside the `PrecomputedTransactionData` shared with the `CScriptCheck` objects. Each check constructs a `CachingTransactionSignatureChecker` subclass that implements `BqsContextProvider`.
3. Mempool, `ConnectBlock` and `TestBlockValidity` all reach `CheckInputScripts`, so one integration point covers them.
4. Script-execution cache entries are keyed by wtxid and flags in Core. The experimental rule must be part of the cache key (via a dedicated flag) so that stock-validated entries are never reused. This is OPEN.
5. Startup guard: the experimental binary aborts unless `-regtest` is set.

## Removed
The CP6 mutable function-pointer hook is not used by the CP8A path. CP6 artifacts are preserved and reproducible (37/37) for history only.
