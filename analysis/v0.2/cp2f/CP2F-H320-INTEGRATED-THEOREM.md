# CP2F — Integrated conditional H320 commitment theorem

Status: candidate, pending independent review. It composes the CP2A–CP2E candidates and their addenda. This is not full BQS qualification, and **QSEC128-NOT-ESTABLISHED is unchanged**.

## 1. Experiment EXP-H320 (one consistent experiment)

**Oracles**
- H = SHA-512 and h₂₅₆ = SHA-256 are independent uniform random functions (A-RO-SHA512, A-RO-SHA256).
- The actual messages are used: H320 leaf, branch and txctx domains; SLH-DSA keygen F, PRF, H and T_l.

**Honest forest**
- T disjoint trees (R1), built by `merkle_320` over L committed leaves. B = Σ(n_τ − 1) and N = L + B.
- Each leaf is the actual serialization 0xb3 ‖ 0x44 ‖ 0x01 ‖ 0x02 ‖ 0x40 ‖ PK.seed ‖ PK.root ‖ 0xbb of an SLH-DSA-SHA2-256s key from `slh_keygen_internal`.
- K is the number of keys generated. With one key per committed leaf, K = L; more generally L ≤ K.

**Seeds**
- A-SEED-IND, as specified in CP2F-SEED-POLICY-REQUIREMENTS.md.
- Each key's SK.seed and PK.seed are independent and uniform, and jointly independent of (H, h₂₅₆), of the other keys and of r₀.

**Adversary information**
- **Admissible:** r₀ (class (i)), topology, the roots ρ⃗, and class (ii) data computed from roots plus independent data.
- **Not given:** any leaf, any public key, any internal node or path (R3; pre-disclosure), and any oracle-dependent advice (A-NO-ADVICE).

**Adversary**
- Any quantum algorithm with at most **Q** queries **in total** across H and h₂₅₆, made sequentially (A-QUERY-MODEL: parallel queries are counted individually).
- Computation other than queries is unbounded.

**Win**
- Output (τ, opening) that the H320 opening verifier (CP2C language: ver = 0xb3, any ℓ, m ≤ 32) accepts for ρ_τ.

## 2. Theorem (integrated)

For every such adversary:

**Pr[Win_commitment] ≤ ε_domain + ε_duplicate + ε_collision + (√ε_ref + 2Q′√π_avg)²**, where:

| Term | Value |
|---|---|
| ε_domain | K·(2^-128 + 2^-136 + 2^-144) |
| ε_duplicate | L(L−1)/2^257 |
| ε_collision | N(N−1)/(2M), with M = 2^320 |
| ε_ref | T·(Q′√(10/M) + 1/√M)² |
| Q′ | Q + 34 |
| π_avg | ≤ L·Pred_avg + 2B/M² |
| Pred_avg | ≤ ((C+2)(2C+3)(3C+4))^{1/4}/2^384, with C = 274,943 |

The bound is an **upper bound on the success of every adversary in the model**, not a measure of particular attacks. That includes adversaries that run key search, recover genuine openings, find alternative openings, merge into internal nodes or open across trees.

## 3. Proof (composition of games; each penalty is paid exactly once)

| Step | Game change | Cost | Source |
|---|---|---|---|
| G0 → G1 | Draw the L committed PK.seeds **without replacement**. Everything else is a deterministic function of the seeds plus independent randomness. | statistical distance ≤ L(L−1)/2^257 = **ε_duplicate** | CP2E §7 |
| G1 → G2 | Answer keygen SHA-512 calls in D_L ∪ D_B ∪ D_tx with an independent h*. The games are identical off Ov. In G1 each PK.seed marginal is still uniform, so DS3 applies per key. | **ε_domain** (union bound over K keys) | CP2D DS3 |
| G2 → G3 | DS2 exact simulation, with the F-V02-021 variant. A's Q_512 ≤ Q SHA-512 queries become ≤ Q + 1 H_LB queries. SHA-256, g, h_O and h* become part of r. | **0** (same unitary) | CP2D DS1–DS2 |
| G3 | CP2C P → P*: honest node-label collision coupling. | **ε_collision** | CP2C Step 2 |
| G3 (P*) | Averaged hybrid against the reference world, with the verifier's ≤ 33 queries included, so Q′ = (Q + 1) + 33. | (√ε_ref + 2Q′√π_avg)² | CP2C Steps 4–5; CP2E T2-avg |
| π_avg | Union bound. Then Pred_avg(ℓ_i \| r) = Pred_avg(ℓ_i \| R), because (p_i, a_i) is independent of the non-R parts of r. Theorem E (fourth moment, Lemma K) gives the value. | — | CP2E §5 |

**Preconditions checked for each lemma in this one experiment**
- **CP2C R2** (pairwise-distinct leaves, probability 1) holds in G1 onward, because the PK.seeds are distinct.
- **R4** (leaves and r independent of H_LB) holds in G2 onward, because keygen touches only h₂₅₆, H outside the BQS domains, and h*.
- **R1 and R3** are assumptions of the experiment.
- **Lemma K** needs a uniform keygen oracle and a fixed p. Both hold in G2/G3, since h* is uniform.
- **ε_ref** holds for every fixed (ρ⃗, r), because H̃ is independent of r.

**Query units (F-V02-025, F-V02-029)**
- Q is the single total budget. The proof charges only SHA-512 queries (Q_512 ≤ Q), since SHA-256 is given to the adversary entirely as auxiliary information.
- Using Q in place of Q_512 is a conservative overcount by Q_256 ≥ 0, and every term is nondecreasing in Q′.
- Neither the +1 dummy query nor the 33 verifier queries is counted twice.

**Penalty audit**
- ε_duplicate, ε_domain and ε_collision each appear once, at distinct game hops.
- No penalty is conditioned on a good event.
- **ε_domain is not double-counted with ε_duplicate:** the duplicate hop changes only the joint law of the PK.seeds, and the domain bound uses only per-key marginals.
- The worst-case (pointwise) entropy is **not** used anywhere; it is exactly 256 bits and would fail.

## 4. Numbers (bqs_qsec_models_v7.py)

Q = 2^128, T ∈ {1, 2^10, 2^20, 2^30, 2^40}, d ∈ {0, 1, 8, 16, 32}, with full forests L = T·2^d. Every term is nondecreasing in (T, L, B, K), so L = T·2^d is the worst case of "L up to T·2^d".

- **All 50 cells (2 C-values × 25) meet ⅛**, decided in exact rational arithmetic.
- The maximum is at T = 2^40, d = 32: **≈ 5.976 × 10^-7 ≈ 2^-20.67**. The limiting term is ε_ref inside the hybrid term.
- The certified predictability is s_avg ≥ **369** bits (actual C) and ≥ **368** bits (C ≤ 2^20).

## 5. What is not claimed
- Real SHA-2 security, beyond the random-oracle idealization.
- That the implementation enforces A-SEED-IND (F-V02-027).
- T2-DUP: intentional reuse and shared subtrees are excluded by R1/R2.
- Any post-disclosure or signing-time security.
- Full A1 qualification or full BQS qualification.
