# Validation Resource Model v0.4 (CP8B) — preliminary; no node measurements

## F-77: conservative per-block bound (MATHEMATICALLY DERIVED)
Minimum serialized cost of one BQS-320-HIGH input (SLH-DSA-SHA2-256s: pk 64 B, signature 29,792 B; leaf script 3+64+1 = 68 B; control block depth 0 = 1 B):

| Part | WU |
|---|---|
| Non-witness: outpoint 36 + scriptSig length 1 + sequence 4 = 41 B × 4 | 164 |
| Witness: item count 1 + signature (3 + 29,792) + leaf (1 + 68) + control (1 + 1) | 29,867 |
| **Per-input minimum** | **30,031** |

- Each extra proof level adds 40 WU.
- Block: (4,000,000 − 320 header WU) / 30,031 gives **at most 133 BQS-320-HIGH input verifications per block**.
- Coinbase, per-transaction overhead and Merkle depth only lower this.
- The CP8A figure of about 132 was one measured structure, not a universal bound.
- Mixed blocks:
  - conventional verification remains bounded by existing consensus (sigop cost ≤ 80,000; script limits)
  - PQ work ≤ 133 × C_verify
  - invalid signatures cost about the same as valid ones (CP8A: 0.75–0.87 ms single-core, harness, HEURISTIC)
  - so the worst case is roughly 0.12 s single-core per block

## F-76: bounds semantics
| Bound | Source | Effect on validity |
|---|---|---|
| MAX_TX_BYTES 4,000,000 | consensus-derived (weight ≥ size; block ≤ 4M WU) | none |
| per-spent-script ≤ 10,000 B (parse_spent) | consensus-derived (a script > MAX_SCRIPT_SIZE cannot be spent successfully) | none on the valid set; only the rejection reason differs |
| **MAX_SPENT_BYTES 16,000,000** | **experimental restriction** | **Can reject a transaction valid under stock rules**: a mixed tx with ≥ 1 native input plus about 1,600 inputs spending ~10 KB scripts exceeds 16 MB of encoded spent outputs. Deterministic, applies only when a bare-v3 prevout is present. Owner decision required (keep as an explicit experimental rule, or derive a consensus-tight bound) |
| MAX_WITNESS_320 33,000 B per native input; depth ≤ 32 | experimental rule (profile) | native inputs only |
| Context allocation | about 2× (tx + spent bytes), once per tx with a native input | prepared only where required |

## Not measured (OPEN)
- node-path counters, memory, cold/warm cache costs
- parallel check-queue scaling
- network-wide budget (F-56)
