# BQS Shield — Pending Remediation (recorded CP8A, for CP8B)

The Shield source was FROZEN during CP8A: the diff against 529f591 in crates/bqs-shield is 0 lines, and the regression is 36/36. The findings below are **STATIC SOURCE REVIEW** results from independent architectural review. None has been reproduced by a regression test, and none is fixed.

| ID | Finding | Status |
|---|---|---|
| F-59 | Incomplete public-key exposure indexing from revealed scripts and cross-encoding key identity | PENDING CP8B |
| F-60 | P2SH/P2WSH destinations accepted without sufficient inner authorization-policy verification | PENDING CP8B |
| F-61 | Destination/change reuse of the same key across distinct script types | PENDING CP8B |
| F-62 | P2PKH weight estimate is not a true upper bound for uncompressed public keys | PENDING CP8B |
| F-63 | Public-key shape checks do not establish secp256k1 point validity | PENDING CP8B |
| F-64 | Overweight migration plans are warned about but not rejected or split | PENDING CP8B |
| F-65 | Heuristic private-material detection is incomplete | PENDING CP8B |
| F-66 | The synthetic-only restriction is enforced in the fixture loader but not uniformly at public library entry points | PENDING CP8B |
| F-67 | Partial multisig key disclosure is not cleanly distinguished from full authorization compromise | PENDING CP8B |
| F-68 | Aggregate selected-input MoneyRange is not enforced | PENDING CP8B |
| F-69 | Unbounded JSON input and collection sizes | PENDING CP8B |
| F-70 | Incorrect benchmark statement about the 1,000-UTXO dataset | PENDING CP8B (correction recorded) |

## F-70 correction (historical CP7 files left unchanged)
- CP7-BENCHMARKS.txt and CP7 report observation (e) said that plans at n ≥ 1,000 exceed the standard weight. **This is incorrect.**
- 1,000 UTXOs: 310,055 WU, which is **below** 400,000 WU.
- 10,000 UTXOs: 3,096,356 WU, which is **above** 400,000 WU.
- research/shield/MIGRATION-SAFETY-ANALYSIS.md already stated both figures correctly.
