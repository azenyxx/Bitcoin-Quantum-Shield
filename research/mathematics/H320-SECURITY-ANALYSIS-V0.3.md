# H320 Commitment Security v0.3

## Definitions (STATIC SOURCE REVIEW, crates/bqs-native/src/lib.rs)
- `h320(tag, data) = SHA-512(len(tag) ‖ tag ‖ data)[0..40]`
- Leaf: `h320("BQS-320/leaf/v1", ver ‖ CompactSize(|script|) ‖ script)`, with leaf script `0x01 ‖ alg ‖ 0x40 ‖ pk(64) ‖ 0xbb`, version 0xb3.
- Branch: `h320("BQS-320/branch/v1", min(a,b) ‖ max(a,b))`. Children are sorted, so positional information is not committed. Depth ≤ 32.
- Program: `OP_3 0x28 ‖ root(40)`.
- Domain separation is by distinct length-prefixed tags. The leaf framing is prefix-free (CompactSize length). Branch input is exactly 80 bytes; leaf input is ≥ 1 + 1 + 68 bytes. Leaf/branch confusion needs a cross-tag SHA-512 collision.

## Generic exponents (idealized; MODEL-OUTPUT.md)
- Preimage (fixed or multi-target, A side): (n − log2 T)/2. For n = 320: **160, 155, 150, 145, 140** for T = 1 … 2^40 (CP6 table reproduced exactly).
  - With success 1/2 and constants, single target: 158.65.
  - T counts the roots **plus every publicly revealed intermediate node**, because a forged path may attach at any revealed node.
  - The multi-target speedup assumes a quantum membership oracle over T targets. Without QRAM that oracle costs ≥ O(T) gates per query, so the 140 figure is optimistic for the attacker (H).
- Collision: n/3 = **106.67** (BHT; needs about 2^106.67 quantum-accessible memory). Classical 160.

## Is collision resistance needed?
| Profile | Collision useful? | Reason |
|---|---|---|
| S1–S5 (honest tree) | **No** | A spend needs a leaf (with an attacker key) whose path folds into an **existing honest** root or revealed node. That is a second-preimage or preimage-type problem against fixed targets. A collision between two attacker-chosen values matches no honest target |
| S6 (attacker builds or co-builds the tree, chooses leaves) | **Yes** | An attacker can commit to a colliding pair and later open the "other" leaf. **OUT-OF-SCOPE.** Multi-party tree construction must not be supported without collision-resistant commitments (106.67 < 128) |

- **Known leaf disclosure.** A revealed leaf holds an honest public key and is useless without the secret key. Revealed leaves and paths enlarge T.
- **Root reuse** across UTXOs adds no targets beyond distinct roots.
- **Assumption.** Honest generation of all leaves and branches (no attacker-supplied subtrees).
- **Conditional verdict (S1/S2 commitment term).** If H320 is modelled as a random function, the generic quantum preimage query lower bound of order 2^(n/2) applies. That bound is an upstream result we did **not** retrieve (UNVERIFIED citation), so the term is QUALIFIED-CONDITIONAL at about 140 bits for T ≤ 2^40.
