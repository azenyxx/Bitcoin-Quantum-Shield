# BQS — Bitcoin Quantum Shield (research, BQS-001)

Research workspace for evaluating whether Bitcoin-native, no-fork post-quantum output protection can reach
≥128 bits of quantum (Grover-query) security. **Status: CP1 (baseline + feasibility) only. No novel
construction is implemented. No security claim of any kind is made by this repository.**

| Path | Content |
|---|---|
| `third_party/pqb/` | Upstream Fireblocks PQB, pinned at `e99da3d2ed5d7e248bfdadb6f935ca837214572d`, unmodified (MIT, © 2026 Fireblocks Ltd.). Not tracked by the BQS repo; it is pinned by commit. |
| `research/` | Baseline, threat model, PQB security analysis, 128-bit feasibility, candidate matrix |
| `reference/python/` | Independent exact recomputations (DER probability, SEC model, feasibility sweep) |
| `scripts/` | Read-only fixture parsers (sizes, opcode count) |
| `evidence/checkpoints/` | CP1 report, test results, SHA-256 manifest |

Reproduce: `python3 -I reference/python/der_probability.py`, `python3 -I reference/python/sec_model.py`,
`python3 -I scripts/fixture_check.py third_party/pqb/explorer/test/fixtures`,
`python3 -I scripts/opcount.py third_party/pqb/explorer/test/fixtures/main-7bad*.hex`.
Upstream suite: see `evidence/checkpoints/CP1-TEST-RESULTS.txt`.

License: MIT (planned per BQS-001; LICENSE file not yet created at CP1).
