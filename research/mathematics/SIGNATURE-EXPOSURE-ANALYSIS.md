# Signature Exposure Analysis (S2/S3; FORS few-time property)

**Model (MATHEMATICALLY DERIVED, idealized random-index).**
- q signatures under one key each select one of 2^h = 2^64 FORS instances and reveal one leaf per tree (k = 22 trees, t = 2^14 leaves).
- A forger wins when a fresh (R, M) maps to an instance and index set already fully revealed. The hypertree path for that instance is already public, so this is a complete forgery.
- Per query: p(q) = Σ_γ Bin(q, 2^−64)[γ] · (1 − (1 − 2^−14)^γ)^22. Computed in log2 domain by research/mathematics/bqs_qsec_models.py; full table in MODEL-OUTPUT.md.

| q per key | CSEC | QSEC (success 1/2) |
|---|---|---|
| 2^32 | — | 168.65 |
| 2^64 (FIPS design limit) | 256.01 | **126.66** (success ≈ 1: 127.66) |

- **Crossover.** QSEC (success 1/2) first drops below 128 at about log2 q = 63.75 signatures per key (scan step 1/8).
- **Interpretation.** At or near the 2^64 design limit, an idealized generic quantum forgery estimate (A) is **below 128** under the principal success-1/2 convention. At realistic counts it is far above.
- **BQS does not enforce one-time signing.** RBF, fee bumping, abandoned transactions, reorg re-signing and backup restores can all produce additional signatures. Spending a UTXO once on chain does not bound off-chain signatures. Deterministic signing (as used in the fixtures) re-signs identical messages identically, but any change to the transaction is a new message.
- **Not modelled:** hypertree WOTS reuse effects, the costs of quantum membership testing over revealed leaves, and the proof-term coefficients (UNVERIFIED).
