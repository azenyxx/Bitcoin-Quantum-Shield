# CP2D — Domain separation of the shared SHA-512 oracle (PO-H320-006)

**Status:** candidate, pending independent review. No status promotion. **Idealization A-RO-SHA512:** SHA-512 is a uniformly random function H : 𝓜 → {0,1}^512 on a finite message set 𝓜 (messages up to the maximum length). A-RO-SHA256 is an independent idealization for SHA-256.

## Lemma DS1 (exact decomposition)
Let D_L, D_B, D_O be a partition of 𝓜 (D_O = 𝓜 ∖ (D_L ∪ D_B)). Define:
- H_L = H|_{D_L} truncated to bits [0, 320);
- H_B = H|_{D_B} truncated to bits [0, 320);
- g = H|_{D_L ∪ D_B} restricted to bits [320, 512);
- h_O = H|_{D_O}.

Then **H_L, H_B, g and h_O are mutually independent uniformly random functions**, and H is recovered from them bijectively.

*Proof.* H is a uniform element of the product ∏_{z∈𝓜} {0,1}^512 = ∏_z ({0,1}^320 × {0,1}^192). The four functions are the images of H under the projections onto disjoint coordinate blocks of this product. Projections of a uniform element onto disjoint blocks are independent and uniform, and the map is a bijection. ∎

## Lemma DS2 (exact quantum simulation of full-width access)
Let H_LB denote the CP2C oracle pair (H_L, H_B), viewed as one function on the disjoint union D_L ⊔ D_B. A query to either domain counts as one query, consistent with CP2C's sequential count.

**Claim.** For every quantum algorithm A making Q queries to O_H, |z,w⟩ ↦ |z, w ⊕ H(z)⟩ with w ∈ {0,1}^512, there is a simulator S^{H_LB} that, given g and h_O as part of its own randomness, makes **exactly Q + 1** queries to O_{H_LB} and reproduces A's final state exactly.

*Construction.*
1. Fix z_dum ∈ D_L. Make one **classical** query to obtain v = H_L(z_dum).
2. For each query of A on |z, w⟩:
   1. Compute the class bit c = [z ∈ D_L ∪ D_B] into an ancilla. This is a prefix test: oracle-free and reversible.
   2. Compute z′ = z if c = 1, and z′ = z_dum otherwise, into a fresh register.
   3. Swap w[0:320] with a zeroed scratch register s when c = 0.
   4. Query O_{H_LB} once on (z′, the routed target).
   5. If c = 0, XOR v into s, restoring s = 0, and undo the swap.
   6. XOR g(z) into w[320:512] if c = 1. XOR h_O(z) into w if c = 0. These are oracle-free, since S holds g and h_O.
   7. Uncompute z′ and c.

*Check.*
- For c = 1: w ⊕= (H_LB(z), g(z)) = H(z).
- For c = 0: w ⊕= h_O(z) = H(z), and every ancilla returns to 0.

The overall map equals O_H on every basis state, so it is the same unitary. By DS1, (H_LB, g, h_O) has the joint distribution of the decomposition of a uniform H. This holds for superposition queries across domain boundaries and for full 512-bit outputs (the 192 tail bits come from g). ∎

**Cost.** +1 query in total, from the dummy-point query; no per-query overhead. If computational efficiency matters, g and h_O can be replaced by 2Q-wise independent functions (standard, Zhandry). The query bounds here do not depend on that.

## Lemma DS3 (keygen overlap; per-key event)
**Assumption A-PKSEED.** For each key, Pr[PK.seed[0:16] = p_L] ≤ 2^-128, Pr[PK.seed[0:18] = p_B] ≤ 2^-144, and Pr[PK.seed[0:17] = p_tx] ≤ 2^-136. Uniform 256-bit PK.seed gives equality in each case.

Every keygen SHA-512 message begins with PK.seed (inventory), and |p| ≤ 18 < 32. So **some keygen call of that key lies in a BQS domain iff Ov_key := {PK.seed begins with p_L, p_B or p_tx}**. The three events are disjoint (different first bytes), hence:

**Pr[Ov_key] ≤ 2^-128 + 2^-144 + 2^-136.** The commitment-only part is 2^-128 + 2^-144.

- One event per **key** covers **all** of that key's keygen calls. It is not multiplied by the number of calls.
- Repeated keygens with the same seed are the same event.
- Over K distinct keys: Pr[Ov] ≤ K·(2^-128 + 2^-144 + 2^-136).
- K counts keys. It is distinct from T (roots) and L (leaves); in a one-key-per-leaf design, K = L.
- **Signing-time SHA-512** (H_msg and MGF1 begin with R; PRF_msg uses HMAC pads) is absent in A1. It needs a separate argument for A2+.
