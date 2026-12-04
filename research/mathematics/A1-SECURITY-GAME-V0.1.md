# A1 Pre-Disclosure Authorization Security Game v0.1

All targets in this research are **synthetic**. No real targets or wallet material are used.

## Primary game G_A1(T, q)
1. **Oracle.** H = SHA-512 is modelled as a quantum random oracle (QROM). H320(tag, d) = H(len(tag) ‖ tag ‖ d)[0..40], with tags `BQS-320/leaf/v1` and `BQS-320/branch/v1` (crates/bqs-native/src/lib.rs:224–233). Assumption **A-DS**: the leaf and branch domains behave as oracles independent of SLH-DSA's SHA-512 uses (H, T_l, H_msg) and of txctx. The basis is distinct length-prefixed tags; this is not proven.
2. **Honest key generation**, for i = 1..T:
   - (SK.seed_i, SK.prf_i, PK.seed_i) ← entropy policy P (KEY-ENTROPY-ANALYSIS-V0.1); n = 32 bytes each.
   - pk_i = (PK.seed_i, PK.root_i) per FIPS 205 keygen (`keygen_from_seeds`, crates/bqs-pqcrypto/src/lib.rs:66).
3. **Honest commitment.**
   - leaf_i = H320(leaf tag, ver ‖ compactsize ‖ script_i), where script_i is the 68-byte template containing pk_i.
   - The tree has L_i ≥ 1 honest leaves and depth d_i ≤ 32 (MAX_DEPTH_320). Branch = H320(branch tag, sorted pair).
   - root_i goes into the output `OP_3 0x28 root_i`.
   - Every leaf and sibling is honest, and no tree node is attacker-chosen (multi-party construction is excluded).
4. **Public information.** root_1..T, amounts, outpoints, all algorithms, tags, the policy P and its derivation functions (Kerckhoffs). No pk, leaf, sibling, path, signature or seed of any target has been disclosed.
5. **Adversary.**
   - Quantum oracle access to H. Total budget q queries, including any target-independent precomputation; non-uniform advice is **excluded**.
   - The oracle is fixed before targets are generated. The adversary sees all T roots at once and may attack any of them (any-target).
   - No signing queries and no disclosure queries.
6. **Win (unauthorized spend).** The adversary outputs (i, tx, w) such that w = [sig, leaf_script, control] passes the BQS v3 verification rules for UTXO i on BQSAM_v2(tx). The owner authorized nothing, so every accepting output is unauthorized.
7. **Measure.** Adv_A1(T, q) = Pr[win]. The objective is Adv_A1(T, 2^128) < ½ (QSEC-50 ≥ 128).

## Case taxonomy (§4)
| # | Target model | Treatment |
|---|---|---|
| 1 | Independent uniform targets | Setting of standard multi-target preimage theorems. **Not** the honest case |
| 2 | Targets = H(hidden input) | The honest single-leaf case. Needs a transfer argument (gap G2) |
| 3 | Roots from multi-level dependent hashing | Honest multi-leaf trees. Needs a chain/tree argument (gap G3) |
| 4 | Reused roots | Excluded from the primary game. Equivalent to one target with several UTXOs; any disclosure moves all of them to A2 |
| 5 | Disclosed siblings / intermediate nodes | Excluded. Each node whose path to the root is public becomes an extra target, so T grows |
| 6 | Known wallet metadata / derivation info | Included via conditional min-entropy H∞(· \| metadata) (KEY-ENTROPY-ANALYSIS) |

## Exhaustive event lemma (mathematically derived; spec-conformant verifier)
If the adversary wins, at least one of the following holds:
- **E_OPEN.** The witness differs from the honest opening somewhere along the path. Take the highest node where the adversary's hash input differs from the honest input while the outputs agree, which must happen at the latest at the root. That gives x′ ≠ x with H320(x′) = H320(x) for a **hidden** honest input x, i.e. a preimage of a hidden-input target. Alternatively, the adversary outputs honest hidden sibling values it was never shown.
- **E_KEY.** The witness contains the honest leaf, so it contains pk_i, which is hidden in A1. Then either the adversary recovered seeds that yield root_i (then it can sign), or it recovered pk_i by inverting H320. The latter is an E_OPEN-type event (recovery of the original opening).
- **E_LEAK.** Hidden values were obtained outside the game (side channel, metadata, backup).
- **E_OTHER.** The verifier accepts a witness outside the specification (an implementation or consensus deviation).

**Consequence.** In the primary game, **SLH-DSA unforgeability is not needed for A1.** Any signature-based forgery first requires pk_i, and in A1 pk_i is only available through E_OPEN or E_KEY. This does **not** transfer to A2–A4, where pk is public.
