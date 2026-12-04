# 128-bit quantum security: feasibility analysis (CP1)

Target as interpreted: Grover ≥ 128 ⇔ forger SEC ≥ 256 digest evaluations, per individual UTXO, no consensus change.

## Requirement 1: stage count
Best case per stage (upstream ceiling, recoverable-key DER, m = 2): 46.840 − 1 = 45.84 SEC bits [U input, R arithmetic].
SEC ≥ 256 ⇒ **≥ 6 independently-dialled stages** (5.58 → 6). For comparison: Grover ≥ 80 needs 4 stages and Grover ≥ 96 needs 5 [R, `sec_model.py`].

## Requirement 2: opcode budget (H4 binding constraint)
Legacy bare script, which is where FindAndDelete-based selection exists: 201 counted ops. Measured mainnet PQB: script_bytes=4696 counted_ops=180 checkmultisig=2 pushes=324 max_push=20 first_byte=0x74.
Estimated ops for pin + r rounds ≈ 4 + 90r + 20: r = 2 → ~204 (the upstream fits 201 by tuning), r = 5 → ~474.
Fewer selections per round do not rescue this. The honest round needs C(n,t)·m·K ≳ 2^45.4 candidates, and n ≤ ~300 entries under the
10,000-byte script limit, so t ≳ 6, i.e. ≥ ~42 selection ops + menu + puzzle ops per round. Five rounds cannot fit in 201.
**Conclusion (conditional):** within the PQB/QSB hash-to-DER-puzzle family in a single legacy script, the ceiling is ≈ 68.8 Grover bits,
and 128 is **not reachable**.

## Requirement 3: commitment width
HASH160 table commitments are 160-bit. A multi-target Grover preimage over 109 entries costs ~2^76.6 [R]. Each recovered secret enlarges
the forger's selection space (upstream: +1 secret ≈ −6.49 SEC bits). Any ≥128 design must therefore use 256-bit commitments (OP_SHA256, +12 B
per entry) and re-price multi-target attacks: naive (256 − log2 n)/2 ≈ 124.6 for n=109. That is below 128 per preimage, but one preimage is not a
full break. Pricing this correctly is an open CP2 question. SHA-1 menu commitments (160-bit) have the same issue at smaller impact.

## Escape routes examined (each fails or is open; details in CANDIDATE-MATRIX.md)
- More stages via multiple inputs: **fails per-UTXO.** The forger simply builds tx' spending only the target UTXO, so security stays at the single-script level.
- Stacking several DER predicates on one digest: **no asymmetry.** The owner pays the same joint 2^-90 as the forger.
- Tapscript (no 201-op cap): **fails.** Shor breaks the key path (dlog of output key Q, NUMS or not), and there is no FindAndDelete, no CHECKMULTISIG, no ECDSA key recovery, and Schnorr sigs are fixed-size, so the DER puzzle is unavailable.
- P2WSH: no FindAndDelete (BIP143), and the 201-op limit still applies. OP_CODESEPARATOR-based selection is an **open question** but does not lift the opcode ceiling.
- P2SH: 520-byte redeemScript, so it is far too small.
- Hash-based signatures (Lamport/W-OTS/SLH-DSA) over the sighash: Script cannot access or split sighash bits (no OP_CAT/CTV/CSFS), so this **requires a soft fork** (e.g. BIP-360-class, still a proposal).

## H4 verdict
Under (i) current consensus, (ii) per-UTXO enforcement, (iii) the Grover-query metric, and (iv) the hash-to-DER-puzzle mechanism as the only known
no-fork way to bind a hash-based witness to a tx digest, ≥128-bit quantum security is **infeasible**. The binding limits are the fixed ~45-bit puzzle,
the 201-op budget, and the halving under Grover. This is **not a universal impossibility theorem**: a new binding primitive with more than ~85 bits per
stage, or a selection mechanism much cheaper in opcodes, would change the conclusion. None is known to BQS at CP1.
Achievable no-fork improvement is bounded at roughly +4.7 Grover bits over PQB (64.05 → ≤68.76).
