# Mathematical Remediation Register v0.4 (CP8D-A-R2)

Registers v0.1–v0.3 and models v1–v4 are unchanged.

| ID | Item | Status |
|---|---|---|
| F-112 | v4 Chernoff cancellation | **RESOLVED in v5.** v4 FORS concentration numbers are withdrawn (11 certified-failing selections reproduced). v5 numerics are CERTIFIED by outward-rounded intervals; the model is CONDITIONAL. 2^64: −249.44 (upper), 123.37 iterations |
| F-113 | Message-bound authorization | **ANALYSED.** Not required for the v0.1 single-owner model. No exploitable vulnerability established. Conditional future requirement for multi-party flows (BUFF conceptual) |
| F-114 | "≥ 126.65 generic floor" (QSEC-QUALIFICATION-REPORT-V0.2, S1 row) | **SUPERSEDED.** An idealized 256-bit search estimate is neither a lower bound on full BQS authorization security nor a constructive forgery bound. It is a component-level reference figure only |
| F-115 | "No multi-user theorem exists" (MULTI-USER-SECURITY-V0.5, CP8D-A-R1 report) | **SUPERSEDED.** Scoped: no multi-user EUF-CMA theorem for SPHINCS+/SLH-DSA was found **in the sources retrieved for this program**; this does not establish absence in the literature. Unkeyed H320: multi-target search applies (½·log2 T). Keyed/tweaked domains: idealized search tests one key or tweak per query, so no speedup **in that model**, which is not a universal claim. Reduction-based multi-user guarantees: not established |
| F-116 | Key-generation entropy for A1 | NEW. Requires ≥ 258.7 bits seed min-entropy; Native derivation not verified |
| F-117 | QROM preimage constant for H320 | NEW, OPEN. A1 holds for c ≤ 2^(63 − log2 T) |
| F-107 | Metric | Owner decision applied: QSEC-50 primary. NOMINAL, iterations, oracle calls, reversible evaluations and QRES are reported separately |
| F-54 / F-108 / F-109 / F-110 | | Unchanged (OPEN). The supervisor verified Lemma 3's q as quantum queries and the HK22 Thm 3 multiplicity w |
