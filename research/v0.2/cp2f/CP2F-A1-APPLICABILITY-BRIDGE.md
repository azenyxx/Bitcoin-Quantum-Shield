# CP2F — Restricted A1 applicability bridge

This is a bounded bridge, not A1 qualification. PO-A1-001 and PO-A1-002 are **not** closed.

## Restricted experiment A1-R
A1-R is EXP-H320 with these additions:
- The T honest roots are the programs of T unspent native BQS-320 outputs: `OP_3 OP_PUSH40 ρ_τ`, 42 bytes.
- The adversary may see the funding transactions (class (ii) data) and makes ≤ Q total oracle queries.
- **Pre-disclosure:** the honest party has never signed, broadcast a spend of, or revealed any key, leaf, path or internal node.
- The verifier is the specification-conformant BQS-320 rule (`verify_input_320_core`, `crates/bqs-native/src/lib.rs` l.~289–312), selected by `verify_input_any` for 40-byte programs.
- E_spend means the adversary outputs (tx, spent) in which some input spending an honest output is accepted.

## Lemma A1-R-INC: E_spend ⊆ E_open
From the code, acceptance requires all of the following, **in this order and before any signature check**:
1. The witness has exactly 3 items (sig, leaf, ctrl) and a total size ≤ 33,000 bytes.
2. ctrl[0] = 0xb3 and depth m = (|ctrl| − 1)/40 ≤ 32.
3. v₀ = leaf_hash_320(0xb3, leaf), and v_j = branch_320(v_{j−1}, c_j).
4. v_m = spk[2..42] = ρ_τ. Otherwise the result is `CommitmentMismatch`.

So (τ, (0xb3, leaf, c_1..c_m)) is an opening in the CP2C language that the opening verifier accepts. The CP2C language allows any ℓ, so it is a superset.

A reduction B runs the spend adversary unchanged and extracts that opening, with no oracle queries beyond the ≤ 33 of the opening verifier (already in Q′). Hence:

**Pr_{A1-R}[E_spend] ≤ Pr[Win_commitment] ≤ ≈ 5.98 × 10^-7** at the stress envelope (CP2F theorem).

**No separate key-recovery term is added.** Any successful spend, including one obtained after seed search, is an accepted opening. The integrated theorem already bounds every Q-query adversary, with full SHA-256 and non-commitment SHA-512 given as auxiliary information. E_KEY as a standalone event (learning SK.seed without spending) is not bounded here.

## Dependencies and exclusions
| Item | Role |
|---|---|
| Signature verification | **Not used.** It is an extra conjunct that only shrinks E_spend. SLH-DSA EUF-CMA is irrelevant pre-disclosure. |
| Implementation conformance | The Rust verifier must equal the specification: PO-IMPL-001, empirical only. FFI and context identity: PO-IMPL-002. |
| Leakage or disclosure | **Excluded.** A prior sibling spend reveals a leaf and internal nodes (violates R3). Mempool exposure of the honest spend is A2. |
| Key and subtree reuse | **Excluded** (R1/R2, SP-6). This is T2-DUP. |
| Transaction binding (BQSAM v2, txctx) | Not needed for inclusion in A1-R. Needed for A2+ (post-broadcast replacement). |
| Seeds | A-SEED-IND (CP2F seed policy). Not enforced (F-V02-027). |

## Cases where the inclusion fails, or the bridge does not apply
1. Any disclosure: a published pk, leaf or path, a sibling spend, or a broadcast honest spend.
2. Key or leaf reuse across UTXOs, or shared subtrees.
3. A verifier that is not conformant, or any spend path other than the 40-byte BQS-320 rule. Examples: 32-byte BQS-256-REFERENCE outputs, non-native scripts, or `cfg.enabled` semantics.
4. **Real Bitcoin consensus today.** Witness version 3 programs are not defined by consensus, and byte 0xbb is OP_SUCCESS187 on real tapscript nodes. On real nodes such an output is not protected by this rule at all. The bridge holds only for the specification harness. L4 is BLOCKED.
5. Seed models other than A-SEED-IND, such as model B or a single DRBG instantiation.
6. Real SHA-2 behaving differently from the random-oracle idealization.
