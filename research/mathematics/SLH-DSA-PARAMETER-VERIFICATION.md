# SLH-DSA-SHA2-256s Parameter Verification (CP8D-A)

| Parameter | FIPS 205 Table 2 (tool-extracted) | slh-dsa 0.1.0 source (hash-pinned) | Independent recomputation (bqs_qsec_models.py) |
|---|---|---|---|
| n | 32 | `Sha2L35<U32, U47>` → 32 | — |
| h / d / h′ | 64 / 8 / 8 | `H = U<64>`, `D = U<8>`, `HPrime = U<8>` | h′ = h/d = 8 ✓ |
| a / k | 14 / 22 | `A = U<14>`, `K = U<22>` | — |
| lg_w (w = 16) | 4 | `WotsMsgLen = 64`, `WotsSigLen = 67` | len = 64 + 3 = 67 ✓ |
| m | 47 | `U47` (FORS MD = ⌈14·22/8⌉ = 39) | 39 + 7 + 1 = 47 ✓ |
| pk / sig bytes | 64 / 29,792 | BQS `pk_len = 2n`, `sig_len = 29792` | (1 + 22·15 + 64 + 8·67)·32 = 29,792 ✓ |
| Security category | 5 (n = 32) | — | — |
| Signatures per key (design) | 2^64 | — | — |

## Hash instantiation (FIPS 205 §11.2.2, categories 3/5; the source matches)
| Function | Definition | Primitive |
|---|---|---|
| H_msg | MGF1-SHA-512(R‖PK.seed‖SHA-512(R‖PK.seed‖PK.root‖M), m) | SHA-512 |
| PRF_msg | Trunc_n(HMAC-SHA-512(SK.prf, opt_rand‖M)) | HMAC-SHA-512 |
| H | Trunc_n(SHA-512(PK.seed‖0^(128−n)‖ADRSc‖M2)) | SHA-512 |
| T_ℓ | Trunc_n(SHA-512(PK.seed‖0^(128−n)‖ADRSc‖Mℓ)) | SHA-512 |
| F | Trunc_n(SHA-256(PK.seed‖0^(64−n)‖ADRSc‖M1)) | **SHA-256** |
| PRF | Trunc_n(SHA-256(PK.seed‖0^(64−n)‖ADRSc‖SK.seed)) | **SHA-256** |

## Interface use in BQS (STATIC SOURCE REVIEW, bqs-pqcrypto)
- Pure FIPS 205 signing with context (`try_sign_with_context`). Context `BQS-NATIVE-X/320-HIGH/v1` (24 bytes ≤ 255).
- M′ = 0x00‖|ctx|‖ctx‖M (Alg. 22). Not pre-hash.
- `opt_rand = None` selects the **deterministic** variant. FIPS 205 makes hedged signing the default, recommended where side channels matter. The fixtures use deterministic signing; production signing policy is OPEN.
- Verification checks exact lengths before parsing.
- ACVP conformance (56 vectors) is **not** FIPS module validation.
