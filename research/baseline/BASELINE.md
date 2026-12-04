# BQS CP1 — Upstream baseline (Fireblocks PQB)

## Pin
- Origin: https://github.com/fireblocks-labs/pqb.git
- Commit: `e99da3d2ed5d7e248bfdadb6f935ca837214572d` (2026-12-01 15:20:44 +0200, "PQB: post-quantum Bitcoin spending without a fork")
- License: MIT, Copyright (c) 2026 Fireblocks Ltd. Vendors Bitcoin Core's Python test framework (MIT) per upstream THIRD_PARTY_NOTICES.md.
- Tracked files: 330. Working tree after CP1: clean (`git status --porcelain` empty, `git diff --quiet` = 0).
- Whitepaper: `whitepaper/PQB.pdf` sha256 `986cc43d895085153f8bd47d0887ed93ed94c18402a9b2d64e44dd46f4170399`; `whitepaper/whitepaper.tex` sha256 `4563be5381e8f1c29f16c6b5972b409290ee117a06eae4d559f48c0d5f23676d`. No version string in-file; the content hash is the version identifier.
- Components: `pqb/` (Python CLI and library + unittest suite), `js/` (TS port, byte-identical by upstream claim), `grinder/` (CUDA + Metal), `explorer/` (TS explorer with test fixtures), `integrations/mara/`.
- Untrusted inputs: the upstream ships prebuilt binaries (`pqb/src/pqb/_research/lab/prebuilt/*`, `grinder/bin/*.gz`). CP1 did not execute them directly; whether any upstream unit test invoked them was not audited.

## Claim vs evidence table
| Metric | Upstream claim | BQS CP1 status | Evidence |
|---|---|---|---|
| p (32-byte string is strict DER) | 2^-45.4259 | **Independently reproduced** (exact rational count, 24 splits) | `reference/python/der_probability.py` |
| SEC = 3·45.4259 − log2(6·12·4) | 128.108 | **Arithmetic reproduced**. Model assumptions (A1–A6) not independently proven | `sec_model.py` |
| Quantum (Grover queries) | 2^64.05 | **Arithmetic reproduced** (SEC/2), idealised oracle-query convention | `sec_model.py` |
| Classical | ~2^128 (2^128.1 digest evals + ECDSA forgery) | Arithmetic reproduced; ECDSA part rests on assumption A6 | — |
| Locking script | 4,696 bytes | **Measured** on mainnet fixture tx 7bad128d… (output 0 scriptPubKey = 4,696 B) | `fixture_check.py` |
| Spending tx | 1,508 vB | **Measured**: fixture 0b2b0ea1… is non-segwit, 1,508 bytes ⇒ 1,508 vB; scriptSig 1,424 B | `fixture_check.py` |
| Counted opcodes in locking script | ~201 budget ("~90 per round") | **Measured** static count: script_bytes=4696 counted_ops=180 checkmultisig=2 pushes=324 max_push=20 first_byte=0x74 | `opcount.py` |
| GPU cost ~$3 / ~8 RTX 4090-h | claim | **Not reproduced** (no GPU, cloud workflow prohibited) | — |
| Consensus validity of fixtures | mined on mainnet (blocks 975,813 / 975,838) | **Not independently verified** in CP1: no Bitcoin Core / docker available; the regtest suites were skipped | test log |
| Relay | nonstandard | Upstream statement; consistent with the bare 4,696-B output (> standard limits). Not tested | — |
| Security status | unaudited research code | Unchanged | — |

## Fixture sizes (measured)
```
main-0b2b0ea10d58.. bytes=1508 segwit=False scriptSig_lens=[1424] scriptPubKey_lens=[22]
main-305a24ffea91.. bytes=1403 segwit=True scriptSig_lens=[0, 1168] scriptPubKey_lens=[22]
main-43d8d42e3c2b.. bytes=10125 segwit=True scriptSig_lens=[0] scriptPubKey_lens=[9923, 22]
main-7bad128d9968.. bytes=4867 segwit=True scriptSig_lens=[0] scriptPubKey_lens=[4696]
main-ff70bb3068c8.. bytes=10125 segwit=True scriptSig_lens=[0] scriptPubKey_lens=[9923, 22]
```
(9,923-byte scriptPubKeys in two fixtures are labelled QSB-family by upstream explorer naming. CP1 did not verify that attribution.)
