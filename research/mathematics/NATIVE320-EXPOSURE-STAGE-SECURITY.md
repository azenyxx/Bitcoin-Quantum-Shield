# Native 320 Exposure-Stage Security (Candidate A)

Common model:
- The output is `OP_3 <root40>`, with root = H320 Merkle root over tagged leaves containing the SLH-DSA public key.
- H320 is modelled as a random oracle (QROM). The SLH-DSA assumptions are those in SLH-DSA-THEOREM-MAPPING.md.

## A1 — fresh UTXO, leaf and public key never disclosed
- **Side information.** The adversary sees root40 only, plus other roots on chain (T targets; H320 is unkeyed, so multi-target applies).
- **Unauthorized spend requires** a valid witness (leaf′, path′, signature) whose root is the committed root. Either:
  - (i) find a leaf or branch preimage with partial control, i.e. a Grover search for a 320-bit target with free input bits. In the ROM this is no easier than a preimage of a random 320-bit function; or
  - (ii) recover the honest public key, which is a preimage of the honest leaf. The leaf contains PK.seed, uniform 256 bits.
- **Idealized estimate:** log2(π/8) + (320 − log2 T)/2 = 158.65 − ½·log2 T. This is ≥ 128 for T ≤ 2^61.3, and 138.65 at T = 2^40.
- **Conditional guarantee (derived).** Suppose a QROM preimage bound of the form Adv ≤ c·T·q²/2^320 holds for H320 as a random oracle. The constant c was not retrieved this checkpoint. Then QSEC-50 ≥ 128 holds whenever log2 c ≤ 63 − log2 T, i.e. **c ≤ 2^23 at T = 2^40**.
- **Key-generation entropy requirement.** Searching the key-generation seed space costs about 2^(s/2). For QSEC-50 ≥ 128 the seed must carry **s ≥ 258.7 bits** of min-entropy.
  - FIPS 205 draws SK.seed, SK.prf and PK.seed, each n = 256 bits, from an RBG of security strength ≥ 8n (p. 9), which gives 768 bits if independent.
  - A wallet deriving all three from **one 256-bit master seed** would fall to about 126.65 iterations and miss the target.
  - Native key-derivation entropy was **not verified** in this checkpoint.
- **Verdict A1: QSEC-50 ≥ 128 CONDITIONALLY SUPPORTED**, under: H320 as a QROM random oracle with c ≤ 2^23·(2^40/T); key-seed min-entropy ≥ 259 bits; no prior disclosure of the leaf, key or any sibling node. This is not a complete-system qualification: OTHER is still unknown.

## A2 — after disclosure (spend broadcast to the mempool, or an earlier spend under the same key)
- **Side information.** The adversary now holds PK, the leaf, the path, and a signature on the BQSAM message.
- **Unauthorized spend** means a valid signature on a different bound message: SLH-DSA EUF-CMA.
- **Reduction limit.** The isolated SM-UD term (12wq/2^128) reaches ½ at **2^119.415** quantum queries (supervisor-verified). ITSR and DSPR are conjectured. Quantum lifting of the formal proof is OPEN.
- **Verdict A2: NOT ESTABLISHED.** The A1 result does **not** transfer: once disclosed, the commitment no longer hides the key.

## A3 — repeated signing (RBF, abandoned transactions, re-signing)
- Each signature is on a distinct BQSAM message, so q per key grows.
- The FORS covering bound is certified at q = 2^16: ≥ 166.72 idealized iterations (CONDITIONAL). At 2^64 it is 123.37.
- Signing is not counter-enforced (policy ≤ 2^16, documentation only).
- **Verdict A3: NOT ESTABLISHED** (inherits A2). FORS-covering risk is negligible at the policy limit under the conditional model.

## A4 — reuse
- Reusing a **key** across UTXOs moves every such UTXO to A2 once any one of them is spent.
- Reusing a **root** behaves the same way.
- Distinct undisclosed roots only increase T: A1 holds up to T = 2^61.3 under the conditions above.
- **Verdict A4:** reused keys or roots are NOT ESTABLISHED; distinct, never-disclosed keys and roots follow A1.
