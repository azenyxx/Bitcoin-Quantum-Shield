# Level 4 (Experimental Regtest Node) — Qualification Record (CP8A)

**Status: BLOCKED by the CP8A resource limits.** No node was built or started, so no node needed terminating and no datadir was created.

## Bounded build-readiness assessment (performed)
| Item | Finding |
|---|---|
| Pinned source | /home/claude/btc/core at f0de87f040621468b956f01f526a43a010310501 (v32.1): complete tree, including validation.cpp, coins.cpp, consensus/* |
| CPU / RAM / disk | 2 vCPU, ~7.7 GiB RAM, ~30 GiB free |
| Toolchain | cmake 3.28.3, g++ 13.3.0 |
| Dependencies | libevent-dev and libboost-dev initially MISSING (`apt-get install` → "Unable to locate package"). `apt-get update` then succeeded (log: evidence/checkpoints/cp8a_l4_apt_update.log), so the dependencies appear installable, but they were **not installed** |
| Build size | 243 non-test/non-GUI/non-wallet .cpp files under src/ (depth ≤ 3), plus leveldb, secp256k1, crc32c, minisketch, univalue |
| Decision | Not attempted. A full `bitcoind` build on 2 vCPU was judged likely to exceed the remaining budget of the 30-minute hard cap (HEURISTIC estimate; not measured). The spec prohibits spending the checkpoint on builds, so Priority A came first |

## What substitutes in CP8A, and what does not
Exercised, with the actual Core consensus functions statically linked into the harness:
- CheckTransaction
- PrecomputedTransactionData
- VerifyScript with consensus flags, through the patched interpreter copy
- GetTransactionWeight

Emulated (harness code):
- UTXO set and prevout resolution
- CheckTxInputs value rules
- block connect / disconnect with block weight
- "restart" as UTXO serialize/reload

**Not** exercised, all OPEN:
- chainstate DB
- mempool policy / AcceptToMemoryPool
- real ConnectBlock / TestBlockValidity
- the script cache
- reorgs and node restart
- the regtest lifecycle steps 1–10

## Proposed CP8B Level-4 procedure (requires authorization)
1. Install libevent-dev and libboost-dev.
2. Configure with `cmake -B build -DBUILD_GUI=OFF -DENABLE_WALLET=OFF -DBUILD_TESTS=OFF -DBUILD_BENCH=OFF -DENABLE_IPC=OFF -DWITH_ZMQ=OFF`, linking libbqs_native.a via `CMAKE_CXX_STANDARD_LIBRARIES`.
3. Apply the interpreter patch and the CheckInputScripts integration (VALIDATION-ARCHITECTURE-V0.3).
4. Start an isolated node with `-regtest -listen=0 -connect=0 -dnsseed=0 -datadir=<tmp>`.
5. Run the lifecycle: fund with `generateblock raw(51)`, then use `generateblock` with raw transactions for block-level acceptance and rejection, independent of the mempool.
6. Budget more than 30 minutes, or use a pre-built object cache.
