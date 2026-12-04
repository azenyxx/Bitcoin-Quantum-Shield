# QSEC Qualification Report (CP8D-A)

**Overall: QSEC128-NOT-ESTABLISHED.**

| Profile | Property | Best supported attack estimate (A) | Conditional guarantee (G) | Assumptions | Class | Gap | Verdict |
|---|---|---|---|---|---|---|---|
| S1 | commitment (T ≤ 2^40) | 140 – 160 | about 140 if H320 is a random oracle | honest tree, QROM preimage bound (UNVERIFIED citation) | MATHEMATICALLY DERIVED / UPSTREAM (unverified) | membership/QRAM cost | QUALIFIED-CONDITIONAL (term only) |
| S1/S2 | signature EUF-CMA (n = 256) | generic n = 256 search ≈ 126.65 (success 1/2, single-preimage idealization; whether one preimage gives a forgery is not established) | **NE** | QROM theorem not read | UNVERIFIED | F-54 proof mapping | **OPEN** |
| S1/S2 | message binding | 254.65 (2nd preimage) / 170.67 (collision) | conditional on SHA-512 idealization | injective S | MATHEMATICALLY DERIVED | none material | QUALIFIED-CONDITIONAL (term only) |
| S2/S3 | FORS exposure, q per key | 2^32: 168.65; **2^64: 126.66** | — | idealized random-index model | MATHEMATICALLY DERIVED | proof coefficients | **BELOW-TARGET** at q ≳ 2^63.75; OPEN otherwise |
| S4 | U up to 2^40 | unchanged (per-user keying) | G_SU − log2 U (NE) | independent keys | MATHEMATICALLY DERIVED | G_SU | OPEN |
| S5 | shared keys or roots | commitment T = roots + revealed nodes; FORS by q per key | — | — | MATHEMATICALLY DERIVED | — | OPEN |
| S6 | attacker-built trees | 106.67 (H320 collision) | — | — | — | — | OUT-OF-SCOPE (and BELOW-TARGET if admitted) |
| S7 | conventional ECDSA/Schnorr | Shor (polynomial) | — | — | — | — | OUT-OF-SCOPE (not protected by BQS) |
| Bitcoin layer | txid second preimage | ≈ 126.65 (success 1/2) | — | SHA-256d idealized | MATHEMATICALLY DERIVED | — | limits the system independent of BQS |

**Distinctions.**
- A guarantee below 128 does not prove an attack below 128.
- The absence of a known attack does not establish 128.
- The **only constructed below-target estimate** is FORS exposure near the 2^64 signature limit, under the success-1/2 convention.
- The n = 256 generic figure (126.65) shows that 128 is at the margin for **any** n = 256 component under strict query counting.
