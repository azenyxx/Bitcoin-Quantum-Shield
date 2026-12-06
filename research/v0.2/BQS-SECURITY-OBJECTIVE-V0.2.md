# BQS Security Objective v0.2

Extends research/mathematics/SECURITY-DEFINITIONS-V0.7.md, which is unchanged. The objective is **not** lowered, replaced or reinterpreted.

## 1. Principal experiment `BQS-UNAUTH-SPEND_P(A; T, q_s)` for a lifecycle profile P ∈ {A1, A2, A3, A4}
1. **Oracles.** H_512 (SHA-512, with truncation to 320 bits for H320) and H_256 (SHA-256) are sampled as independent quantum-accessible random oracles (assumptions A-RO-SHA512, A-RO-SHA256, A-TRUNC). Every party, honest or adversarial, evaluates them through the oracle.
2. **Setup.** The challenger generates T ≤ 2^40 honest authorization commitments: keys from seeds with stated conditional min-entropy (A-ENT), honest trees (A-HONEST-TREE), witness-v3 programs. Public: roots, amounts, outpoints, all algorithms (Kerckhoffs).
3. **Profile-specific access.**

   | Profile | Adversary access |
   |---|---|
   | A1 | no signatures or disclosures |
   | A2 | for chosen targets, the leaf, pk, path and one signature on an owner-authorized transaction |
   | A3 | up to q_s classical signing queries per key (A-CLASSICAL-SIGN), including replacements and abandoned transactions |
   | A4 | A2/A3 with keys or roots shared across several UTXOs |

4. **Adversary.** Quantum, with oracle access. Precomputation is allowed and counted. No non-uniform advice (A-NO-ADVICE).
5. **Win.** The adversary outputs (i, tx, w) such that w passes the specification's witness-v3 rules for target i on BQSAM_v2(tx), and the owner never authorized tx. The adversary may choose any target (any-target). A fixed-target variant fixes i in advance.
6. **Advantage.** Adv_P(Q) = max over adversaries making at most Q total oracle queries of Pr[win].

## 2. Metric and query accounting (A-QUERY-MODEL)
- **Q** counts every oracle query: parallel queries are counted individually, so a k-parallel q-round algorithm makes Q = kq. Precomputation and final verification queries are included. Classical signing queries are counted separately as q_s.
- **QSEC-50 = log2 min{Q : Adv_P(Q) ≥ ½}.** Adv_P is non-decreasing in Q, so **Adv_P(2^128) < ½ is a sufficient acceptance condition for QSEC-50 ≥ 128.**
- **Physical resources (QRES)** — gates, depth, qubits, QRAM, error correction — are reported separately and never substituted for Q.
- **Unit discipline.** Grover iterations, oracle queries and reversible primitive evaluations are distinct units, and a figure in one is not reused as another (F-89, F-126).

## 3. Composition rule
- For each profile, Adv_P(2^128) ≤ Σ_j ε_j(2^128), where every ε_j is an **upper bound on success probability** at the same Q and with the same oracle accounting.
- Acceptance requires the sum to be **strictly below ½**. Unknown terms remain unknown and are never set to zero.
- Attack-cost estimates (lower bounds on attacker cost for specific attacks) cannot be added into this sum.

## 4. Stress envelope and multi-target models
- T ∈ {1, 2^10, 2^20, 2^30, 2^40} targets.
- Multi-target search applies to unkeyed common domains (H320 roots). Keyed or tweaked domains need a separate argument.
- Multi-user reduction losses are stated in advantage, never silently converted into exponents.

## 5. Two layers of assurance
- **Cryptographic security** is conditional on specification-conformant execution (A-SPEC-CONFORMANT).
- **Implementation correctness and deployment assurance** form a separate layer. A verifier deviation is **not** assumed to have negligible probability; it appears as an explicit, currently unbounded term (E_OTHER / PO-IMPL-*).

## 6. Exclusions
- Attacker-built trees (S6).
- Conventional ECDSA/Schnorr outputs (S7).
- Side channels.
- Non-uniform advice.
- Physical attacks.

## 7. Current status
**QSEC128-NOT-ESTABLISHED for every profile** (research/formal-verification/VERIFICATION-MAP-V0.1.md).
