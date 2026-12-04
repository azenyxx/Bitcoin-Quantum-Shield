# BQSAM v2 Transaction Binding

## Signed message (138 bytes; verified)
`"BQSAM"(5) ‖ 0x02 ‖ 21 ‖ "bqs-native-x/320-high"(21) ‖ alg(1) ‖ BIND_ALL(1) ‖ C(64) ‖ idx(u32 LE) ‖ leaf_hash(40)`

The message is signed via FIPS 205 pure M′ with ctx `BQS-NATIVE-X/320-HIGH/v1`.

**C** = SHA-512(len(tag) ‖ "BQS-320/txctx/v1" ‖ S), where S is:
- version (i32 LE), locktime (u32 LE), n_in (u32)
- per input: prev_txid(32), prev_vout(u32), **spent value (u64)**, |spent script| (u32), spent script, sequence(u32)
- n_out (u32)
- per output: value(u64), |script| (u32), script

## Field coverage
| Field | Covered | Field | Covered |
|---|---|---|---|
| version, locktime | yes | input outpoints, sequences | yes |
| spent amounts and scripts (all inputs) | yes | output amounts and scripts | yes |
| input index | yes | executed leaf (hash) | yes |
| protocol, version, algorithm, profile | yes (magic, version, domain, alg, FIPS ctx, leaf version through leaf hash) | **witnesses, scriptSigs** | **excluded** (native inputs require an empty scriptSig; other inputs' scriptSig/witness are malleable without changing effects) |
| chain or network identifier | **excluded** | annex | not supported |

## Properties
- **Injectivity (MATHEMATICALLY DERIVED).** All integers are fixed width, and every variable-length field is preceded by a fixed-width length, with counts given first. S is therefore uniquely parseable, so distinct (tx, spent) give distinct S. The message has a fixed 138-byte layout.
- **Cross-input replay.** idx and the leaf are bound (CP6/CP8A tests).
- **Cross-profile replay.** Excluded: v1 and v2 differ in magic, version and domain; the FIPS contexts differ; the algorithm byte is bound; profile 256 has a different leaf version.
- **Cross-protocol.** The FIPS M′ domain byte separates pure from pre-hash signing.
- **Cross-chain.** **Not bound.** A fork sharing UTXO history could replay a signature, exactly as with Bitcoin sighashes (assumption: single chain).
- **RBF and reorgs.** Every variant transaction is a new message, so a new signature adds FORS exposure (see the signature exposure analysis). A reorg does not invalidate a signature.

## Bounds
- Substituting a different transaction under an existing signature needs a SHA-512 second preimage on C (fixed target): 256 bits idealized, A side; 254.65 at success 1/2.
- If the attacker constructs both transactions and gets the honest signer to sign one, that needs a SHA-512 collision: 512/3 = **170.67** (BHT).
- **Bitcoin-layer assumption.** Outpoints are identified by 256-bit SHA-256d txids. Fixed-target second preimage costs ≈ 128 query bits (126.65 at success 1/2) and collision 85.33. This bounds Bitcoin's own UTXO identity integrity, independent of BQS, and **is weaker than the H320 widening**. A txid collision only affects transactions the attacker itself creates; second preimages against honest txids are the relevant bound. BQS does not raise this bound.
- `wtxid` and `txid` are cache and identity keys, **not** proofs of authorization integrity. The signature binds C, not the txid.
