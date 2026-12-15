# Reproduce CP5
```sh
cargo build --release            # Cargo.lock pins slh-dsa 0.1.0 + signature 2.3.0-pre.4
target/release/bqs-native suite tests/native/acvp/sigver_sha2_128s_256s.json tests/native/vectors
target/release/bqs-native bench
```
ACVP subset provenance is inside the JSON (NIST ACVP-Server c719d09, internalProjection.json sha256 recorded). All keys and transactions are synthetic (labels "BQS-CP5-SYNTHETIC-NONPRODUCTION").
