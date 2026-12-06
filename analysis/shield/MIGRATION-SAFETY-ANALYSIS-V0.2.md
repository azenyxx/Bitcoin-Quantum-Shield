# Migration Safety Analysis v0.2 (Shield, CP8C)

The v0.1 analysis still applies: publication window, consolidation, destination lifetime, reorg and "hash-hidden is not post-quantum". This document records the v0.2 corrections.

## Conservative input weights (F-62; per-input WU, upper bound)
| Input | Template | WU |
|---|---|---|
| P2PK | push(sig ≤ 73) | (36+1+74+4)·4 = 460 |
| P2PKH, key known (33 B) | push(sig) + push(key) | 596 |
| P2PKH, key known (65 B) or **unknown (assume 65 B)** | | **724** (v0.1 assumed 596: an underestimate of 128 WU) |
| P2WPKH / P2SH-P2WPKH | witness [sig, 33 B key] (policy-compressed) | 273 / 365 |
| P2TR key path | witness [sig ≤ 65] | 231 |
| P2SH / P2WSH single-key or m-of-n | known script only | template formula |

Additional terms:
- Unknown templates are excluded, never estimated.
- Transaction terms: CompactSize of the input/output counts (+8 WU at 253 inputs, verified); marker/flag 2 WU; 1 WU empty witness per legacy input in a segwit transaction (verified: mixed P2PKH + P2WPKH = 1,036 WU).

## Enforcement (F-64)
- Relay policy MAX_STANDARD_TX_WEIGHT is 400,000 WU. This is a policy limit; the consensus block limit is 4,000,000.
- Boundary: 1,464 P2WPKH inputs = 399,846 WU (READY); 1,465 inputs = 400,119 WU (PLAN_OVERWEIGHT). Both verified.

## Money (F-68)
MoneyRange is enforced for:
- each UTXO
- the dataset aggregate
- the selected aggregate
- the destination
- each output and the output aggregate

All arithmetic is checked, and sum(outputs) + fee = sum(inputs) holds exactly on every plan.

## F-70 correction (CP7 evidence preserved unchanged)
| Dataset | Weight | vs 400,000 WU | v0.2 plan |
|---|---|---|---|
| 1,000 UTXOs | 310,055 WU | below | READY (identical weight in CP8C) |
| 10,000 UTXOs | 3,096,356 WU | above | **rejected** (PLAN_OVERWEIGHT) |
