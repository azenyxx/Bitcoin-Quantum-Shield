# H05 script compression (CP3)
## Formal stack layout (layout L = PQB family; legacy bare script)
Bottom → top at scriptPubKey start:
- [keys (Σ(t_k+1))] [(secret, index) pairs] (the scriptSig; count fixed by DEPTH guard)
- FLOOR (OP_1, non-DER)
- D_{n−1} C_{n−1} … D_0 C_0 (table; C_e above D_e)

Per round:
- push NULL (CMS dummy)
- t × [index ROLL · DUP · PICK(copies C_e at depth i−1) · secret ROLL · rung · EQUALVERIFY · ROLL(i) consumes D_e]
- push σ_k, push m, (t+1) × key ROLL, push n, CHECKMULTISIG(VERIFY)

Invariants:

| ID | Invariant | Status |
|---|---|---|
| I1 | membership: the revealed value's hash equals the PICKed commitment | N1 rejected |
| I2 | distinctness: the dummy is consumed, so a repeated entry hands the neighbouring commitment to CMS (non-DER) | N2 rejected |
| I3 | authorisation needs knowledge of the preimage | N1/N4 rejected |
| I4 | transaction binding: z_k = sighash(scriptCode minus selected dummies and σ_k) | puzzles elided ⇒ not exercised. N10 shows the selection mechanism alone does **not** bind outputs |
| I5 | stack integrity: DEPTH guard | N5 rejected |
| I6 | index integrity | N6 rejected |
| I7 | round isolation | N3 and N4 rejected |
| I8 | no weaker path: generator refuses DER-parsable commitments; FLOOR non-DER | checked |

## A1 result: key-gather ROLL cannot be removed in L [MATHEMATICALLY DERIVED]
- Legacy evaluation runs the scriptSig first, so every scriptPubKey push lies above every scriptSig item.
- CHECKMULTISIG needs all keys above all signatures.
- In L the signatures (dummies) come from scriptPubKey pushes, and the keys are functions of the digest, so they must come from the scriptSig.
- Hence each of the t+1 keys must cross the table, costing ≥ 1 counted op each (ROLL / PICK / FROMALTSTACK; pushes cannot move items; 2ROT etc. reach depth ≤ 6).
- **So s = 8 is not achievable in L**. The question isn't whether removal is safe: it is unreachable.
- Escaping L means the scriptSig supplies the dummies, which adds ≥ 1 fetch + a membership check (PICK + EQUALVERIFY) per entry [HEURISTIC: costs ≥ the saving].

## A3 measurements (Core v32.1 trace, synthetic) [EXPERIMENTALLY VERIFIED]
| Config | Static ops | Dynamic ops | Model | spk B | scriptSig B | Peak stack | Max top elem | Tx weight |
|---|---|---|---|---|---|---|---|---|
| A 160 r1 t=8 | 68 | 77 | 2+9t+3 = 77 | 3,568 | 589 | 247 | 39 | 2,692 |
| B 256 r2 t=8,9 | 142 | 161 | 161 | 5,077 | 1,247 | 275 | 39 | 5,324 |
| C 256 r3 t=5,5,5 | 133 | 151 | 151 (+5 rung) | 5,097 | 1,142 | 270 | 40 | 4,904 |
| D 256 r3 t=7,7,7 | 183 | 207 | 207 | 5,201 | 1,557 | — | — | INVALID: "Operation limit exceeded" |

- Selection + gather + CMS = **9t + 3 per round**, plus 2 guard, plus the rung extra. Menu (7) and puzzle (4) per stage come from CP2 measurement, so s=9 and c=14 are confirmed.
- Sigops: legacy count 20 per CMS (inaccurate rule) as before.

## Compression tiers
| Tier | s | Status |
|---|---|---|
| 1. Measured architecture | 9 | EXPERIMENTALLY VERIFIED |
| 2. Key-gather removal | 8 | BLOCKED in L (lemma above) |
| 3. Direct-hash selection (DHS): secrets ground so SHA256(s) is strict DER and deleted directly | ≈ 4 | HYPOTHETICAL. Known defects: duplicate/filler items give the forger subset choice (≈ t bits per round); setup n·2^45.4. Not implemented |
| 4. Targets | ≤ 4 | HYPOTHETICAL. Even at s=4/c=8, effective QSEC ≥ 128 needs owner ≈ 2^107.1 (see JOINT-SECURITY-ENVELOPE) |
