# CP4A — Quantitative proof audit (G3, G4, G5)

## 1. Strongest applicable theorems
- **HK22 Theorem 3 (§7.2), verified this checkpoint against the ASIACRYPT 2022 archive copy:** InSec^EU-CMA(SPHINCS+; ξ, q_s) ≤ prf(PRF; q1) + prf(PRF_msg; q_s) + itsr(H_msg; q_s) + **w·sm-ud(F; q2)** + sm-tcr(F; q3+q7) + sm-pre(F; q2) + sm-tcr(H; q4) + sm-tcr(T_k; q5) + sm-tcr(T_l; q6) + 3·sm-tcr(F; q8) + sm-dspr(F; q8). These 11 summands are complete as extracted.
- **EasyCrypt Theorem 4 (2024/910, `EUFCMA_SPHINCS_PLUS`):** same structure, with (w − 2)·UD. It is classical and machine-checked. Its terms past line 28 were not transcribed (F-108 carried).

## 2. Term table at Q = 2^128 (every q_i := Q; n = 256)
| Term | Source / setting | Bound | Status | Value at 2^128 |
|---|---|---|---|---|
| sm-ud(F) | HK22 Lemma 3 (§8.3), QROM; q = queries to Th, reduction uses 2q | 12q/√2^n | **Proven** (QROM, random Th) | 12 per instance; **×w = 192** (×14 = 168, EasyCrypt) → vacuous |
| sm-tcr(F, H, T_k, T_l), 3·sm-tcr(F) | HK22 Table 1 (§8.1), QROM | Θ((q+1)²/2^n), **no constant stated** | Proven order | Θ(1) → constant-dependent; OPEN |
| sm-pre(F) | HK22 Table 1 | Θ((q+1)²/2^n) | **Based on conjecture** (multi-target tightness needs SM-DSPR) | Θ(1); OPEN |
| sm-dspr(F) | HK22 | none | **Conjectured** (PO-SIG-003) | UNKNOWN |
| itsr(H_msg) | HK22 | none | **Conjectured** (PO-SIG-002); PO-FORS-001 conditional covering numerics only | UNKNOWN |
| prf(PRF), prf(PRF_msg) | generic | — | **Assumption** for SHA-256 / HMAC-SHA-512 instantiation | UNKNOWN |

Under the composition rule (objective §3), unknown terms are never set to zero. **Sum ≥ 192 > ½ in every regime** (`cp4a_feasibility_output.txt` P2, P4).

## 3. The 119.415-bit gap (§7)
- **Source:** HK22 Lemma 3, coefficient 12, query unit = queries to Th. The ×w comes from Theorem 3 (the WOTS-TW repair; HK22 abstract: "a factor w loss"). Threshold: 12·16·q/2^128 = ½ ⇔ q = 2^128/384 = 2^119.415, reproduced exactly. With (w−2): 2^119.608. Single instance: 2^123.415.
- **Applicability to SHA2 256s:** only under the A-RO-SHA256 idealization of F (one SHA-256 block) and PO-SIG-004 transfer. Not proven for the real SHA-256 compression.
- **Other losses remain:** 10 further summands, 3 of them unbounded (DSPR, ITSR, PRFs) and the rest Θ(1) at 2^128 with unstated constants.
- **Attribution:** **A (loose generic reduction)**: the UD bound is linear in q (a distinguishing-style bound of order q/2^{n/2}) where generic search is quadratic in success. **B (proof technique):** the w factor is an artefact of the non-adaptive WOTS-TW repair. **E (unresolved assumptions):** DSPR, ITSR, PRF and the SHA-2 instantiation. **D (parameter limitation)** sets the ceiling: at n = 256 even optimal-order terms are Θ(1) at 2^128 (P3), so no sharper reduction can create exponent margin. Certification would depend wholly on explicit constants below ½ summed across ≥ 7 Θ(1) terms. **Not C:** no published attack corresponds to this term.
- **119.415 is not the security level of BQS.** It is where one upper-bound term stops being informative.

## 4. Separation of evidence (§6)
1. **Proven upper bounds:** SM-UD (linear, vacuous at 2^128); SM-TCR order Θ(q²/2^n) without constants.
2. **Known attack work:** generic quantum search of order 2^{n/2} = 2^128 at n = 256 (NIST category 5 benchmark: AES-256 key search). No published structural attack on SLH-DSA below generic. See `CP4A-QUANTUM-ATTACK-BOUNDARY.md`.
3. **Conjectured:** SM-DSPR, ITSR, multi-target SM-PRE tightness.
4. **Missing reductions:** multi-user; shared-oracle signing-time separation (O-CP4A-DS1–3); FIPS 205 transfer; quantum lifting of EasyCrypt Thm 4.
5. **Implementation assumptions:** slh-dsa 0.1.0 conformance; SHA-2 as RO (A-RO-*).

**Sharper proof strategies (§7):** a quadratic-in-q UD bound would remove the A component. 2026/632's PRE/openPRE route would remove DSPR (E, partly). Neither can exceed the D ceiling at n = 256.
