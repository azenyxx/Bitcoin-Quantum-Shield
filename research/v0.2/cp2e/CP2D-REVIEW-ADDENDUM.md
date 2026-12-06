# CP2D review addendum (F-V02-021, 022, 024, 025; 023 is in CP2E)
CP2D artifacts are unchanged; this addendum supersedes nothing silently.

## F-V02-021 — DS2 register routing
**Clarification.** In CP2D step 2.3, the "routed target" is the fixed physical 320-bit target register: w[0:320] when c = 1, or the swapped-in zero scratch register s when c = 0.

**Simpler equivalent construction (valid).** Here w = (w_lo: 320 bits, w_hi: 192 bits) and v = H_L(z_dum) is obtained by one classical query.
1. Compute c = [z ∈ D_L ∪ D_B].
2. Compute z′ = (c ? z : z_dum).
3. Query O_{H_LB} on |z′, w_lo⟩.
4. If c = 0, XOR the classical constant v into w_lo.
5. If c = 1, XOR g(z) into w_hi. If c = 0, XOR h_O(z) into w.
6. Uncompute z′, then c.

Check:
- For c = 0: w_lo gets H_LB(z_dum) ⊕ v = 0 and then h_O(z). Every ancilla returns to 0.
- For c = 1: w gets H(z).

The map equals O_H on every basis state. There is no swap, and the **Q + 1 overhead is preserved**.

## F-V02-022 — Independence of seed generation and auxiliary data
The REAL-to-IDEAL coupling and CP2E need all of the following:
1. All seed-generation randomness (every SK.seed, SK.prf and PK.seed) is jointly independent of SHA-256, of SHA-512 and of r₀.
2. Admissible initial auxiliary data (class (i)) is independent of the seeds and the oracles.
3. Class (ii) data is computed only from roots and independent data.
4. Any rejection or retry in seed generation depends **only** on fresh seed randomness, never on oracle outputs.
   - With at most A attempts per key, each rejecting with probability ≤ δ, the output law is the conditioned law. Predictability rises by at most a factor 1/(1−δ); the A-PKSEED probabilities rise likewise; and failure after A attempts has probability ≤ δ^A, which is added to the bound.
   - Without-replacement PK.seed sampling (CP2E §7) leaves every marginal exactly uniform.

## F-V02-023
Addressed by CP2E-AVERAGE-PREDICTABILITY-TRANSFER.md. The pointwise route is unattainable, since s_worst = 256.

## F-V02-024 — 2Q-wise independent replacement: withdrawn
The CP2D remark (DS2 cost note) is **withdrawn**. In the joint experiment, h_O is also evaluated classically by honest key generation (about L·C points) and is part of r. Zhandry's 2Q-wise result covers one algorithm's Q queries to a function used nowhere else, so its validity for the full joint keygen-and-auxiliary-information experiment is not proven. No CP2D or CP2E bound depended on the remark.

## F-V02-025 — Query units
| Symbol | Meaning |
|---|---|
| Q | Adversarial queries to full SHA-512 |
| Q + 1 | Simulated queries to the commitment oracles H_LB made by the DS2 simulator |
| Q′ = Q + 34 = (Q + 1) + 33 | CP2C's total, including the verifier's ≤ 33 queries |

"Bound_CP2C(Q+34)" in CP2D means CP2C evaluated at Q′ = Q + 34. Verified: cp2d_eval.py l.24 sets QP = Q + 1 + 33 and uses it as Q′. **The verifier overhead is not counted twice**, and CP2D's numbers stand.
