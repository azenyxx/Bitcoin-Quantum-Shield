# BQS Native — Pending Remediation Register v0.3 (CP8B)

v0.1 (CP7) and v0.2 (CP8A) are preserved unchanged. No item is closed at node level: no node was built.

| ID | CP8B status | Evidence class |
|---|---|---|
| F-48 shared context on node path | IMPLEMENTED IN SOURCE (CheckInputScripts, once per tx); not built | STATIC SOURCE REVIEW; harness evidence from CP8A |
| F-49 one-time serialization/parse on node path | IMPLEMENTED IN SOURCE; not built | STATIC |
| F-50 deterministic thread-safe node integration | IMPLEMENTED IN SOURCE (no global state; context in txdata); not built | STATIC; interpreter compile-verified |
| F-51 UTXO-backed spent outputs | IMPLEMENTED IN SOURCE (txdata.m_spent_outputs from CCoinsViewCache); not executed | STATIC |
| F-52 witness scope | SPECIFIED + enforced in hook (`!is_p2sh`) | compile-verified; CP8A harness W01/W02 |
| F-53 FFI and node resources | PARTIAL (v2 FFI bounds; F-76 analysis) | EXPERIMENTALLY VERIFIED (Rust) + MATHEMATICALLY DERIVED |
| F-54 SLH-DSA multi-key / adaptive security | OPEN, preserved for CP8D | — |
| F-55 transaction/block/chainstate qualification | OPEN (Level 4 blocked) | — |
| F-56 validation budget | OPEN; preliminary bound in VALIDATION-RESOURCE-MODEL-V0.4 | MATHEMATICALLY DERIVED + HEURISTIC |
| F-57 | RESOLVED (accounting) | — |
| F-58 | RESOLVED at prototype level; F-59…F-70 pending CP8C | — |
| F-71 complete context identity | REMEDIATED IN RUST + C ABI v2; node call site in source | Rust F71-01…09 (10/10, fresh binary); STATIC |
| F-72 interpreter correspondence | PARTIAL: explicit O1–O3, O5; O4 structural | compile-verified; Rust F72-01 |
| F-73 script-cache separation | IMPLEMENTED IN SOURCE (rule id in key); cold/warm node test NOT EXECUTED | STATIC |
| F-74 regtest-only guard | IMPLEMENTED IN SOURCE; NOT COMPILED, NOT TESTED | UNVERIFIED |
| F-75 independent monetary validation | OPEN: test designed, NOT EXECUTED | — |
| F-76 resource-limit semantics | ANALYZED; MAX_SPENT_BYTES identified as an experimental restriction (owner decision) | MATHEMATICALLY DERIVED |
| F-77 block-resource accounting | DERIVED: ≤ 133 BQS-320 inputs per block | MATHEMATICALLY DERIVED |
| F-78 fresh-binary qualification | APPLIED (hashes, build-gated runs; failed logs preserved) | EXPERIMENTALLY VERIFIED — HARNESS |
