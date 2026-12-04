# Context Identity Analysis (F-71, F-72)

## F-71: complete identity
`verify_input_bound(wtxid, mode, idx, spent_value, spent_spk)` (Rust, `ctx.rs`) and its C ABI `bqs_ctx_verify_input_v2` compare every item supplied from Core's own immutable data with the context:

| Identity element | How it is bound | Test (Rust, fresh binary) |
|---|---|---|
| Transaction | wtxid equality (covers all inputs, outputs and witnesses) | F71-06 |
| Consensus mode | exact equality with the context mode (fixed at 1 in the node) | F71-02, F71-08 |
| Input index | bounds check, plus the spent-output equality below | F71-07 |
| Spent output of this input | exact value and scriptPubKey equality | F71-03/04/05 |
| Spent outputs of other inputs | SHA-512 txctx commitment computed once at creation from the same `m_spent_outputs` | CP8A B04 |

- There is no per-input whole-context hashing: counters show parse=1, txctx=1, sigv=k (F71-09).
- BQSAM v2 signed bytes are unchanged. CP6 fixtures and CP8A jobs regenerate byte-identically.

## F-72: correspondence proof obligations
| Obligation | Status |
|---|---|
| O1: `program` checked by Core equals the bare-v3 program of `txdata.m_spent_outputs[n]` | **explicit check in the hook** (compile-verified) |
| O2: Rust verifies the same `n` and the same spent output | explicit (O1 plus F-71 spent equality) |
| O3: Rust's transaction equals `txTo` | explicit (wtxid) |
| O4: the `witness` argument equals `txTo->vin[n].scriptWitness` | **structural**: pinned `CScriptCheck::operator()` passes `&ptxTo->vin[nIn].scriptWitness` to `VerifyScript`, which forwards it unchanged. With O3, Rust verifies `txTo->vin[n].scriptWitness` (STATIC SOURCE REVIEW). A future refactor that decouples these breaks O4, so it must stay in the review checklist |
| O5: the context is not reused across transactions | explicit (O3) and structural (context stored per txdata) |

Wrong input association is rejected in F72-01 (Rust). Node-level mismatch tests were NOT EXECUTED. No authorization vulnerability has been demonstrated or reproduced.
