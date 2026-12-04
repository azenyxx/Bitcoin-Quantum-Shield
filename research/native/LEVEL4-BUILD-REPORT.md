# Level 4 Build Report (CP8B)

**Result: BLOCKED.** The required build prerequisites could not be installed from the trusted package repository, so no node binary was produced.

## Environment
- Host: 2 vCPU, ~7.7 GiB RAM.
- Toolchain: g++ 13.3.0, GNU ld 2.42, cmake 3.28.3, rustc/cargo 1.97.0.
- Cargo.lock sha256: 100b8396…1114.
- Pinned source: Bitcoin Core v32.1 at f0de87f040621468b956f01f526a43a010310501. The upstream tree is clean (0 changes). The isolated copy is /home/claude/btc/l4src.

## Dependencies (trusted repository: Ubuntu noble archive via apt)
| Attempt | Command | Result | Log |
|---|---|---|---|
| 1 | `apt-get install -y --no-install-recommends libevent-dev libboost-dev` (timeout 400 s) | rc=124 (timeout); package downloads "Ign" (not retrieved) | evidence/checkpoints/cp8b/apt_install_attempt1_TIMEOUT.log |
| 2 | same command plus `-o Acquire::Retries=5 -o Acquire::http::Timeout=60` (timeout 600 s) | rc=124; nothing installed (`dpkg-query`: no libevent-dev, libboost-dev, libboost1.83-dev) | apt_install_attempt2.log |

- In CP8A, `apt-get update` (package indexes) succeeded. In CP8B the package payload downloads did not complete.
- Per the spec, no untrusted or alternative sources were used: no GitHub tarballs, no Core `depends` downloads.

## Configuration
- **Verified option names** (grep of the pinned CMakeLists.txt): BUILD_BENCH BUILD_BITCOIN_BIN BUILD_CLI BUILD_DAEMON BUILD_FOR_FUZZING BUILD_FUZZ_BINARY BUILD_GUI BUILD_GUI_TESTS BUILD_KERNEL_LIB BUILD_KERNEL_TEST BUILD_TESTS BUILD_TX BUILD_UTIL BUILD_UTIL_CHAINSTATE BUILD_WALLET_TOOL CMAKE_COMPILE_WARNING_AS_ERROR ENABLE_EXTERNAL_SIGNER ENABLE_IPC ENABLE_WALLET INSTALL_MAN REDUCE_EXPORTS WITH_CCACHE WITH_DBUS WITH_EMBEDDED_ASMAP WITH_EXTERNAL_LIBMULTIPROCESS WITH_QRENCODE WITH_USDT WITH_ZMQ 
- **Prepared command:** evidence/checkpoints/cp8b/configure_cmd.txt. Release build; `-DAPPEND_CXXFLAGS="-O1 -g0"` (verified option); GUI, wallet, tests, bench, IPC, ZMQ, fuzz, cli, tx, util, wallet-tool, kernel, USDT, external-signer, QR, DBus, ccache and man all OFF. Rust linked via `CMAKE_CXX_STANDARD_LIBRARIES=<libbqs_native.a> -ldl -lpthread -lm`.
- **Configure attempt:** failed with "Could not find a package configuration file provided by Boost (requested version 1.74.0)" (configure_attempt1_boost_missing.log).
- **Build:** never started. No Makefile was generated (build_pass1_NOT_STARTED_no_makefile.log).

## Patch
- `scripts/l4/bitcoin-core-v32.1-bqs-cp8b.patch`: 6 files, sha256 0db9fef479729ce047c7b4d0836a0cea04bceba66f3ae08f57fb7015767111cb.
- Produced by the idempotent `scripts/l4/patch_core_cp8b.py`. Re-applying it to a fresh copy reproduces the same diff exactly.

## Compile verification possible without Boost/libevent
| File | Result |
|---|---|
| patched `script/interpreter.h` + `script/interpreter.cpp` | attempt 1 **FAILED**: my patch called `GetWitnessHash()` on `CMutableTransaction`, which does not exist in v32.1 (log preserved). Fixed by exposing wtxid only for `CTransaction` checkers (`if constexpr`); `CMutableTransaction` checkers fail closed. Attempt 2 full object compile rc=0 |
| `validation.cpp` | not compilable here (boost/multi_index missing) |
| `bitcoind.cpp`, `init.cpp` | not compilable here (generated build-config/version header absent without configure) |

The node-path code in validation.cpp, bitcoind.cpp and init.cpp is therefore **UNVERIFIED** (not compiled).

## Fresh binaries (F-78)
evidence/checkpoints/cp8b/fresh_binaries.txt holds the bqs-native, libbqs_native.a and harness SHA-256s. Every regression run listed in CP8B-TEST-RESULTS was executed only after a successful build of the current revision.
