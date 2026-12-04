# Experimental Consensus Delta v0.3 (CP8A)

**Research only.** Nothing here reserves or activates witness version 3 in Bitcoin. On real nodes witness v3 is unassigned and anyone-can-spend. No deposit addresses are generated.

## 1. Selection
- The rule is chosen at compile time through an isolated experimental build of a copied `interpreter.cpp` (`scripts/native_harness/patch_interpreter_cp8a.py`, `interpreter-bqs-cp8a.patch`). The upstream source is untouched.
- There is no runtime toggle and no global state.
- A node build must additionally refuse every chain except regtest. That refusal is not implemented, because L4 is blocked.

## 2. Recognised native outputs (bare witness v3 only)
| Output | Profile | Mode 1 (BQS320Only) | Mode 2 (Research) |
|---|---|---|---|
| `OP_3 0x28 <40-byte root>` | BQS-320-HIGH (BQSAM v2, SLH-DSA-SHA2-256s, leaf 0xb3, H320) | validated | validated |
| `OP_3 0x20 <32-byte root>` | BQS-256-REFERENCE (historical comparison, BQSAM v1) | **rejected** (104) | validated (regression only) |
| `OP_3` with any other program length (2..40) | — | rejected (19) | rejected (19) |

## 3. Treatment table
| Case | Experimental build behaviour | Evidence |
|---|---|---|
| Native (bare) witness v3 | Always BQS-validated against the immutable context | B02, D01, SCALE |
| Invalid v3 program length | Reject | C02c |
| **P2SH-wrapped witness v3** | **NOT covered and NOT BQS-protected.** Stock semantics apply: consensus accepts, policy discourages. Must never be presented as protected | W01, W02 |
| Unknown algorithm in leaf | Reject | CP6:H320-unknown-alg via context |
| Unknown leaf version | Reject | CP6:H320-unknown-leafver |
| Missing provider or context | Reject (fail closed; no fallback) | C02-core |
| Unsupported consensus mode | Context creation fails, so reject | C02b, C06 |
| Stale or foreign context | Reject | B07, B07-core |

## 4. Reused unchanged Core checks (harness)
- `CheckTransaction`: duplicates, MoneyRange, empty vin/vout.
- `PrecomputedTransactionData::Init`.
- `VerifyScript` with consensus flags, including P2SH, WITNESS and TAPROOT.
- `GetTransactionWeight`.
- Input existence, input MoneyRange and in ≥ out are re-implemented in the harness (emulating `Consensus::CheckTxInputs`). This is not Core code.
