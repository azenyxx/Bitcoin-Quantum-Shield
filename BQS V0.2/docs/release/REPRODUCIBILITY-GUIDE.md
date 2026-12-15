# Reproducibility Guide (research only, offline)

*Historical path note: original snapshot commands and evidence references use the layout at [R1](https://github.com/azenyxx/Bitcoin-Quantum-Shield/tree/f5dfa7a77b8917d72b873947d343516db4eb9e94); see [current layout and reproduction](../REPOSITORY-LAYOUT.md).*

Prerequisites: Rust toolchain (recorded in evidence/checkpoints/cp8e/fresh_binaries.txt), Python 3 (standard library only), and a vendored or offline cargo registry (no network fetch is needed when one is present).

```sh
# integrity
sha256sum -c --quiet evidence/checkpoints/CP8E-MANIFEST.sha256

# fresh build
cargo clean --release -p bqs-native -p bqs-shield -p bqs-pqcrypto && cargo build --release --workspace
N=target/release/bqs-native

# Native suites
$N suite  tests/native/acvp/sigver_sha2_128s_256s.json /tmp/r5   # CP5: 118 checks (incl. 56 ACVP sigVer)
$N suite6 tests/native/acvp/sigver_sha2_128s_256s.json tests/native/vectors   # CP6: 64
$N fixtures /tmp/r6 && cmp /tmp/r6/jobs.txt tests/native/cp6/jobs.txt            # byte-identical fixtures
$N cp8a /tmp/r8 && cmp /tmp/r8/jobs8a.txt tests/native/cp8a/jobs8a.txt           # CP8A: 24 + identical jobs
$N cp8b                                                                          # CP8B F-71/F-72: 10

# Shield active gate (57 tests)
cargo test --release -p bqs-shield

# Mathematics: v6 reruns v5 -> v1 recursively and checks byte-identity
python3 -I research/mathematics/bqs_qsec_models_v6.py /tmp/v6.json /tmp/v6.md evidence/checkpoints research/mathematics
cmp /tmp/v6.json evidence/checkpoints/CP8D-A-R3-MATHEMATICAL-RESULTS.json

# Release indices (regenerate and diff)
python3 -I scripts/release/build_evidence_index.py . /tmp/idx.json /tmp/idx.md
python3 -I scripts/release/build_findings_register.py . /tmp/reg.md /tmp/reg.json
```

- **C++ isolated harness** (`scripts/native_harness/build.sh`, `build_cp8a.sh`): needs the pinned Bitcoin Core v32.1 sources (f0de87f) and builds a patched interpreter copy. It was not re-run in CP8E.
- **Full node:** see LEVEL4-RECOVERY-HANDOFF (not authorized here).
