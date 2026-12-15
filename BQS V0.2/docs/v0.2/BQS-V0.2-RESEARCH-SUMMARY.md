# BQS V0.2 — Research summary (H320 milestone)

**Experimental research. Not for real funds.**
- Restricted A1-R: conditional analytical qualification.
- Full BQS: QSEC128-NOT-ESTABLISHED.
- Machine-checked BQS cryptographic proofs: 0.

## What V0.2 shows
Under these conditions:
- SHA-512 and SHA-256 modelled as quantum random oracles;
- independent uniform 256-bit SK.seed and PK.seed per key (A-SEED-IND);
- one key preassigned per leaf;
- disjoint, non-reused trees;
- pre-disclosure (no key, leaf, authentication path, signature or internal node disclosed), seed-independent initial public/auxiliary data and topology (except data derived from the published roots), no oracle-dependent advice, and the specification-conformant verifier;

the BQS Native 320 commitment (H320) resists every adversary making Q = 2^128 total oracle queries, with success probability **≤ 6 × 10^-7**. This holds across a theoretical envelope of T ≤ 2^40 roots, depth ≤ 32 and up to 2^72 leaves.

A target-designated reduction transfers the bound to a restricted class of the canonical pre-disclosure A1 spend game.

## Main results (candidates pending independent review)
| Result | Content |
|---|---|
| Lemma T1 / Theorem MT-K | Hidden-input and multi-target QROM bounds; duplicate patterns handled through Π_K |
| Theorem T2 | Dependent Merkle forests under R1–R4, including the verifier's 33 queries |
| DS1–DS3 | Exact decomposition of shared SHA-512 and Q + 1 full-width simulation; key-generation overlap ≤ 2^-128 + 2^-136 + 2^-144 per key |
| Lemma K / Theorem E | Fourth-moment bound on SLH-DSA-SHA2-256s root collisions. Average conditional leaf min-entropy ≥ 369.80 bits (369 certified; C = 274,943, static inventory). The pointwise worst case is 256 bits, so averaging is necessary |
| Integrated theorem | ε_domain + ε_duplicate + ε_collision + (√ε_ref + 2Q′√π_avg)², each penalty paid once |
| Model V7 | 50/50 scenarios ≤ ⅛ in exact arithmetic; 107/107 checks; limiting term ε_ref |
| A1-R | Accepted spend ⇒ accepted H320 opening (checked before the signature); Adv ≤ 6 × 10^-7 for G_A1[𝒜] |
| FV architecture V0.2-R1 | Proof Context Digests; pinned registries; external pinned trust policy; strict JSON. Regression 87/87 and 74/74 |

## What V0.2 does not show
- Complete 128-bit BQS authorization security.
- Post-disclosure (A2–A4) security.
- Production quantum resistance.
- Formal machine-checked proofs.
- Real-SHA-2 equivalence to a random oracle.
- A qualified seed source.
- Consensus enforcement of witness v3.
- Physical attack costs.
- Security for 256-bit master-seed derivation, key reuse or shared subtrees.

## Reproduce
See `docs/v0.2/REPRODUCTION-GUIDE-V0.2.md`. Each check is a single standard-library Python command, run with `-B`.

## Collaboration
Independent review of CP2A–CP3A is the next step. Especially welcome:
- MT-K and its Π_K argument;
- Lemma K and the averaged hybrid;
- the A1-R mapping;
- an A2 (post-disclosure) model.
