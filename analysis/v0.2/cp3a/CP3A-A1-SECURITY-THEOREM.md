# CP3A — Target-designated A1 reduction and conditional A1 theorem

## Shared assumption set 𝒜
1. A-RO-SHA512 and A-RO-SHA256 (independent).
2. P = A-SEED-IND with one preassigned key per leaf (K = L).
3. Every leaf is an actual BQS-320 key leaf.
4. R1: disjoint trees, no shared subtrees. R2: no key or leaf reuse. R3 and pre-disclosure: no signatures, pk, leaves, paths or internal nodes revealed.
5. Public and auxiliary data are seed-independent except through the roots (F-V02-022).
6. A-NO-ADVICE.
7. A-QUERY-MODEL with a total budget Q.
8. The verifier is the specification rule.

Call this restricted canonical class **G_A1[𝒜]**: it is G_A1 restricted to these assumptions.

## Canonical acceptance predicate (F-V02-032)
The adversary outputs (i, tx, w).

The challenger takes **TxOut_i from its own canonical UTXO data**: scriptPubKey `OP_3 0x28 ρ_i` and amount. Win requires all of the following:
- an input index j such that tx.inputs[j].prevout equals outpoint_i (if several inputs match, every one must pass; one suffices for the argument below);
- the witness of input j is w;
- spent[j] = TxOut_i;
- `verify_input_any(cfg, tx, spent, j)` accepts.

Static code facts (`crates/bqs-native/src/lib.rs`; checked by cp3a_evidence.py; static, not instrumented):
1. **(C1) Dispatch.** `verify_input_any` reads `spent[j].script`. For (len 42, byte 0x28) it calls `verify_input_320` → `verify_input_320_core`. The BQS-320 rule is therefore selected by the canonical scriptPubKey, not by adversarial data.
2. **(C2) Target binding.** The core sets spk = `spent[idx].script`, which is ρ_i from the challenger.
3. **(C3) Opening check.** The core checks ctrl[0] = 0xb3 and depth ≤ 32, computes v₀ = leaf_hash_320(0xb3, leaf) and the branch chain, and returns `CommitmentMismatch` unless v_m = spk[2..42]. This happens **before** `parse_leaf` and `pq::verify`.

## Theorem A1-INC (logical event inclusion)
For a specification-conformant verifier, in **any** lifecycle state (before or after disclosure):

if (i, tx, w) wins, then (i, (w[2][0], w[1], w[2][1..] split into 40-byte chunks)) is an opening the CP2C/EXP-H320 opening verifier accepts for ρ_i.

*Proof.* By C1 and C2 the core is run with spk = OP_3 0x28 ρ_i. Acceptance implies C3 passed. The extracted tuple is an element of the CP2C opening language: ver = 0xb3, ℓ = w[1] (any bytes), and m ≤ 32 chunks. The CP2C verifier computes the same v_m = ρ_i. ∎

**The reduction B.**
- B runs A unchanged, with the same oracles, seeds and public data, and passes through A's queries.
- On output (i, tx, w), B outputs the tuple above. It **reads w directly**, uses the index i designated by A, and does no search over inputs.
- B makes **no additional queries**. The ≤ 33 opening-verification queries are those of the EXP-H320 win check, already in Q′ = Q + 34.
- Txctx, BQSAM and signature-verification queries belong to the A1 challenger's win check. They are not needed by B, and counting them in Q, as UNAUTH_A1 does, is only conservative.

## Theorem A1-COND (quantitative, conditional)
Under 𝒜, the A1 game and EXP-H320 run on one probability space (G_A1[𝒜] is an instance of EXP-H320 with B as the adversary). Hence:

**Pr[Win_A1] ≤ Pr[Win_EXP-H320] ≤ ε_domain + ε_dup + ε_coll + (√ε_ref + 2Q′√π_avg)².**

At Q = 2^128, T ≤ 2^40, d ≤ 32, L ≤ T·2^d and K = L, frozen V7 gives a maximum ≈ 5.98654574 × 10^-7 (C ≤ 2^20). cp3a_evidence.py certifies, in exact rational arithmetic:

**Adv_{A1-R}(2^128) = Adv_{G_A1[𝒜]}(2^128) ≤ 6 × 10^-7 < ⅛ < ½.**

So QSEC-50 ≥ 128 holds **for the canonical A1 objective restricted to G_A1[𝒜]**, in the random-oracle model. This is a conditional theorem.

It is **not** any of the following:
- canonical A1 for all entropy policies P or all topologies;
- the deployed implementation;
- post-disclosure (A2+) security;
- full BQS.

The 369-bit average predictability, the 320-bit width, the 128-bit query bound and physical attack cost are **distinct quantities**. Only the third is claimed here, and only within 𝒜.

## Logical inclusion versus quantitative applicability (F-V02-035)
| Layer | Status |
|---|---|
| Logical inclusion (A1-INC) | Holds for **any** state of a conformant verifier, including after disclosure |
| Pre-disclosure probability bound (A1-COND) | Holds **only** under 𝒜. After disclosure the opening is known; inclusion still holds, but the CP2F bound does not apply |
| Implementation-conformance assurance | PO-IMPL-001 is empirical. Deviations are ε_impl: unknown, not zero |
| Real Bitcoin consensus | Not applicable. Witness version 3 is undefined, so outputs are currently anyone-can-spend, and 0xbb is OP_SUCCESS187. ε_consensus is unbounded today; L4 is BLOCKED |

## Event composition (G4)
Taxonomy from G_A1:
- **E_OPEN** (alternative opening or hidden-input preimage) and the opening-recovery branch of E_KEY: every *winning* instance yields an accepted opening, so they are covered by Win_EXP-H320. They are **not added again**.
- **E_KEY** (seed recovery that leads to signing): any resulting *spend* is in Win_EXP-H320. **Standalone** key recovery that does not spend is **not** bounded (PO-KEY-001 open; F-126).
- **E_LEAK**: outside the game. It is an unknown term ε_leak, **not zero**.
- **E_OTHER**: implementation or consensus deviation, ε_impl plus ε_consensus. Unknown, not zero.

**Deployed (not a theorem):** Adv_deployed ≤ Bound(𝒜) + ε_seed + ε_leak + ε_impl + ε_RO-gap + ε_consensus. Every ε here is currently unbounded.

**Assurance layers** (kept distinct):
1. Conditional cryptographic security of the ideal experiment: **established (candidate)**.
2. Seed-source assurance: open.
3. Leakage-model assurance: open.
4. Verifier conformance: empirical.
5. Deployment and consensus assurance: blocked.
