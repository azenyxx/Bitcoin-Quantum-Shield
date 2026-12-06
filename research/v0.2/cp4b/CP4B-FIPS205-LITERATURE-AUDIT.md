# CP4B — Primary-source audit (G2, G3; F-V02-045)
Retrieval: text extractions through the fetch tool (stored copies). A single shell download attempt for hashing was refused by the network proxy (HTTP 403) and was not retried. **No source SHA-256 is obtainable this checkpoint.**

## ePrint 2026/632 — Do, Nguyen, Trieu, Vu, "A tight security analysis of the FIPS-205 standard (SLH-DSA)"
- **Version:** header "A PREPRINT – MARCH 27, 2026", no version number. ePrint received 2026-04-01, approved 2026-04-04, CC BY 4.0.
- **Main result:** Corollary 10 (§3.3); the paper gives no standalone theorem number. It keeps the SPHINCS+ structure (HK22 Thm 3) and **replaces sm-dspr(F) with sm-openPRE(F; ξ, q8, q9)**. Terms: prf(PRF; q1) + prf(PRF_msg; q_s) + itsr(H_msg; q_s) + **w·sm-ud(F; q2)** + sm-tcr(F; q3+q7) + sm-pre(F; q2) + sm-tcr(H; q4) + sm-tcr(T_k; q5) + sm-tcr(T_l; q6) + 3·sm-tcr(F; q8) + sm-openPRE(F; q8, q9).
- **Parameters:** q1…q8 are structural instance/target counts (e.g. q2 < 2^(h+1)·ℓ, q5 < 2^h). The revealed-target count is q9 ≤ q_s·k.
- **Per-notion QROM bounds (q = quantum queries to Th):**
  - SM-TCR: 8(2q+1)²/2^n + 16q²/|P| (§2.2, citing its refs [2,3]; secondary citation, not re-verified in [2,3]).
  - SM-PRE: 32(q+½)²/2^n (§3.1, via Lemma 7 → Avg-Search). The reduction uses 2q queries, and phase one is restricted to classical queries.
  - SM-openPRE: Prop. 8, ≤ e·p′·Succ^SM-PRE with c = p/p′; the reduction makes q + p − c queries. **p′ for SLH-DSA is unresolved in the extraction.**
  - SM-UD: Θ(12q/√2^n), "proven in [3]". **No new coefficient.**
- **Eliminated:** reliance on the conjectural SM-DSPR (per the source). **Remaining:** w·SM-UD (factor w retained), ITSR(H_msg), PRF, PRF_msg (explicit assumption terms), and the SHA-2 instantiation.
- **Signing budget:** quantum bound factor (q_s·k + 8); extraction partly garbled → **OPEN**.
- **"Up to 9 bits quantum":** measured in log2(q_h), q_h = offline hash queries, solving InSec ≈ 1. It is relative to NIST's *loose* evaluation (256s, inferred from a garbled Table 4: 82 → 91 at q_s = 2^64). The criterion is Adv ≈ 1, not < ½, and the unit is not BQS Q. **Not combinable** with the BQS 119.415 threshold.
- **FIPS 205 exactness:** claims FIPS 205 (THF2 instantiation). It does not fix the SHA2 variant or the ADRS encoding, and its reference [9] labelled FIPS 205 links to FIPS 204. Notation for n is inconsistent (2^n in §2–3.1, 2^(8n) in §3.3). **Interpretation call:** n = 256 bits for 256s.
- **Verdict F-V02-045: PARTIALLY APPLICABLE (CONDITIONAL).** It removes one conjecture but does not change the limiting term.

## HK22 (ePrint 2022/346, ASIACRYPT 2022 archive copy) — verified in CP4A
Thm 3 (§7.2) has 11 terms, including w·sm-ud and sm-dspr. Lemma 3 (§8.3): Adv^sm-ud ≤ 12q/√2^n, with q = queries to Th and the reduction making 2q. Table 1: TCR/PRE as Θ((q+1)²/2^n), no constants.

## ePrint 2024/910 and FIPS 205
Not re-fetched (budget). Frozen CP4A records apply: EasyCrypt Thm 4 is classical with (w−2)·UD, and F-108 is carried. FIPS 205 parameters were re-derived exactly in CP4A P1.
