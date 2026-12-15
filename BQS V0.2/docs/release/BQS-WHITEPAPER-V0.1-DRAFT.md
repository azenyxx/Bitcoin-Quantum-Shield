# Bitcoin Quantum Shield (BQS) V0.1 — Research Draft

**DRAFT — PRE-INDEPENDENT-AUDIT.** Not a security proof, product description or release announcement.

## 1. Abstract
We report a bounded research program on protecting Bitcoin UTXOs against quantum adversaries.
- **Under current consensus:** a restricted architecture search around the Fireblocks PQB construction found no configuration reaching QSEC 128 within script limits.
- **Native research architecture:** we then built BQS Native 320, an experimental consensus-change design combining the standardized FIPS 205 signature SLH-DSA-SHA2-256s with 320-bit SHA-512-based Merkle commitments (H320) and a transaction-binding message (BQSAM v2). It is implemented in Rust and integrated into an isolated copy of the Bitcoin Core v32.1 interpreter. A companion offline tool, BQS Shield, scans synthetic wallets for key exposure and plans migrations.
- **Mathematical analysis:** under a quantum query metric (QSEC-50) it establishes **no** 128-bit guarantee. It identifies the signature reduction's quantum margin (2^119.4 for the isolated SM-UD term) and the transfer of QROM preimage bounds to honest commitments as the binding obligations.

## 2. Motivation
Shor's algorithm breaks secp256k1. Exposed public keys (P2PK, reused addresses, Taproot output keys) are at risk first.

## 3. Threat model
- A quantum adversary with oracle access to the hash functions; classical signing queries.
- Profiles S1–S6 (BQS) and S7 (conventional outputs, out of scope).
- Exposure stages: A1 pre-disclosure; A2 post-disclosure; A3 repeated signing; A4 reuse.

## 4. Existing PQB research
The Fireblocks PQB construction was reproduced and its mainnet lock/spend was opcode-accounted under the Core v32.1 interpreter. Its conditional security follows QSEC = SEC/2.

## 5. Current-consensus limitations (negative result)
At measured opcode costs, no PQB-family configuration exceeds PQB's QSEC by more than 0.8 bits within 100× owner work, and none reaches QSEC 128 within 201 ops. The no-fork 128-bit objective remains open.

## 6. BQS Native 320
- Witness v3 with a 40-byte program.
- Witness = (29,792-byte SLH-DSA signature, 68-byte leaf script, control block with depth ≤ 32).
- BQSAM v2 binds version, locktime, outpoints, spent values and scripts, sequences and outputs.
- A shared immutable per-transaction context makes hashing O(k).
- Implemented at L1–L3. **L4 (node) is not qualified.**

## 7. BQS Shield
An offline exposure scanner, migration planner and policy checker for synthetic fixtures. It enforces consensus and relay-policy limits and value conservation, and keeps free-form text private. It has no signing or network functions.

## 8. Mathematical analysis
- Signature-theorem mapping (HK22, 2024/910).
- Certified-numerics conditional FORS covering bounds.
- Exposure-stage analysis: the A1 game shows that SLH-DSA unforgeability is not needed pre-disclosure, but the commitment theorem transfer is open.
- Entropy requirements (idealized).
- Multi-user scoping.

**Verdict: QSEC128-NOT-ESTABLISHED.**

## 9. Experimental evaluation (isolated)
- Keygen 37.9 ms, sign 594.7 ms, verify 0.67 ms (historical).
- Per-input shared-context verification 0.60–0.62 ms (CP8E measurement).
- 320 spend 7,591 vB.
- Harness-only; not full-node benchmarks.

## 10. Negative results
- No no-fork architecture qualifies.
- No n = 256 standardized signature admits a reduction reaching 128 at success ½ in our metric.
- Wider parameters are non-standard.
- A 256-bit master seed is insufficient in the idealized seed search.

## 11. Limitations
L4 unqualified; unaudited dependency; partial source extraction; no chain domain; synthetic-only Shield. See RESEARCH-LIMITATIONS.

## 12. Future work
L4 build and acceptance gates; independent audit; QROM transfer theorem; entropy-source specification; BQSAM v3 chain domain; a message-binding analysis for multi-party flows.

## 13. References
- NIST FIPS 205 (2024).
- NIST FIPS 204 (2024).
- A. Hülsing, M. Kudinov, ePrint 2022/346.
- M. Barbosa et al., ePrint 2024/910, and FV-SPHINCSPLUS-EC @ a28e4c53.
- R. Perlner, J. Kelsey, D. Cooper, ePrint 2022/1061.
- K.-M. Chung, S. Fehr, Y.-H. Huang, T.-N. Liao, arXiv 2010.11658 / ePrint 2020/1305.
- D. Dubhashi, D. Ranjan, *Balls and Bins: A Study in Negative Dependence* (BRICS RS-96-25).
- Fireblocks PQB (see research/baseline/BASELINE.md for the exact references used).
