# BQS Composition Security v0.3

Profile (unchanged): H320 = Trunc320(SHA-512) with tags; BQSAM v2; SLH-DSA-SHA2-256s.

**Adv_BQS ≤ Adv_SIGNATURE + Adv_COMMITMENT + Adv_BINDING + Adv_OTHER**, all at one quantum-query budget.

| Term | Basis | Status at 2^128 queries, success ½ |
|---|---|---|
| SIGNATURE | HK22 Thm 3 / 2024/910 Thm 4 mapped (SLH-DSA-THEOREM-MAPPING). ITSR and DSPR conjectured; SHA-2 instantiation assumed; quantum lifting of the formal proof OPEN; the reduction's SM-UD term alone exceeds ½ at 2^123.4 | **UNKNOWN** (no bound ≤ ½ derivable) |
| COMMITMENT | H320 modelled as a random oracle (assumption; no reduction for Trunc320(SHA-512)). Generic idealized: honest-root preimage / fixed-target second preimage 158.65 (T = 1) … 138.65 (T = 2^40) iterations at success ½. Collisions (generic quantum about 2^(320/3) = 2^106.7 queries plus large memory) matter only for adversarial construction (S6, out of scope). Multiple or reused roots and revealed intermediate nodes count toward T | **CONDITIONAL** generic estimate. Not an advantage bound at a common budget (attack-cost metric) |
| BINDING | BQSAM v2 is injective on the canonical bound-field projection (F-95, mathematically derived). The SHA-512 tagged txctx is length-prefixed. Binding then reduces to SIGNATURE EUF-CMA plus SHA-512 collision resistance on txctx. The txid → spend reduction is OPEN (F-97). No chain domain (F-104) | **UNKNOWN** (inherits SIGNATURE) |
| OTHER | Implementation (Native frozen, tested but not verified), consensus integration (L4 unqualified; CP8B-R1 deferred), side channels, RNG, operational key lifecycle (≤ 2^16 unenforced) | **UNKNOWN** — not set to zero |

**Result:** INCOMPLETE (model v4 `compose`). Mathematical assumptions (ROM for H320, PRF/ITSR/DSPR/TCR for SHA-2) are kept separate from implementation and consensus assurance (OTHER).
