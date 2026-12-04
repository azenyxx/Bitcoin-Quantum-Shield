# Level 4 Consensus Qualification (CP8B)

**Status: UNQUALIFIED.** The node was not built because build prerequisites were unavailable. Nothing below was executed on a node, and no harness or simulation result is relabelled as node evidence.

## 1. Lifecycle (spec §10)
Every step 1–10 is **NOT EXECUTED**:
1. guarded start
2. synthetic coinbase
3. maturity
4. BQS-320 funding
5. PQ authorization from actual funding data
6. local submission
7. block confirmation
8. UTXO verification
9. invalid-authorization rejection
10. shutdown

## 2. Negative tests (spec §11)
Every one is **NOT EXECUTED** at node level. Intended boundary for each:

| Test | Intended rejecting check | Expected discriminator |
|---|---|---|
| invalid PQ sig, changed recipient, changed amount, incorrect spent context, wrong input association | VerifyWitnessProgram → BQS verifier | Rust detail 15 or 109 |
| cross-profile (BQS-256-REFERENCE) | BQS verifier (mode 1) | 104 |
| unknown algorithm / weaker 128s | BQS verifier | 13 / 17 |
| missing witness / invalid proof | BQS verifier | 6 / 8 |
| missing input, double spend | CheckTxInputs | bad-txns-inputs-missingorspent |
| duplicate input, negative, > MAX_MONEY | CheckTransaction | bad-txns-inputs-duplicate / -vout-negative / -vout-toolarge |
| F-75: valid PQ signature, outputs > inputs | CheckTxInputs (before scripts) | bad-txns-in-belowout, with no BQS trace |
| invalid PQ sig in a submitted block | ConnectBlock via submitblock / generateblock (TestBlockValidity) | chainstate (tip, UTXO hash) unchanged |
| cache-safe repeat | script cache | identical verdicts cold and warm |

## 3. Procedure for the next authorized attempt
1. Provision Boost ≥ 1.74 and libevent from a reachable trusted repository, or use a pre-provisioned image.
2. Apply `scripts/l4/patch_core_cp8b.py` and build `bitcoind`.
3. Run the guard tests.
4. Start `-regtest -listen=0 -connect=0 -dnsseed=0 -fixedseeds=0 -discover=0` with a temporary datadir.
5. Fund with `generatetodescriptor 110 raw(<P2WSH(OP_TRUE)>)`.
6. Build synthetic BQS transactions with `bqs-native l4 build` (implemented; CP8B).
7. Use mempool (`testmempoolaccept`/`sendrawtransaction`) and block (`generateblock` raw, `submitblock`) paths.
8. Reorg via `invalidateblock`, then restart on the same datadir.
