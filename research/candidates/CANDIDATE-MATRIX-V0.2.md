# Candidate matrix v0.2 (QSEC = SEC/2, best known attack, A2 heuristic)
Owner cost = expected candidate tests. "Tx" = lock script / spend size.

| ID | Status | QSEC | QRES | Owner | Tx | Key consensus refs | Next experiment |
|---|---|---|---|---|---|---|---|
| C0 PQB baseline | Reference (consensus VERIFIED) | 64.05 (63.70 with π/4) | symbolic, plausibly > Cat 1 gate cost (HEURISTIC) | 2^47.0–47.45 | 4,696 B / 1,508 vB | 201 ops (199 used), FindAndDelete BASE | A2 correlation tests at reduced parameters |
| F-3R (PQB family, 3 rounds, t=5,5,5) | CONDITIONALLY FEASIBLE | 84.18, but capped near ~77–78 by HASH160 (needs H08) | symbolic | 2^59.2 | ~9.4 kB est. | 193 ops; bytes ≤ 10k | Recompute with 256-bit commitments; real generator check |
| H05 script compression | **PROMISING** | 128+ if s ≤ 4, c ≤ 8 (model) | — | 2^50.8 (model) | ≤ 10 kB | 201 ops, CMS key increment, FindAndDelete | Prove or refute: key-ROLL removal (s=8); distinctness-preserving cheaper binding |
| H06 alternative binding | OPEN | — | — | — | — | — | Targeted literature review of Binohash and QSB primary sources |
| H07 high-entropy puzzle | OPEN (derived constraint: cannot help alone) | Σb/2 | — | ≈ 2^b per stage | — | DERSIG | Owner-only-tries predicates |
| H08 SHA-256 commitments | CONDITIONALLY FEASIBLE (component) | removes the ~77 cap | — | unchanged | +12 B/entry | MAX_SCRIPT_SIZE | Envelope recompute |
| H09 P2WSH / CODESEPARATOR | BLOCKED BY CURRENT CONSENSUS | ≤ ~log2 k bits/stage | — | — | — | FindAndDelete only for BASE | none |
| H10 other hash-based authorisation | INSUFFICIENT EVIDENCE / BLOCKED | — | — | — | — | no OP_CAT / introspection | Survey |
| H11 quantum circuit | OPEN | n/a | symbolic | — | — | — | Pin G_SHA, G_EC literature values |
| P2TR / Tapscript | CRYPTOGRAPHICALLY UNSOUND vs A_q | 0 (key path) | — | — | — | BIP-341 key path; CHECKMULTISIG disabled in tapscript | none |
| Multi-input stage split | CRYPTOGRAPHICALLY UNSOUND (per UTXO) | = single script | — | — | — | — | none |
| Soft-fork PQ signatures (BIP-360 + SLH/ML-DSA) | BLOCKED BY CURRENT CONSENSUS (reference only) | NIST categories ≠ QSEC | — | low | 2.4–8 kB sigs | unactivated | none (reference track) |
