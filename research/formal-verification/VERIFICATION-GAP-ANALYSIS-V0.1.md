# Verification Gap Analysis v0.1

| Layer | Gap | Obligations |
|---|---|---|
| Commitment (A1) | No hidden-input, multi-level or multi-target QROM transfer; domain separation is a candidate only | PO-H320-002..006 |
| Key / entropy | No entropy source; seed-search bound not in oracle units | PO-KEY-001 |
| Signature (A2–A4) | No quantum EUF-CMA bound within budget; ITSR/DSPR conjectured; SHA-2 instantiation assumed; 2024/910 classical and not re-executed | PO-SIG-001..005 |
| Binding | Injectivity paper-only; txctx collision bound missing; no chain domain | PO-BIND-001..003 |
| Composition | All profile sums open | PO-A1-002, PO-A2..A4, PO-COMP-001 |
| Implementation | Tests only; no formal verifier specification; FFI evidence historical; L4 blocked | PO-IMPL-001..003 |
| Toolchain | No proof kernel in use; compilers and libraries trusted | TCB-MAP T-PROOF-KERNEL, T-COMPILER |

**Leakage** is an operational term (PO-LEAK-001) and cannot be closed by mathematics alone.
