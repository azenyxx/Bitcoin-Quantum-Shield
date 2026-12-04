# BQS Native architecture v0.2 (EXPERIMENTAL; ISOLATED HARNESS ONLY; never fund)
## Profiles (F-39)
| Profile | Output | Proof element | Leaf version | Algorithms | Message | FIPS 205 context |
|---|---|---|---|---|---|---|
| **BQS-256-REFERENCE** (frozen CP5) | `OP_3 0x20 <32>` | 32 B tagged SHA-256 | 0xb0 | SLH-DSA-SHA2-128s / -256s | BQSAM v1 (unchanged) | BQS-NATIVE-X/v1 |
| **BQS-320-HIGH** | `OP_3 0x28 <40>` | 40 B H320 | 0xb3 | **SLH-DSA-SHA2-256s only** | BQSAM v2 | BQS-NATIVE-X/320-HIGH/v1 |

Profile is selected by program length (32 or 40). Any other v3 program length is rejected. Cross-profile replay is rejected in both directions (EXPERIMENTALLY VERIFIED through Core).

## Implementation levels
| Level | Status |
|---|---|
| L1 standalone cryptography | yes (CP5; ACVP 56 vectors) |
| L2 standalone input authorisation | yes (CP5 + CP6) |
| **L3 Core witness validation** | **yes (CP6):** patched *copy* of Core v32.1 interpreter.cpp; `VerifyWitnessProgram` dispatches witness v3 to BQS Native through a C ABI; Core-parsed transaction, real spent outputs, real SLH-DSA |
| L4 full experimental node | **no** |

## Key lifecycle (F-47; requirements only, no wallet)
Fixture keys are seed-derived and deterministic (labels "…SYNTHETIC-NONPRODUCTION"). Production would need:
- CSPRNG seeds (≥ n bytes each)
- hedged signing (opt_rand from a CSPRNG)
- zeroisation of secret buffers
- encrypted backup and recovery of sk_seed / sk_prf
- secure destruction
- signing-count monitoring (≤ 2^64 per key)

**Not production-ready.**
