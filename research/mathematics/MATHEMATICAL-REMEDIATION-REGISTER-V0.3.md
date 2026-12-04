# Mathematical Remediation Register v0.3 (CP8D-A-R1)

Registers v0.1 and v0.2 and models v1–v3 are unchanged. Implementation is `bqs_qsec_models_v4.py`.

| ID | Item | Status |
|---|---|---|
| F-54 | Exact signature theorem mapping | **PARTIALLY MAPPED.** All terms mapped to FIPS 205 functions. ITSR and DSPR conjectured; SHA-2 instantiation assumed; quantum query term below target; SIGNATURE = UNKNOWN |
| F-90 / F-103 | FORS conditional history | **Derived high-probability bound** (ROM + A-NA), replacing the heuristic for the covering attack. ITSR proof still OPEN |
| F-105 | Float false-positive EXACT (p = ½, s = 0.5000000000000001) | **RESOLVED.**<br>- Exact rational analysis for periodic p ∈ {1, ¾, ½, ¼}<br>- Certified numerics with an error bound (assumption A-LIBM, 64-ulp-scale margin)<br>- NUMERICALLY_INCONCLUSIVE when the margin is not met<br>- Bounded search and H320 preserved bit-identically |
| F-106 | Overflow / non-finite (alpha = 1e-320 → inf; 10**400 → OverflowError) | **RESOLVED.**<br>- Representability check<br>- Subnormal rejection<br>- Explicit domains: n ∈ [2^-20, 2^16], α ∈ [2^-20, 2^20], c ∈ [2^-1000, 2^1000], U ∈ [1, 2^1000]<br>- Finite-output checks<br>- compose returns ERROR instead of raising |
| F-107 | Structural ceiling: a single ideal 256-bit search gives 126.65 iterations at success ½ | **OWNER DECISION** (metric) |
| F-108 | HK22 vs EasyCrypt bound differences (w vs w−2; term lists); EasyCrypt lemma transcribed only partly (first 28 lines) | OPEN: needs full-text reconciliation |
| F-109 | Adversary model of 2024/910 not stated in the extract; quantum lifting | OPEN |
| F-110 | Sources partly extracted, not hash-pinned; FIPS 205 not retrieved | OPEN (upgrade path in SOURCE-PROVENANCE-REGISTER-V0.2) |
| F-111 | FORS bound relies on A-NA (cited, not retrieved) and ROM | OPEN (assumption) |
