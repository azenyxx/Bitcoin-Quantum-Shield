# Dependency Inventory

Source: Cargo.lock (sha256 d87db5d2393dba95…) and declared licenses read from the local registry copies. **No vulnerability-database check was performed**, so no vulnerability status is claimed. The absence of detected secrets does not imply dependency security.

## Key cryptographic dependencies
- **slh-dsa 0.1.0** (RustCrypto; Apache-2.0 OR MIT): **unaudited**. Depends on the pre-release **signature 2.3.0-pre.4**.
- **secp256k1 =0.29.1** / secp256k1-sys 0.10.1 (CC0-1.0): conventional-signature tooling. sha2 0.10.9 / 0.11.3; hmac 0.12.1 / 0.13.0; sha3 0.10.9; k256 0.14.0 (benchmark comparator).
- **ACVP limits:** 56 sigVer vectors (SHA2-128s/256s); no keyGen/sigGen ACVP; no FIPS 140 module validation.
- **Bitcoin Core:** v32.1 at f0de87f040621468b956f01f526a43a010310501 (signed tag). Used for the patched interpreter copy (L3). Full-node build dependencies are **unverified** (CP8B: apt provisioning blocked).
- **EasyCrypt** (FV-SPHINCSPLUS-EC @ a28e4c53): not executed; there is no execution evidence.

## All locked packages (79)

| Package | Version | Source | Declared license | #deps |
|---|---|---|---|---|
| autocfg | 1.5.1 | registry+https://github.com/rust-lang/cr | Apache-2.0 OR MIT | deps=0 |
| base16ct | 1.0.0 | registry+https://github.com/rust-lang/cr | Apache-2.0 OR MIT | deps=0 |
| base64ct | 1.8.3 | registry+https://github.com/rust-lang/cr | Apache-2.0 OR MIT | deps=0 |
| block-buffer | 0.10.4 | registry+https://github.com/rust-lang/cr | MIT OR Apache-2.0 | deps=1 |
| block-buffer | 0.12.1 | registry+https://github.com/rust-lang/cr | MIT OR Apache-2.0 | deps=1 |
| bqs-native | 0.1.0 | workspace | workspace | deps=5 |
| bqs-pqcrypto | 0.1.0 | workspace | workspace | deps=3 |
| bqs-shield | 0.1.0 | workspace | workspace | deps=6 |
| byteorder | 1.5.1 | registry+https://github.com/rust-lang/cr | Unlicense OR MIT | deps=0 |
| cc | 1.12.0 | registry+https://github.com/rust-lang/cr | MIT OR Apache-2.0 | deps=2 |
| cfg-if | 1.0.5 | registry+https://github.com/rust-lang/cr | MIT OR Apache-2.0 | deps=0 |
| cmov | 0.5.4 | registry+https://github.com/rust-lang/cr | Apache-2.0 OR MIT | deps=0 |
| const-oid | 0.10.3 | registry+https://github.com/rust-lang/cr | Apache-2.0 OR MIT | deps=0 |
| cpubits | 0.1.1 | registry+https://github.com/rust-lang/cr | MIT OR Apache-2.0 | deps=0 |
| cpufeatures | 0.2.17 | registry+https://github.com/rust-lang/cr | MIT OR Apache-2.0 | deps=1 |
| cpufeatures | 0.3.1 | registry+https://github.com/rust-lang/cr | MIT OR Apache-2.0 | deps=1 |
| crypto-bigint | 0.7.11 | registry+https://github.com/rust-lang/cr | Apache-2.0 OR MIT | deps=8 |
| crypto-common | 0.1.7 | registry+https://github.com/rust-lang/cr | MIT OR Apache-2.0 | deps=2 |
| crypto-common | 0.2.2 | registry+https://github.com/rust-lang/cr | MIT OR Apache-2.0 | deps=3 |
| ctutils | 0.4.8 | registry+https://github.com/rust-lang/cr | Apache-2.0 OR MIT | deps=2 |
| der | 0.8.3 | registry+https://github.com/rust-lang/cr | Apache-2.0 OR MIT | deps=2 |
| digest | 0.10.7 | registry+https://github.com/rust-lang/cr | MIT OR Apache-2.0 | deps=3 |
| digest | 0.11.3 | registry+https://github.com/rust-lang/cr | MIT OR Apache-2.0 | deps=4 |
| ecdsa | 0.17.0 | registry+https://github.com/rust-lang/cr | Apache-2.0 OR MIT | deps=7 |
| elliptic-curve | 0.14.3 | registry+https://github.com/rust-lang/cr | Apache-2.0 OR MIT | deps=12 |
| ff | 0.14.0 | registry+https://github.com/rust-lang/cr | MIT/Apache-2.0 | deps=2 |
| find-msvc-tools | 0.1.16 | registry+https://github.com/rust-lang/cr | MIT OR Apache-2.0 | deps=0 |
| generic-array | 0.14.7 | registry+https://github.com/rust-lang/cr | MIT | deps=2 |
| getrandom | 0.4.3 | registry+https://github.com/rust-lang/cr | MIT OR Apache-2.0 | deps=4 |
| group | 0.14.0 | registry+https://github.com/rust-lang/cr | MIT/Apache-2.0 | deps=3 |
| hex | 0.4.3 | registry+https://github.com/rust-lang/cr | MIT OR Apache-2.0 | deps=0 |
| hmac | 0.12.1 | registry+https://github.com/rust-lang/cr | MIT OR Apache-2.0 | deps=1 |
| hmac | 0.13.0 | registry+https://github.com/rust-lang/cr | MIT OR Apache-2.0 | deps=1 |
| hybrid-array | 0.2.3 | registry+https://github.com/rust-lang/cr | MIT OR Apache-2.0 | deps=1 |
| hybrid-array | 0.4.15 | registry+https://github.com/rust-lang/cr | MIT OR Apache-2.0 | deps=3 |
| itoa | 1.0.19 | registry+https://github.com/rust-lang/cr | MIT OR Apache-2.0 | deps=0 |
| k256 | 0.14.0 | registry+https://github.com/rust-lang/cr | Apache-2.0 OR MIT | deps=7 |
| keccak | 0.1.6 | registry+https://github.com/rust-lang/cr | Apache-2.0 OR MIT | deps=1 |
| libc | 0.2.191 | registry+https://github.com/rust-lang/cr | MIT OR Apache-2.0 | deps=0 |
| memchr | 2.8.3 | registry+https://github.com/rust-lang/cr | Unlicense OR MIT | deps=0 |
| num-traits | 0.2.19 | registry+https://github.com/rust-lang/cr | MIT OR Apache-2.0 | deps=1 |
| once_cell | 1.21.4 | registry+https://github.com/rust-lang/cr | MIT OR Apache-2.0 | deps=0 |
| pkcs8 | 0.11.0 | registry+https://github.com/rust-lang/cr | Apache-2.0 OR MIT | deps=2 |
| primefield | 0.14.0 | registry+https://github.com/rust-lang/cr | Apache-2.0 OR MIT | deps=6 |
| primeorder | 0.14.0 | registry+https://github.com/rust-lang/cr | Apache-2.0 OR MIT | deps=5 |
| proc-macro2 | 1.0.107 | registry+https://github.com/rust-lang/cr | MIT OR Apache-2.0 | deps=1 |
| quote | 1.0.47 | registry+https://github.com/rust-lang/cr | MIT OR Apache-2.0 | deps=1 |
| r-efi | 6.0.0 | registry+https://github.com/rust-lang/cr | ? | deps=0 |
| rand_core | 0.6.4 | registry+https://github.com/rust-lang/cr | MIT OR Apache-2.0 | deps=0 |
| rand_core | 0.10.1 | registry+https://github.com/rust-lang/cr | MIT OR Apache-2.0 | deps=0 |
| rfc6979 | 0.6.0 | registry+https://github.com/rust-lang/cr | Apache-2.0 OR MIT | deps=2 |
| ripemd | 0.2.0 | registry+https://github.com/rust-lang/cr | MIT OR Apache-2.0 | deps=1 |
| sec1 | 0.8.1 | registry+https://github.com/rust-lang/cr | Apache-2.0 OR MIT | deps=6 |
| secp256k1 | 0.29.1 | registry+https://github.com/rust-lang/cr | CC0-1.0 | deps=1 |
| secp256k1-sys | 0.10.1 | registry+https://github.com/rust-lang/cr | CC0-1.0 | deps=1 |
| serde | 1.0.229 | registry+https://github.com/rust-lang/cr | MIT OR Apache-2.0 | deps=2 |
| serde_core | 1.0.229 | registry+https://github.com/rust-lang/cr | MIT OR Apache-2.0 | deps=1 |
| serde_derive | 1.0.229 | registry+https://github.com/rust-lang/cr | MIT OR Apache-2.0 | deps=3 |
| serde_json | 1.0.154 | registry+https://github.com/rust-lang/cr | MIT OR Apache-2.0 | deps=5 |
| serdect | 0.4.3 | registry+https://github.com/rust-lang/cr | Apache-2.0 OR MIT | deps=2 |
| sha2 | 0.10.9 | registry+https://github.com/rust-lang/cr | MIT OR Apache-2.0 | deps=3 |
| sha2 | 0.11.3 | registry+https://github.com/rust-lang/cr | MIT OR Apache-2.0 | deps=3 |
| sha3 | 0.10.9 | registry+https://github.com/rust-lang/cr | MIT OR Apache-2.0 | deps=2 |
| shlex | 2.0.1 | registry+https://github.com/rust-lang/cr | MIT OR Apache-2.0 | deps=0 |
| signature | 2.3.0-pre.4 | registry+https://github.com/rust-lang/cr | Apache-2.0 OR MIT | deps=1 |
| signature | 3.0.0 | registry+https://github.com/rust-lang/cr | Apache-2.0 OR MIT | deps=2 |
| slh-dsa | 0.1.0 | registry+https://github.com/rust-lang/cr | Apache-2.0 OR MIT | deps=9 |
| spki | 0.8.1 | registry+https://github.com/rust-lang/cr | Apache-2.0 OR MIT | deps=2 |
| subtle | 2.6.1 | registry+https://github.com/rust-lang/cr | BSD-3-Clause | deps=0 |
| syn | 2.0.119 | registry+https://github.com/rust-lang/cr | MIT OR Apache-2.0 | deps=3 |
| syn | 3.0.10 | registry+https://github.com/rust-lang/cr | MIT OR Apache-2.0 | deps=3 |
| typenum | 1.20.1 | registry+https://github.com/rust-lang/cr | MIT OR Apache-2.0 | deps=0 |
| unicode-ident | 1.0.27 | registry+https://github.com/rust-lang/cr | (MIT OR Apache-2.0) AND Unicode-3.0 | deps=0 |
| version_check | 0.9.5 | registry+https://github.com/rust-lang/cr | MIT/Apache-2.0 | deps=0 |
| wnaf | 0.14.1 | registry+https://github.com/rust-lang/cr | Apache-2.0 OR MIT | deps=4 |
| zerocopy | 0.7.35 | registry+https://github.com/rust-lang/cr | BSD-2-Clause OR Apache-2.0 OR MIT | deps=2 |
| zerocopy-derive | 0.7.35 | registry+https://github.com/rust-lang/cr | BSD-2-Clause OR Apache-2.0 OR MIT | deps=3 |
| zeroize | 1.9.2 | registry+https://github.com/rust-lang/cr | Apache-2.0 OR MIT | deps=0 |
| zmij | 1.0.23 | registry+https://github.com/rust-lang/cr | MIT | deps=0 |

## Bounded secret / artifact review (CP8E)
Tracked files were grepped for PEM private-key headers, long xprv strings and credential assignments, and for .pem/.key/.wallet/.dat files, datadirs and chainstate: **no matches**. The repository's fixture seeds and keys are **public synthetic labels** (deterministic, documented), not credentials.
