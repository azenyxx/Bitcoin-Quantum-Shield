# Security metrics v0.2: dual qualification (QSEC primary, QRES secondary)

## QSEC (primary, target ≥128)
QSEC is log2 of the expected number of quantum oracle queries of the **best known** attack, in an explicitly stated model.
For unstructured search where each candidate succeeds independently with probability q, Grover needs ≈ (π/4)·q^(-1/2) queries, so
QSEC = SEC/2 + log2(π/4) = SEC/2 − 0.349. BQS reports **SEC/2** as the Owner defined it, and also lists the constant-corrected value.
PQB: SEC/2 = 64.0538; with π/4 = 63.705 [MATHEMATICALLY DERIVED].

Conditions under which SEC/2 applies:
- (a) the forger's predicate is efficiently and reversibly computable;
- (b) there is no structure beyond A2 random-function behaviour (HEURISTIC);
- (c) a single target. With T targets, queries ≈ sqrt(2^SEC / T).

Parallelism: k machines each need sqrt(2^SEC/k) queries, so total work grows to sqrt(k·2^SEC). Parallelism never lowers QSEC.

**Known-attack cost is not a lower bound.** Every BQS QSEC figure is the cost of the best attack BQS knows, so it is an *upper* bound on true security.
A lower bound would need a QROM reduction for the composite oracle (legacy sighash → ECDSA recovery → SHA-256 → DER predicate).
No such reduction exists in CP2.

## QRES (secondary)
QRES covers T-count, T-depth, logical qubits, reversible-oracle and uncomputation cost, and the MAXDEPTH regime (NIST CFP: 2^40, 2^64, 2^96).
NIST gate-cost references: Cat 1 (AES-128) 2^170/MAXDEPTH; Cat 3 (AES-192) 2^233/MAXDEPTH; Cat 5 (AES-256) 2^298/MAXDEPTH.
These are recalled from the 2016 CFP and need re-checking in CP3 [UNVERIFIED].
**QRES never substitutes for QSEC.** A NIST category is not a Grover-query exponent.

## Units (never conflated)
| Unit | Meaning |
|---|---|
| candidate test | one SHA-256(P) → DER-predicate check for one (key, encoding, menu entry) |
| digest evaluation | one legacy sighash z = SHA256d(preimage) |
| EC operation | one secp256k1 scalar mult (u·G) per digest, then one point add per menu entry |
| GPU throughput | candidate tests/s per device (upstream: 4.7–6.4·10^9 per RTX 4090 [UPSTREAM CLAIM]) |
| cost | expected (mean) value; percentiles are stated separately |
