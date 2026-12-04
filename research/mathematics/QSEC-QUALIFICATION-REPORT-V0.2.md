# QSEC Qualification Report v0.2 (CP8D-A-R1)

**Overall verdict: QSEC128-NOT-ESTABLISHED.**

## Metric distinctions
| Kind | Status |
|---|---|
| Generic attack-cost estimates | Idealized Grover iterations at success ½ |
| Reduction-based guarantees | HK22 / 2024/910, mapped but conjecture-dependent and below target in their quantum query term |
| Quantum query complexity | — |
| QRES (gates, depth, qubits, QRAM) | **Not established.** No circuit-resource source was used, so results are symbolic only. Oracle = compute + uncompute; F and PRF are 1 SHA-256 compression per call; FORS membership over 2^68.46 records needs QRAM of unestablished cost |
| NIST category 5 | A classification, not QSEC |
| Implementation assurance | Not established (OTHER) |
| Full protocol authorization security | Not established (OTHER) |

## Structural finding F-107 (mathematically derived)
Under the owner convention (success ≥ ½, cost = Grover iterations), an ideal single 256-bit search costs log2(π/8) + 128 = **126.65** iterations, or 127.65 forward evaluations. Grover is optimal up to lower-order terms.
- Hence **no argument whose bottleneck is one ideal 256-bit search can certify QSEC ≥ 128** at success ½.
- Reduction bounds with q/2^(n/2) dependence fall short further (2^119.4 – 2^123.4).
- This does **not** show an attack: a single F/H preimage does not by itself yield a forgery, because forging needs structured preimages over the WOTS checksum or over your own subtrees.
- Owner decision required: keep the metric (target structurally unreachable for n = 256 components), or adopt a per-iteration circuit-cost metric (QRES).

## Threat profiles
Definitions follow the repository threat model. Lookup evidence is in cp8d-a-r1/threat_profile_lookup.txt and s7_lookup.txt.

| Profile | Applicable theorem | Assumptions | Best supported attack-cost estimate (success ½) | Conditional guarantee | Confidence | Missing obligations |
|---|---|---|---|---|---|---|
| S1 single UTXO, honest tree | HK22 Thm 3 / 2024/910 Thm 4 + H320 RO | ITSR, DSPR conjectured; SHA-2 ideal; QROM | ≥ 126.65 generic floor (no structured forgery shown); H320 158.65 | none ≥ 128 (reduction ≤ 2^123.4) | Conditional / heuristic | quantum lifting; property bounds; OTHER |
| S2 / S3 FORS few-time, many signatures | ITSR term | ROM, A-NA | q = 2^16: ≥ 166.72; 2^32: 158.61; 2^64: 123.73 (bound) / 126.66 (mean) | none | Conditional (derived) | ITSR proof; QRAM cost; transcript cost |
| S4 multi-target commitments (T roots) | none (generic) | H320 RO | 158.65 − ½·log2 T (138.65 at 2^40) | none | Heuristic | H320 reduction |
| S5 many keys / UTXOs / revealed nodes | hybrid U-loss | independent keys and seeds | unchanged by U (keyed); H320 per T | reduction loses log2 U | Conditional | multi-user theorem |
| S6 attacker-built trees | out of v0.1 model | — | collisions about 2^106.7 (generic) | none | Out of scope | adversarial-construction model |
| S7 quantum attacker vs conventional ECDSA/Schnorr outputs (SECURITY-DEFINITIONS-V0.7) | none (Shor, polynomial) | — | broken by Shor; BQS protects nothing there | none | **OUT OF SCOPE** (not protected by BQS) | none for BQS |

No profile has a **qualified attack** below 128, so ATTACK-BOUND-BELOW-TARGET is not justified. No profile has a guarantee ≥ 128, so conditional qualification is not justified. Hence **QSEC128-NOT-ESTABLISHED**.

## SP 800-230
Not accessed (optional; tool budget). No conclusions drawn.
