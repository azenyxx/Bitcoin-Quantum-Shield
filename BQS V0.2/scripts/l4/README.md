# CP8B Level-4 experimental node — reproduction

1. `python3 -I scripts/l4/patch_core_cp8b.py <copy of bitcoin v32.1 @ f0de87f0>` (idempotent; never patch the upstream tree).
   Equivalent diff: `bitcoin-core-v32.1-bqs-cp8b.patch`.
2. `cargo build --release -p bqs-native` (produces `target/release/libbqs_native.a`).
3. Configure/build: see `evidence/checkpoints/cp8b/configure_cmd.txt`, then `cmake --build <build> --target bitcoind -j2`.
4. Node lifecycle/negative-test procedure: research/native/LEVEL4-CONSENSUS-QUALIFICATION.md §3 (NOT EXECUTED in CP8B: node not built).
