# BQS Verification Map v0.1 (generated from the JSON registries; do not edit)

Canonical data: PROOF-OBLIGATIONS-V0.1.json, ASSUMPTION-REGISTRY-V0.1.json, TCB-MAP-V0.1.json. Machine-readable map: [VERIFICATION-MAP-V0.1.json](VERIFICATION-MAP-V0.1.json).

Closed-class statuses: CERTIFIED-NUMERIC, CITED-THEOREM, CONDITIONAL-PAPER, MACHINE-CHECKED. Empirical tests never imply proof. Conditional assumptions are listed for every node, including closed ones.

Status summary: BLOCKED 1, CANDIDATE 4, CERTIFIED-NUMERIC 1, CITED-THEOREM 2, EMPIRICAL 2, OPEN 16, SPECIFIED 1

| ID | Title | Status | Depends on | Conditional on | Bound direction | Remaining gaps |
|---|---|---|---|---|---|---|
| PO-A1-001 | A1 exhaustive event lemma | **CANDIDATE** | — | A-HONEST-TREE, A-SPEC-CONFORMANT | event inclusion | Not yet a quantitative reduction (F-124); Not independently reviewed |
| PO-A1-002 | Quantitative A1 bound | **OPEN** | PO-A1-001, PO-H320-005, PO-H320-006, PO-KEY-001, PO-LEAK-001, PO-IMPL-001 | A-RO-SHA512, A-ENT, A-HONEST-TREE, A-SPEC-CONFORMANT | upper bound on adversary success probability | All component terms open |
| PO-A2-001 | A2 post-disclosure authorization | **OPEN** | PO-SIG-001, PO-BIND-001, PO-BIND-002, PO-IMPL-001 | A-CLASSICAL-SIGN | upper bound on adversary success probability | Depends on PO-SIG-001 |
| PO-A3-001 | A3 repeated signing | **OPEN** | PO-A2-001, PO-FORS-001 | A-CLASSICAL-SIGN | upper bound on adversary success probability | Inherits A2 |
| PO-A4-001 | A4 key/root reuse | **OPEN** | PO-A2-001 | A-CLASSICAL-SIGN | upper bound on adversary success probability | Inherits A2; reuse prohibited by policy |
| PO-BIND-001 | Canonical bound-field serialization injective | **CANDIDATE** | — | — | injectivity (deterministic) | Paper argument not independently reviewed or machine-checked |
| PO-BIND-002 | txctx collision resistance | **OPEN** | PO-BIND-001 | A-RO-SHA512 | upper bound on adversary success probability | Quantum collision bound not retrieved with constants |
| PO-BIND-003 | Chain-domain binding | **OPEN** | — | — | n/a | BQSAM v2 has no chain domain |
| PO-COMP-001 | System acceptance | **OPEN** | PO-OBJ-001, PO-A1-002, PO-A2-001, PO-A3-001, PO-A4-001, PO-IMPL-003 | A-SPEC-CONFORMANT | upper bound on adversary success probability | All profile bounds open |
| PO-FORS-001 | Conditional FORS covering bound (numerics) | **CERTIFIED-NUMERIC** | — | A-RO-SHA512, A-PRF, A-NA | upper bound on adversary success probability | Covering attack only; not full SLH-DSA security; Model assumptions (ROM, negative association) |
| PO-H320-001 | Fixed-target QROM preimage bound | **CITED-THEOREM** | — | A-RO-SHA512, A-TRUNC, A-QUERY-MODEL | upper bound on adversary success probability | Source not hash-pinned; Applies only to a target fixed independently of H; not the BQS honest-commitment experiment |
| PO-H320-002 | Fixed target set of size T | **CANDIDATE** | PO-H320-001 | A-RO-SHA512, A-TRUNC, A-QUERY-MODEL | upper bound on adversary success probability | Verify the strong-recognizability conditions of Thm 5.17 for L_x; Verify the additive term (Thm 5.7 output-check term with l = 1) |
| PO-H320-003 | Hidden-input single-level transfer | **OPEN** | PO-H320-001 | A-RO-SHA512, A-TRUNC, A-ENT, A-NO-ADVICE, A-QUERY-MODEL | upper bound on adversary success probability | The target depends on H through a hidden classical query; CFHL starts from an empty database and fixed relation; Need a compressed-oracle analysis with an initial honest database entry, or an O2H/reprogramming argument with explicit constants |
| PO-H320-004 | Dependent multi-level Merkle roots | **OPEN** | PO-H320-003 | A-RO-SHA512, A-TRUNC, A-HONEST-TREE, A-ENT | upper bound on adversary success probability | Intermediate node values are oracle outputs, so hidden-input entropy propagates through the oracle; need an inductive or database argument with explicit per-level loss |
| PO-H320-005 | Multi-target hidden-input roots | **OPEN** | PO-H320-002, PO-H320-004 | A-RO-SHA512, A-TRUNC, A-HONEST-TREE, A-ENT | upper bound on adversary success probability | Targets are dependent on H and on each other only through independent hidden inputs; need a joint argument rather than a union bound, or an accepted union-bound loss |
| PO-H320-006 | Domain separation of H320 from other SHA-512 uses | **CANDIDATE** | — | A-RO-SHA512, A-ENT | upper bound on adversary success probability | Formal statement that prefix-disjoint subdomains of one random oracle are independent random oracles (standard in the ROM/QROM, to be cited or proven); Confirm exact SLH-DSA SHA-512 input layouts against FIPS 205 text |
| PO-IMPL-001 | Rust verifier conformance | **EMPIRICAL** | — | A-SPEC-CONFORMANT | n/a | Tests are not proofs; no formal specification of the verifier |
| PO-IMPL-002 | FFI / context identity | **EMPIRICAL** | — | A-SPEC-CONFORMANT | n/a | Isolated harness only; not re-run in CP8E |
| PO-IMPL-003 | Level 4 node integration | **BLOCKED** | PO-IMPL-001, PO-IMPL-002 | A-SPEC-CONFORMANT | n/a | No node built or executed |
| PO-KEY-001 | Seed-search / key recovery bound | **OPEN** | — | A-ENT, A-RO-SHA512, A-RO-SHA256, A-QUERY-MODEL | upper bound on adversary success probability | Grover iterations are not hash-oracle queries (F-126); No qualified entropy source (F-116/F-125) |
| PO-LEAK-001 | Leakage term | **OPEN** | — | A-SPEC-CONFORMANT | upper bound on adversary success probability | Operational; no mathematical bound possible without a leakage model |
| PO-OBJ-001 | Security objective | **SPECIFIED** | — | A-QUERY-MODEL | n/a (definition) | Independent review of the definitions |
| PO-SIG-001 | SLH-DSA-SHA2-256s quantum EUF-CMA within budget | **OPEN** | PO-SIG-002, PO-SIG-003, PO-SIG-004, PO-SIG-005 | A-RO-SHA512, A-RO-SHA256, A-CLASSICAL-SIGN, A-TH-SHA2 | upper bound on adversary success probability | No known reduction path reaches the target; quantum lifting open |
| PO-SIG-002 | ITSR of H_msg | **OPEN** | — | A-RO-SHA512 | upper bound on adversary success probability | Conjectured |
| PO-SIG-003 | SM-DSPR of F | **OPEN** | — | A-RO-SHA256 | upper bound on adversary success probability | Conjectured |
| PO-SIG-004 | SHA-2 instantiation of tweakable-hash properties | **OPEN** | — | A-TH-SHA2 | upper bound on adversary success probability | Assumption; SHA-256 residual in F/PRF open |
| PO-SIG-005 | Classical machine-checked SPHINCS+ reduction (2024/910) | **CITED-THEOREM** | — | A-PRF, A-ITSR, A-DSPR | upper bound on adversary success probability | Classical adversaries only; Not re-executed by BQS; Abstract tweakable hashes |

## Dependency graph

```mermaid
flowchart BT
    PO_A1_002 --> PO_A1_001
    PO_A1_002 --> PO_H320_005
    PO_A1_002 --> PO_H320_006
    PO_A1_002 --> PO_KEY_001
    PO_A1_002 --> PO_LEAK_001
    PO_A1_002 --> PO_IMPL_001
    PO_A2_001 --> PO_SIG_001
    PO_A2_001 --> PO_BIND_001
    PO_A2_001 --> PO_BIND_002
    PO_A2_001 --> PO_IMPL_001
    PO_A3_001 --> PO_A2_001
    PO_A3_001 --> PO_FORS_001
    PO_A4_001 --> PO_A2_001
    PO_BIND_002 --> PO_BIND_001
    PO_COMP_001 --> PO_OBJ_001
    PO_COMP_001 --> PO_A1_002
    PO_COMP_001 --> PO_A2_001
    PO_COMP_001 --> PO_A3_001
    PO_COMP_001 --> PO_A4_001
    PO_COMP_001 --> PO_IMPL_003
    PO_H320_002 --> PO_H320_001
    PO_H320_003 --> PO_H320_001
    PO_H320_004 --> PO_H320_003
    PO_H320_005 --> PO_H320_002
    PO_H320_005 --> PO_H320_004
    PO_IMPL_003 --> PO_IMPL_001
    PO_IMPL_003 --> PO_IMPL_002
    PO_SIG_001 --> PO_SIG_002
    PO_SIG_001 --> PO_SIG_003
    PO_SIG_001 --> PO_SIG_004
    PO_SIG_001 --> PO_SIG_005
```

## Assumptions

| ID | Type | Statement | Used by |
|---|---|---|---|
| A-CLASSICAL-SIGN | model | Signing-oracle queries are classical. | PO-A2-001, PO-A3-001, PO-A4-001, PO-SIG-001 |
| A-DSPR | cryptographic (conjectured) | F is SM-DSPR. | PO-SIG-005 |
| A-ENT | operational / entropy | Honest seeds have stated conditional min-entropy given all public information. | PO-A1-002, PO-H320-003, PO-H320-004, PO-H320-005, PO-H320-006, PO-KEY-001 |
| A-HONEST-TREE | scope | All commitment-tree nodes are honestly generated (no attacker-built trees). | PO-A1-001, PO-A1-002, PO-H320-004, PO-H320-005 |
| A-ITSR | cryptographic (conjectured) | H_msg is ITSR. | PO-SIG-005 |
| A-NA | mathematical (cited) | Occupancy indicators of balls-into-bins are negatively associated. | PO-FORS-001 |
| A-NO-ADVICE | model | No non-uniform quantum or classical advice; precomputation is counted in q. | PO-H320-003 |
| A-PRF | cryptographic | PRF and PRF_msg behave as PRFs. | PO-FORS-001, PO-SIG-005 |
| A-QUERY-MODEL | model | q counts every quantum oracle query (all parallel queries counted individually, k*q total); QSEC-50 = log2 of the minimal total queries for success >= 1/2. | PO-H320-001, PO-H320-002, PO-H320-003, PO-KEY-001, PO-OBJ-001 |
| A-RO-SHA256 | cryptographic idealization | SHA-256 (F, PRF) is modelled as a random oracle independent of SHA-512. | PO-KEY-001, PO-SIG-001, PO-SIG-003 |
| A-RO-SHA512 | cryptographic idealization | SHA-512 (and its truncations) is modelled as a quantum-accessible random oracle. | PO-A1-002, PO-BIND-002, PO-FORS-001, PO-H320-001, PO-H320-002, PO-H320-003, PO-H320-004, PO-H320-005, PO-H320-006, PO-KEY-001, PO-SIG-001, PO-SIG-002 |
| A-SPEC-CONFORMANT | implementation boundary | Verifiers execute the specification exactly; deviations are an implementation-assurance term, not assumed negligible. | PO-A1-001, PO-A1-002, PO-COMP-001, PO-IMPL-001, PO-IMPL-002, PO-IMPL-003, PO-LEAK-001 |
| A-TH-SHA2 | cryptographic | SHA-2 instantiations satisfy the tweakable-hash properties used by SPHINCS+ proofs. | PO-SIG-001, PO-SIG-004 |
| A-TRUNC | modeling | Truncation of a random oracle to 320 bits is a random oracle with M = 2^320. | PO-H320-001, PO-H320-002, PO-H320-003, PO-H320-004, PO-H320-005 |

## Trusted computing base

| ID | Component | Category | Trust status |
|---|---|---|---|
| T-COMPILER | rustc / cargo, g++ toolchains | toolchain | trusted-unverified |
| T-CORE-VALIDATION | Bitcoin Core node validation, caches, mempool | implementation (node) | not-present (L4 blocked) |
| T-CPP-INTERP | Patched copy of Bitcoin Core v32.1 interpreter | implementation (C++ integration) | tested historically (isolated harness) |
| T-ENTROPY | Entropy source / key generator | implementation (entropy) | not-present (caller-supplied seeds only) |
| T-FFI | C ABI bqs_native_ctx.h | implementation (FFI) | tested historically (isolated) |
| T-PRIM-SHA2 | RustCrypto sha2 0.10.9 / 0.11.3, hmac | implementation (cryptographic library) | trusted-unverified |
| T-PRIM-SLHDSA | RustCrypto slh-dsa 0.1.0 (pre-release signature 2.3.0-pre.4) | implementation (cryptographic library) | trusted-unverified (tested: 56 ACVP sigVer) |
| T-PROOF-KERNEL | Proof assistant / checker kernel | toolchain (verification) | not-present (no machine-checked BQS proofs yet) |
| T-PYTHON | CPython and decimal module (math models) | toolchain (analysis) | trusted-unverified |
| T-RUNTIME | OS, libc, CPU | toolchain/runtime | trusted-unverified |
| T-RUST-NATIVE | bqs-native verifier logic | implementation | tested |
| T-SER | BQSAM v2 / txctx serialization (Rust) | implementation (protocol serialization) | tested |
