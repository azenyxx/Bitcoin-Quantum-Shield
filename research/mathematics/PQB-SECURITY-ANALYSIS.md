# PQB security analysis: independent reconstruction (CP1)

All figures marked [R] are reproduced by BQS code. [U] marks an upstream claim that was not re-derived. [A] marks an assumption.

## 1. Construction (formal sketch)
Bare legacy output script L = Guard ∘ CoSig ∘ Pin ∘ Table ∘ Round1 ∘ Round2:
- Guard: `OP_DEPTH <62> OP_EQUALVERIFY` fixes the scriptSig item count [U].
- CoSig: P2PKH-style `DUP HASH160 <h> EQUALVERIFY CHECKSIGVERIFY` with a seed-derived ECDSA key. It is a classical safeguard only.
- Table: n=109 entries (dummy sig `30 06 02 01 01 02 01 <i> 01`, C_i = HASH160(s_i)).
- Stage j ∈ {pin, R1, R2}: menu of K fixed ECDSA signatures (shared small r), committed via SHA-1; the spender reveals one σ_j.
  CHECKSIGVERIFY(σ_j, P) forces P ∈ Rec(σ_j, z_j) (ECDSA pubkey recovery, 2–4 points × accepted encodings = m_j).
  Then SHA256(P) is passed to CHECKSIG with an empty key: consensus DERSIG requires it to parse as strict DER (p ≈ 2^-45.43) [R].
- z_pin = legacy sighash of tx with no deletions. z_1, z_2 = legacy sighash after FindAndDelete removes the dummies of the
  t1=8 and t2=9 selected entries (opened by s_i under HASH160 in R1, by SHA256(s_i) under RIPEMD160 in R2).

## 2. Owner (legitimate) computation
Each stage has its own dial: pin ← (nLockTime, nSequence); R1 ← choice of 8 of 109; R2 ← choice of 9 of the remaining 101.
Owner tries per EC multiplication = m·K: 72 / 192 / 64 [U]. Expected digests ≈ Σ_j 2^45.43/(m_j K_j), about 2^47 total trials [U].
Costs **add**. Owner work is ~3 sequential ~2^45 searches → about 8 RTX 4090-hours [U, not reproduced].

## 3. Forger computation
Given one witness, ROLL consumption + depth guard + SHA-1 menu commitments pin the selections and menu entries [U, design argument
reviewed, not machine-checked]. The only dial left is tx' (outputs, locktime, sequence), and every change to it re-randomises z_pin, z_1 and z_2
together. Under A2 (independent random oracle behaviour):
  Pr[tx' passes] = Π_j m_j·p  ⇒  SEC = Σ_j (log2(1/p) − log2 m_j) = 136.278 − 8.170 = **128.108** [R].
Grover over tx' with the joint predicate: **2^64.05 queries** [R, idealised].
A_cl must additionally forge ECDSA (≈2^128 [A6]). For A_q the co-signature is free (Shor on the revealed pubkey).

## 4. Why "64 bits": the security-limiting mechanism
1. **The puzzle gives only about 45.4 bits, fixed.** The DER grammar fixes p. There is no difficulty knob [R].
2. **Stage count is opcode-bound.** Legacy MAX_OPS_PER_SCRIPT = 201 counted ops. Measured static count in the mainnet script: script_bytes=4696 counted_ops=180 checkmultisig=2 pushes=324 max_push=20 first_byte=0x74.
   About 90 ops per round [U] ⇒ pin + 2 rounds is all that fits.
3. **Grover halves the exponent.** 3 stages × ~43 bits ≈ 128 SEC → 64 Grover.
4. **Key multiplicity m ≥ 2 per stage cannot be removed** ((x,±y) indistinguishable) [U].
Upstream family ceiling (two rounds, no trusted setup): 137.52 SEC / 68.76 Grover [U].

## 5. Verified vs unverified
Verified in CP1: p exactly; SEC/Grover arithmetic; lock = 4,696 B; spend = 1,508 vB; upstream tree unchanged; 447/481 upstream unit tests pass in this environment.
Unverified (carry to CP2/CP7): A2 independence (upstream: 600k re-pins); exact multiplicities m = 6/12/4 (upstream: 276,456 Core verifications);
completeness of the forger-dial argument (no unforeseen alternative selection); 2^-40 DER-parse bound on 20-byte commitments; Core acceptance
of fixtures (no bitcoind run); that no claim relies on collision resistance; the Grover circuit cost per query.

## 6. Notes on the metric
"64.05" is an oracle-query exponent. Each query is a multi-kB legacy sighash + secp256k1 scalar mult + SHA-256, so it is far costlier as a circuit
than one AES-128 evaluation, and Grover parallelises poorly. A depth-limited (NIST MAXDEPTH-style) accounting would place PQB **above** 64
"bits", but by how much is not established in CP1. BQS-001 defines the target as 128 bits of quantum attack complexity. CP1 interprets that as
**≥128 Grover-query bits (SEC ≥ 256)**. This is an interpretation call for the Owner (see CP1-REPORT §10).
