# Alternative architectures (CP2, preliminary)

## BQS-H05 Script compression: decisive lever
Per selection cost: measured 9 ops (7 selection + 1 key ROLL + 1 CMS key increment). The CMS increment is inherent to the dummy-signature design: every deleted dummy must verify against a supplied key.
The sensitivity in CONDITIONAL-BOUND-ANALYSIS shows s ≤ 4 with c ≤ 8 would make QSEC ≥ 128 reachable at owner ≈ 2^50.8.

Sub-ideas, none verified:
- **(a) Remove the key-gather ROLL** by ordering keys in the scriptSig (s=8, c=13: QSEC 84 at 2^48.1). Feasibility depends on the PICK-depth layout. Next: layout proof plus a harness test.
- **(b) Direct FindAndDelete of SHA256(s_i):** grind each s_i at lock time so its SHA-256 parses as DER (≈ 2^45.4 per secret, ×n at setup). Selection ≈ SHA256 + key handling.
  - Blockers: no ROLL consumption means duplicates let the forger choose subsets of the revealed set (≈ 2^t extra tries per round), unless distinctness is enforced (costs ops).
  - Setup cost ≈ n·2^45.4.
  - Status: OPEN.

## BQS-H06 Alternative transaction binding (survey, preliminary)
- **Binohash** (R. Linus): binding via signature-derived puzzles. Upstream says its puzzle is quantum-breakable [UPSTREAM CLAIM].
- **QSB** (StarkWare): hash-to-DER puzzle plus per-round tables with signed selection costing 9 ops [UPSTREAM CLAIM].
- **PQB:** shared table, 7-op selection, menus.

The only no-fork bridge from sighash to hash-world BQS knows is ECDSA key recovery from a fixed signature. No binding with a better owner/forger asymmetry was identified. Status: OPEN.

## BQS-H07 High-entropy puzzle
The lemma in CONDITIONAL-BOUND-ANALYSIS: per-stage entropy b raises the forger and the owner by the same exponent. With 3 stages, QSEC 128 needs b ≈ 85, which means owner ≈ 2^85/(mK) per stage.
Usable variants are those that cheaply give **owner-only** tries per digest (menus) or cheaply add stages. The 20-byte verify-form predicate gains +1.4 bits per stage.
Status: OPEN, with a derived constraint that predicate hardness alone cannot help.

## BQS-H08 SHA-256 commitments
- **Two-rung chain:** C = SHA256(SHA256(s)) opened by OP_HASH256 in R1 and by OP_SHA256 on SHA256(s) in R2. Same op count as HASH160/RIPEMD160.
- **Cost:** +12 B per entry, which lowers n_max from ~280 to ~200.
- **Multi-target:** one preimage costs ≈ 2^((256 − log2 n)/2) ≈ 2^124.6 and gives one extra secret (≈ −6.5 SEC), not full authorisation.
- Required for any design above ~77. Status: CONDITIONALLY FEASIBLE (component).

## BQS-H09 SegWit v0 (P2WSH)
- Core v32.1 applies FindAndDelete **only when sigversion == BASE** (see core_refs.txt), so the table selection mechanism does not exist in v0.
- OP_CODESEPARATOR changes the BIP-143 scriptCode only to "after the last executed separator". k separators give ≤ log2(k+1) bits for ≥ k ops, far below the ~38 bits per round needed.
- The 201-op limit still applies.
- Status: BLOCKED BY CURRENT CONSENSUS (for this binding family).

## BQS-H10 Other hash-based authorisation
Lamport, WOTS or SLH-DSA over the sighash need bit or byte access to the digest (OP_CAT/OP_SUBSTR are disabled; there is no introspection), so they are BLOCKED BY CURRENT CONSENSUS.
Signature-size (OP_SIZE) Lamport-style schemes rely on ECDSA nonce grinding under the spender's key, which A_q can forge after Shor. Recalled, not re-checked: UNVERIFIED.
Status: INSUFFICIENT EVIDENCE for any non-puzzle no-fork construction.

## Long-term reference track (comparison only; no soft-fork work authorised)
- **BIP-360 (P2MR):** a key-path-free output type (Merkle root only). It does **not** itself add post-quantum signature verification. Proposal status [UNVERIFIED current status].
- **BIP-361:** a migration/sunset proposal for quantum-vulnerable outputs [UNVERIFIED details].
- **SHRINCS:** a stateful hash-based signature proposal aimed at small Bitcoin signatures [UNVERIFIED parameters].
- **SLH-DSA (FIPS 205):** e.g. SHA2-128s signature 7,856 B, 32 B pk.
- **ML-DSA (FIPS 204):** ML-DSA-44 signature 2,420 B, pk 1,312 B (sizes recalled; re-check in CP3).

NIST categories ≠ Grover-query bits. All of these need a soft fork.
