# Security Definitions v0.7 (CP8D-A)

## Principal experiment: BQS-UNAUTH-SPEND
1. **Setup.** The challenger honestly generates U independent SLH-DSA-SHA2-256s key pairs (fresh SK.seed, SK.prf, PK.seed), builds honest H320 commitment trees, and creates synthetic protected UTXOs with programs `OP_3 0x28 <root>`.
2. **Adversary access.**
   - All public data: roots, revealed leaves and paths, all previously published signatures and transactions.
   - A **classical** signing oracle: on (target, transaction, spent outputs, index) it returns an honest BQSAM v2 signature. Up to q_s queries per key.
   - **Quantum** access to the hash oracles modelled as random functions (QROM idealization).
   - Adaptive target selection, unbounded classical memory, and quantum memory as stated per metric. No QRAM unless stated.
   - Precomputation and parallelism are allowed. Costs are counted as total oracle queries, with parallelism noted separately.
   - Superposition signing queries are **out of scope**.
3. **Success.** Output a transaction and witness that BQS-320-HIGH validation accepts for a protected UTXO, such that the challenger never signed that (transaction, spent outputs, input index, leaf).
4. **Variants.**
   - *Fixed-target*: the target is chosen by the challenger.
   - *Any-target*: success against any of the U keys or UTXOs.

## Metrics
| Metric | Definition |
|---|---|
| CSEC | log2 of the expected classical elementary hash evaluations for success ≥ 1/2 |
| QSEC | log2 of the quantum oracle queries for **success ≥ 1/2** (principal convention). Oracle unit = one evaluation of the specific searched function (stated per row). Grover with success 1/2 needs ≈ (π/8)·p^(−1/2) queries; with success ≈ 1, (π/4)·p^(−1/2) |
| QRES | Logical resources (qubits, gates, T/Toffoli, depth, memory). Never equated with physical hardware |

## Bound direction
- **A** (attack estimate): an upper bound on security.
- **G** (guarantee): a reduction-based lower bound under stated assumptions.
- **H**: heuristic.
- **NE**: not established.

The minimum over enumerated attacks is **not** a lower bound against all attacks.

## Threat profiles
| Profile | Description |
|---|---|
| S1 | single UTXO, leaf undisclosed |
| S2 | key with ≥ 1 public signature |
| S3 | repeated or adaptive signing (RBF, abandoned txs, reorgs, recovery) |
| S4 | U = 1 … 2^40 keys (fixed- vs any-target) |
| S5 | UTXOs sharing keys or roots (keys, UTXOs, roots, revealed nodes and signatures counted separately) |
| S6 | attacker-influenced tree construction (**OUT-OF-SCOPE**) |
| S7 | quantum attacker vs conventional ECDSA/Schnorr outputs (outside BQS; BQS protects nothing there) |
