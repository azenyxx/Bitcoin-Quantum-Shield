# Multi-User Security v0.5

HK22 contains **no multi-user theorem** (extract: NOT PRESENT). The figures below are derived.

1. **Probability loss vs exponent loss.** The standard guessing hybrid for U independent keys gives Adv_MU ≤ U·Adv_SU, a factor-U probability loss. For a bound of the form c·q^α/2^n, this costs log2 U / α bits of query exponent.
2. **Reduction terms with linear query dependence** (α = 1; HK22 Lemma 3 form 12q/2^128; CONDITIONAL). Table: log2 q at which the bound reaches 1/2.

| bound | U=2^0 | U=2^10 | U=2^20 | U=2^30 | U=2^40 |
|---|---|---|---|---|---|
| SM-UD single term c=12 | 123.415 | 113.415 | 103.415 | 93.415 | 83.415 |
| SM-UD x w=16 (HK22 Thm 3) c=192 | 119.415 | 109.415 | 99.415 | 89.415 | 79.415 |
| SM-UD x (w-2)=14 (EasyCrypt) c=168 | 119.608 | 109.608 | 99.608 | 89.608 | 79.608 |
| illustrative α = 2, n = 256 (HYPOTHETICAL) | 127.500 | 122.500 | 117.500 | 112.500 | 107.500 |

3. **Attacks vs guarantees.**
   - SLH-DSA H_msg, F, H and T all take PK.seed (and H_msg also takes PK.root) as input. A quantum query therefore tests a candidate against **one** key and one tweak. For idealized search the any-target success over U keys is the average per-key density, so **attack-cost estimates do not drop with U** (fixed vs any target coincide). Independent public seeds and keys are required for this.
   - **Shared keys** across UTXOs pool signing histories: the FORS q is the total number of signatures under that key.
   - **Shared or reused commitments**, and revealed intermediate nodes, add to the H320 target count T. H320 is unkeyed, so multi-target applies with a loss of ½·log2 T.
   - **Adversarial target selection** among U users gives no gain in the idealized per-key-bound model. It does inherit the reduction's log2 U / α loss.
4. **Total vs per-user signing queries.** FORS risk depends on signatures **per key**. With Q total signatures spread over U keys, each key has about Q/U (FORS-CONDITIONAL-HISTORY-ANALYSIS).
5. **Status.** Reduction-based multi-user guarantee: NOT ESTABLISHED (single-user bound already below target). Generic attack estimates: unchanged by U for keyed functions. Illustrative models remain HYPOTHETICAL.
