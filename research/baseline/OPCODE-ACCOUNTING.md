# Exact opcode accounting: mainnet PQB lock 7bad128d… spent by 0b2b0ea1… (Core v32.1 traced interpreter)
Method: a patched **copy** of interpreter.cpp prints (offset, opcode, nOpCount, fExec, stack size, top-element size) once per opcode.
Data: `evidence/checkpoints/core_trace_mainnet.txt`. Analyser: `scripts/trace_account.py`. Consensus refs: `core_refs.txt` (MAX_OPS_PER_SCRIPT=201, interpreter.cpp:462 per-op increment, :1129 CHECKMULTISIG key-count increment).

| Section | Opcodes (sequence) | Counted ops | nOpCount after |
|---|---|---|---|
| Guard | DEPTH <62> EQUALVERIFY | 2 | 2 |
| Classical co-sig | DUP HASH160 <h> EQUALVERIFY CHECKSIGVERIFY | 4 | 6 |
| Pin puzzle | 2DUP CHECKSIGVERIFY SHA256 <> CHECKSIG | 4 | 10 |
| Pin menu open | ROLL <cap> MIN ROLL ROLL SHA1 EQUALVERIFY | 6 | 16 |
| Table (109 × dummy+commitment) | pushes only | 0 | 16 |
| R1 selections | 8 × (ROLL DUP PICK ROLL HASH160 EQUALVERIFY ROLL) | 56 | 72 |
| R1 menu open | ROLL MIN ROLL ROLL TUCK SHA1 EQUALVERIFY | 7 | 79 |
| R1 key gather | 9 × ROLL | 9 | 88 |
| R1 puzzle | DUP SHA256 CHECKSIG DROP | 4 | 92 |
| R1 CHECKMULTISIGVERIFY | 1 op + 9 keys (executed increment) | 10 | 102 |
| R2 selections | 9 × (… RIPEMD160 …) | 63 | 165 |
| R2 menu open | 7 | 7 | 172 |
| R2 key gather | 10 × ROLL | 10 | 182 |
| R2 compressed-only | SIZE <33> EQUALVERIFY | 2 | 184 |
| R2 puzzle | DUP SHA256 CHECKSIG DROP | 4 | 188 |
| R2 CHECKMULTISIG (final) | 1 op + 10 keys | 11 | **199** |

- Static counted opcodes: **180**. Executed CHECKMULTISIG key increments: **+19**. Interpreter total: **199 / 201** (matches upstream `rules.py`). Unexecuted counted ops: 0 (there are no IF branches).
- Per-round formula (EXPERIMENTALLY VERIFIED, t1=8 and t2=9): **ops(round) = 9t + 14 (+2 if compressed-only)**. Of that, 9t is 7 for selection + 1 for the key ROLL + 1 for the CMS key increment, and 14 is menu 7 + puzzle 4 + CMS 1 + one extra key 2.
- Fixed overhead: 16 (guard 2 + co-sig 4 + pin 10).
- **Sigops (separate from MAX_OPS):** legacy GetSigOpCount = 45 (CHECKMULTISIG counted as 20 each), accurate count = 24. Legacy sigop cost = 45×4 = 180 of the 80,000 per-block budget (MAX_BLOCK_SIGOPS_COST). The scriptSig has 0 sigops.
- **Sizes:** script 4,696 B (limit 10,000). Peak stack (stack + altstack) **307** (limit 1,000). Largest top-of-stack element: 72 B in the scriptSig run, 41 B in the scriptPubKey run (≤ 520). Only the top element was traced, not every element on the stack (limitation).
- **Transaction:** spend 1,508 B, weight 6,032, vsize 1,508 (non-segwit). Lock tx: 4,867 B, weight 19,141, vsize 4,786.
