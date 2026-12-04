# Candidate matrix (CP1, preliminary, no implementation)

Grover = log2 oracle queries (idealised). "Ops" = legacy counted opcodes. All rows are estimates unless marked measured.

| ID | Direction | Quantum (Grover) | Classical | Consensus status | Owner computation | Tx overhead | Verdict / open questions |
|---|---|---|---|---|---|---|---|
| C0 | PQB cfg (baseline) | 64.05 [R arith] | 2^128.1 + ECDSA | Consensus-valid (mainnet [U]); nonstandard | ~2^47 digests, ~8 4090-h [U] | 4,696 B lock; 1,508 vB spend [measured] | Reference |
| H1a | PQB family, max params (best m, no menu leak) | ≤ 68.76 [U] | ≤ 2^137.5 + ECDSA | Same as C0 | ≥ C0 (fewer owner tries) | ≈ C0 | Feasible but small gain (+4.7 bits). Does not meet target |
| H1b | Pin + ≥5 rounds, 256-bit commitments | ~128–137 (on paper) | ~2^256+ | **Consensus-invalid** in legacy: ~474 ops > 201 | ~6×2^45 | lock > 6–9 kB est. | Blocked by MAX_OPS_PER_SCRIPT |
| H1c | Multiple DER predicates per stage | joint only | — | Valid | ≥ 2^90 per stage | small | Infeasible: no owner/forger asymmetry |
| H1d | Spread stages across k PQB inputs in one tx | per-UTXO = single-script level | — | Valid | additive | k × C0 | **Fails**: forger drops the other inputs (weakest link) |
| H2a | Lamport/W-OTS on sighash bits | would be ≥128 | ≥256 | Needs sighash introspection → soft fork | low | large | Not no-fork |
| H2b | SLH-DSA / ML-DSA verification in Script | NIST Cat 1/3/5 | — | No opcodes → soft fork (BIP-360 proposal) | low | ~8–50 kB sigs | Not no-fork. Separate track |
| H3a | P2WSH + OP_CODESEPARATOR selection | ≤ C0 class | — | Valid, possibly more standard-friendly | ? | smaller? | Open: still 201-op bound. Could improve relay, not security |
| H3b | P2TR / Tapscript | **0** (key path: Shor on Q) | — | Valid | — | — | Fails: NUMS gives no protection against A_q; puzzle primitive is absent |
| H3c | Pre-signed tx chains / multi-tx | — | — | No covenants; presigs rely on ECDSA | — | — | Fails without covenant soft fork |
| H4 | Fundamental bound | ≈ 68.8 ceiling for puzzle family | — | — | — | — | 128 infeasible under stated assumptions (see 128-BIT-FEASIBILITY.md) |

Open mathematical questions for CP2: (1) exact op cost for the minimal round; (2) multi-target pricing with 256-bit commitments and the
"partial secret" benefit to the forger; (3) whether any no-fork primitive yields more than 46.84 bits per stage; (4) codeseparator-dial
security in segwit v0; (5) a depth-bounded quantum cost metric for C0/H1a (circuit cost of the sighash+EC+SHA oracle).
