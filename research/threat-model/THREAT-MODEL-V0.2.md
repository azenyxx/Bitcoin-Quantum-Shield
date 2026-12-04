# Threat model v0.2 (extends v0.1; v0.1 preserved unchanged)

## Unauthorized transaction authorization (definition)
A consensus-valid transaction tx' that spends U, is mined, and differs from every owner-authorised tx in **any field committed by SIGHASH_ALL**: output values, output scriptPubKeys, output count, other inputs, nLockTime, nSequence, version.

**Harmless malleability:** changes to U's scriptSig that leave every committed field and the recipients' outcomes intact. Examples: reordering that yields a byte-identical digest, non-minimal push re-encoding (MINIMALDATA is policy only). These change the txid, which can break unconfirmed descendants, but are not theft [UNVERIFIED experimentally; CP3 harness test].

No reliance on honest miners (A_q is miner-direct), on wallet rules, or on the hardness of secp256k1 dlog against A_q.

## Per-state claims (QSEC = Grover-query exponent of the best known attack)
| # | State | Claim | Evidence |
|---|---|---|---|
| 1 | Locked, never spent | Attacker must obtain ≥ t1+t2 table preimages (160-bit, multi-target ≈ 2^76.6 each), menu preimages, and the co-sig key behind HASH160 (≈ 2^80), *then* still solve the puzzles. Est. QSEC ≈ 77–80 | HEURISTIC |
| 2 | One witness public (mempool, miner, reorg) | 64.05 (63.70 with π/4) | MATH DERIVED given A2 (HEURISTIC) |
| 3a | + one extra HORS secret | 60.81 | UPSTREAM CLAIM |
| 3b | + menu points (outsourced grind) | 58.26 | UPSTREAM CLAIM |
| 3c | two different witnesses | 44.94 | UPSTREAM CLAIM |
| 4 | Interrupted signing / recovery | Once any signed spend has left the machine, the UTXO is in state 2 for good. Recovery must re-broadcast the **identical** tx. A new grind to a different tx moves it to state 3c | MATH DERIVED. Upstream resume path not reviewed: UNVERIFIED |
| 5 | Reorganisation | A reorged-out spend leaves the witness public: state 2, with an extended time window. Security doesn't depend on time, but the practical window grows | MATH DERIVED |
| 6 | Multi-target (V vaults or spends) | Forgery across V in-flight spends: QSEC − ½·log2 V. Commitment preimage across V vaults: (160 − log2(109·V))/2 | MATH DERIVED (generic) |
| 7 | Adaptive quantum adversary | Reads the witness, then Shor on the co-sig key (the co-sig is worth nothing against A_q from state 2 on), then Grover over tx'. Already covered in state 2 | MATH DERIVED |

## Confidentiality
- **Seed:** compromise means total loss in every state.
- **One-time secrets:** must stay secret until the single broadcast.
- **Menu scalars and points:** leaking them costs 5.8 Grover bits. Outsourced (cloud) grinding sends menu points to the provider, so outsourcing is a confidentiality trust assumption, not an authorisation one.
- **Co-sig key:** classical protection only.
