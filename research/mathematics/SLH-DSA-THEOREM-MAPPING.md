# SLH-DSA Theorem Mapping (F-54)

## Instantiated functions, SLH-DSA-SHA2-256s (category 5): frozen implementation source, `Sha2L35`
| FIPS 205 function | Implementation (slh-dsa 0.1.0) | Hash | Compression calls after the key-fixed prefix (derived) |
|---|---|---|---|
| PRF_msg | HMAC-SHA-512(SK.prf, opt_rand ‖ M), truncated to n | SHA-512 | n/a (HMAC) |
| H_msg | MGF1-SHA-512(R ‖ PK.seed ‖ SHA-512(R ‖ PK.seed ‖ PK.root ‖ M)), m = 47 | SHA-512 | n/a |
| PRF (SK leaf secrets) | SHA-256(PK.seed ‖ 0^(64−n) ‖ ADRSc ‖ SK.seed) | **SHA-256** | 1 (22 + 32 = 54 B ≤ 55 B single-block limit) |
| F (chains, FORS leaves) | SHA-256(PK.seed ‖ 0^(64−n) ‖ ADRSc ‖ M1) | **SHA-256** | 1 |
| H (tree nodes) | SHA-512(PK.seed ‖ 0^(128−n) ‖ ADRSc ‖ M2), truncated | SHA-512 | 1 (22 + 64 = 86 B ≤ 111 B) |
| T_l (WOTS pk, FORS roots) | SHA-512(PK.seed ‖ 0^(128−n) ‖ ADRSc ‖ M_l), truncated | SHA-512 | multi-block |

## HK22 Theorem 3 (ePrint 2022/346 §7.2; PARTIAL extract) → construction
InSec^EU-CMA(SPHINCS+; ξ, q_s) ≤ prf(PRF) + prf(PRF_msg) + itsr(H_msg) + w·sm-ud(F) + sm-tcr(F; q3+q7) + sm-pre(F) + sm-tcr(H) + sm-tcr(Th_k) + sm-tcr(Th_l) + 3·sm-tcr(F; q8) + sm-dspr(F; q8).

| Term | FIPS 205 / 256s mapping | Property status per HK22 Table 1 | Instantiation gap |
|---|---|---|---|
| prf(PRF) | PRF = 1-block SHA-256 keyed by SK.seed in the final block | "proven [XY19]" for the generic setting | SHA-256 compression as a PRF keyed via its message input: **assumption** |
| prf(PRF_msg) | HMAC-SHA-512 | proven (generic) | HMAC-SHA-512 PRF: **assumption** |
| itsr(H_msg) | MGF1-SHA-512 → (k = 22 indices of a = 14 bits, 64-bit instance) | **conjectured** | No proven bound. Generic covering attack = FORS model (FORS-CONDITIONAL-HISTORY-ANALYSIS.md) |
| w·sm-ud(F), sm-tcr(F), sm-pre(F), sm-dspr(F) | F = 1-block SHA-256 under tweak ADRS and PK.seed | UD proven (Lemma 3: ≤ 12q/√2^n); TCR proven; **DSPR conjectured; PRE "based on conjecture"** | Concrete SHA-256 compression vs QROM model: **assumption** |
| sm-tcr(H), sm-tcr(Th_k), sm-tcr(Th_l) | SHA-512 truncated to 256 bits | proven (QROM, generic) | SHA-512 as a random oracle: **assumption** |

**Query-count variables** (Theorem 3 as extracted; "2h+1" read as 2^(h+1). **Interpretation call:** h is taken as the hypertree height 64; the extract does not restate its definition). With k = 22, t = 2^14, l = 67, w = 16:
- log2 q1 ≈ 83.46, q2 ≈ 71.07, q3 ≈ 75.07, q4 ≈ 84.46, q5 = 64, q6 = 65, q7 ≈ 83.46, q8 ≈ 82.46.
- These bound **target counts**. Per HK22 §6/§8, generic attacks on the SM notions do not gain from the number of targets, because distinct tweaks are used.

**Quantum coverage.** HK22 assumes quantum adversaries with **classical** signing queries. Secretly keyed oracles are classical. Hash properties hold in the (Q)ROM where proven. Theorem 3's statement itself does not state the adversary model (extract).

## Numerical consequence (CONDITIONAL)
Taking HK22 Lemma 3's form Adv^sm-ud ≤ 12q/√(2^n), with q read as adversary quantum queries and n = 256, the bound reaches 1/2 at:
- q = 2^123.415 for the single term;
- q = 2^119.415 with the theorem's multiplicity w = 16;
- q = 2^119.608 with EasyCrypt's (w − 2) = 14.

The reduction-based guarantee therefore **cannot certify 128 at success ≥ 1/2, even granting every conjectured property**. This is a limitation of the guarantee and **not an attack**.

## EasyCrypt Theorem 4 (2024/910; lemma EUFCMA_SPHINCS_PLUS, commit a28e4c53)
Terms read verbatim from source (first 28 lines):
- PRF(SKG), PRF(MKG), ITSR(MCO);
- max(0, DSPR(F) − SPprob(F)), 3·TCR(F);
- TCR-C(TRH), TCR-C(TRCO);
- (w − 2)·UD-C(F), TCR-C(F), PRE-C(F).

Further terms, if any, follow and were **not transcribed** (F-108). The statement is a tight reduction to hash-function properties with **no numerical coefficients beyond multiplicities**. Numbers require bounds on those properties for SHA-2, and those bounds are assumptions.

**F-54 status: PARTIALLY MAPPED.** All terms are mapped to functions. ITSR and DSPR are conjectured; PRE rests on a conjecture; SHA-2 instantiation is assumed; the reduction's quantum query bound sits below target. **SIGNATURE term = UNKNOWN** at QSEC128 / success ½.
