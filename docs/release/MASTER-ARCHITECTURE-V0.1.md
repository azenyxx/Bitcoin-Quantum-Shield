# BQS V0.1 Master Architecture (research)

Legend: **[IMPL]** implemented and tested · **[SIM]** simulated / isolated harness · **[PROP]** proposed, written but not executed · **[NONE]** not implemented.

## 1. Objective and threat model
- **Objective:** protect Bitcoin UTXOs against a quantum adversary (Shor against secp256k1; Grover-type search against hashes) with QSEC-50 ≥ 128: at least 2^128 quantum queries for success probability ≥ ½.
- **Threat model:** research/threat-model/THREAT-MODEL-V0.1 … V0.6 and research/mathematics/SECURITY-DEFINITIONS-V0.7.
- **Profiles:** S1–S6 are BQS profiles. S7 covers conventional ECDSA/Schnorr outputs, which are out of scope because BQS does not protect them.

## 2. Current-consensus research (CP1–CP4)
- **CP1 baseline:** the Fireblocks Post-Quantum Bitcoin (PQB) construction (research/baseline/BASELINE.md).
- **CP2:** its Core consensus behaviour was verified, including exact opcode accounting of a mainnet PQB lock/spend under the Core v32.1 traced interpreter (OPCODE-ACCOUNTING.md).
- **CP3–CP4** explored no-fork alternatives (H05 script compression, H08 commitments, DHS, H12–H17).
- **Verified negative result:** at measured opcode costs, no PQB-family configuration beats PQB's QSEC by more than 0.8 bits within 100× owner work, and none reaches effective QSEC 128 inside 201 ops.
- **CP4 conclusion:** no new no-fork architecture qualifies. **The original no-fork QSEC128 objective remains OPEN.**

## 3. Native pivot (CP4 → CP5)
Because no no-fork route reached the objective, the program pivoted to a **consensus-change research architecture** (H19 native-consensus reference). It is not compatible with stock Bitcoin consensus.

## 4. Native components
| Component | Description | Status |
|---|---|---|
| Rust core `bqs-pqcrypto` | SLH-DSA-SHA2-256s/128s via RustCrypto slh-dsa 0.1.0 (pinned; pre-release `signature 2.3.0-pre.4`); `keygen_from_seeds` takes caller-supplied seeds and has no RNG | [IMPL] |
| H320 commitments | H320(tag, d) = SHA-512(len(tag) ‖ tag ‖ d)[0..40]; tagged leaves/branches; sorted branches; depth ≤ 32 | [IMPL] |
| BQSAM v2 | 138-byte authorization message; txctx = tagged SHA-512 over version, locktime, inputs (outpoint, spent value, spent script, sequence) and outputs; excludes witnesses and scriptSigs; **no chain domain** (future v3 requirement F-96/F-104) | [IMPL] |
| Witness v3 rules | program 40 B (320) or 32 B (256-reference); witness = [sig 29,792 B, leaf script 68 B, control 1 + 40·k B], ≤ 33,000 B (experimental BQS cap); one PQ verification per input | [IMPL] (Rust), [SIM] (Core harness) |
| Shared immutable transaction context | one parse + txctx hash per transaction, read-only across inputs and threads (CP8A) | [IMPL] / [SIM] |
| Rust/C++ FFI | `bqs_native_ctx.h`; context create/verify/destroy; read-only handle sharing | [SIM] |
| Core interpreter integration | patched **copy** of the v32.1 interpreter (`scripts/native_harness/patch_interpreter*.py`); original sources untouched | [SIM] (L3) |
| Node-path integration (validation, caches, regtest guard) | written in CP8B against the pinned source | [PROP] (never compiled) |
| Consensus delta | CONSENSUS-DELTA-V0.1: new witness version, 520-byte exemption for the signature item, budgets, spent-outputs requirement | [PROP] |

## 5. Shield V0.3.1 (secondary product)
Offline Rust CLI for synthetic fixtures:
- **Commands:** `scan` (exposure index with provenance), `plan` (migration dry-run, weight and conservation checks), `policy-check` (descriptor and policy findings), `make-scenarios`, `bench`, `info`.
- **Inputs:** versioned JSON inputs with a 16 MiB bound.
- **Hardening:** consensus/policy limits (F-83/F-84), recognized-template exposure (F-85), output privacy (F-87).
- **Safety:** no signing, broadcasting or networking.
- **Status:** [IMPL] research prototype.

## 6. Security profiles
- **BQS-320-HIGH:** primary.
- **BQS-256-REFERENCE:** historical comparator (SLH-DSA-SHA2-128s; 32-byte program).

## 7. Resource constraints (experimental)
- Witness ≤ 33,000 B per input.
- Control-block depth ≤ 32.
- One PQ verification per native input.
- No network-wide resource budget is claimed.

## 8. Known unresolved findings
See docs/audit/UNIFIED-FINDINGS-REGISTER.md. Key items:
- L4 (BLOCKED).
- A1 commitment theorem transfer (F-117/F-123/F-124).
- SLH-DSA quantum EUF-CMA margin (F-54).
- Entropy specification (F-116/F-125).
- Chain-domain binding (F-96/F-104).
- Message-binding in multi-party flows (F-113/F-118).

**Novelty statement.** BQS integrates standardized primitives (FIPS 205 SLH-DSA; SHA-512) into an experimental Bitcoin authorization design. No new signature scheme, and no independently verified cryptographic advance, is claimed.
