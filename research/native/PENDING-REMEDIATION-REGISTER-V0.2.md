# BQS Native — Pending Remediation Register v0.2 (CP8A)

The CP7 register (research/native/PENDING-REMEDIATION-REGISTER.md, committed at CP7 revision 529f591) is preserved unchanged as historical evidence. F-48…F-58 texts were supplied by the architectural supervisor in the CP8A specification. F-59…F-70 are recorded in research/shield/PENDING-SHIELD-REMEDIATION.md.

Status vocabulary:
- OPEN
- PARTIAL
- REMEDIATED-IN-HARNESS: implemented and tested in the isolated Core harness, but not node-qualified
- SPECIFIED
- RESOLVED

No item is CLOSED at node level in CP8A.

| ID | Finding (supervisor text, condensed) | CP8A status | Evidence class | Evidence |
|---|---|---|---|---|
| F-48 | verify_input_320 recomputed txctx_hash_320 for every input; the cached helper was not on the validation path | REMEDIATED-IN-HARNESS | EXPERIMENTALLY VERIFIED + STATIC SOURCE REVIEW | TxAuthContext computes the SHA-512 txctx once. Counters show txctx=1 at k=1..16 (Rust C07; Core C07-core). Legacy path: txctx=k. Historical verify_input_320 is kept as an uncached wrapper. |
| F-49 | The C++ hook serialized the whole tx and spent set per input, and Rust reparsed them per input | REMEDIATED-IN-HARNESS | EXPERIMENTALLY VERIFIED | Opaque context handle: core_ser=1, rust_parse=1, spent_parse=1 per tx. k=16 parse bytes fall from 7,667,872 to 479,242. |
| F-50 | Global mutable bqs_experimental_hook; a null hook restores stock semantics | REMEDIATED-IN-HARNESS | EXPERIMENTALLY VERIFIED + STATIC | The CP8A interpreter copy has 0 global hook references. The rule is selected at compile time (isolated copy). Context travels with the checker. A missing provider or context fails closed (C02-core). Parallel verdicts are deterministic (C03, C03-core). The CP6 harness is kept and reproducible (37/37). |
| F-51 | Spent outputs were fixture-supplied, not UTXO-backed | PARTIAL | EXPERIMENTALLY VERIFIED (emulation) | The harness takes prevouts only from an emulated UTXO map, looked up by outpoint. Real chainstate is OPEN because L4 is blocked. |
| F-52 | Witness scope: native v3 vs P2SH-wrapped | SPECIFIED | EXPERIMENTALLY VERIFIED | CONSENSUS-DELTA-V0.3 §3. W01/W02: wrapped v3 is NOT BQS-protected; the verifier is never invoked. |
| F-53 | FFI length, allocation and context requirements need node-level qualification | PARTIAL | EXPERIMENTALLY VERIFIED (FFI) / OPEN (node) | FFI-SAFETY-ANALYSIS; C05/C06 malformed-argument cases. |
| F-54 | SLH-DSA multi-key / adaptive-security analysis incomplete | OPEN | — | No new evidence in CP8A. Refs IACR ePrint 2022/346 and 2024/910 carried forward. |
| F-55 | CheckTransaction, UTXO resolution, mempool, block validation and reorgs not qualified | OPEN (partial emulation) | EXPERIMENTALLY VERIFIED (harness only) | Core CheckTransaction reused. UTXO, block connect, disconnect and restart are emulated (D07–D13, E01–E03). No mempool or node. |
| F-56 | No network-wide PQ validation budget | OPEN | MATHEMATICALLY DERIVED bounds + HEURISTIC timing | VALIDATION-RESOURCE-MODEL-V0.3. No safe budget is claimed. |
| F-57 | Report consistency (CP6 call count) | RESOLVED | — | Per the CP7 explanation (5 work + 1 delivery). The CP6 report is unchanged. |
| F-58 | Shield implementation | RESOLVED (prototype level); hardening PENDING | — | F-59…F-70 apply. |
