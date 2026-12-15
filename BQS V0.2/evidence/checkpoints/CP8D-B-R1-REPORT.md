# BQS-001 / CP8D-B-R1 — CHECKPOINT REPORT

**STATUS: PASS (CP8D-B-R1 scope). QSEC VERDICT: QSEC128-NOT-ESTABLISHED (unchanged).**

1. **Resources.** The percentage cannot be measured.
   - Command wall time about 363 s of the 15-minute limit.
   - Tool calls: authorization question (excluded) + 3 work calls (1 read-only inspection, 2 execution) + 1 delivery = 4 of 6.
   - No subagents, downloads or spend.
2. **Baseline.** Archive c8943089…fe3a verified OK; HEAD 5532321; clean tree.
3. **Native.** Diff 0 lines. Fresh-build regression: CP5 118, CP6 64 (fixtures identical), CP8A 24 (jobs identical), CP8B 10. Core harnesses and node not executed (prohibited).
4. **F-99.** cp7_regression_v3.rs: 36 tests (34 verbatim, c03 four-part replacement, c12 non-vacuous: accepted=274 partial_with_change=79 rejected=26). Active command exits **0**, 57/57. All 36 historical IDs mapped (ACTIVE-REGRESSION-COVERAGE-V0.3.1.md). Historical CP7 bytes unchanged. No Shield implementation change was needed (src diff 0).
5. **F-100 / F-101.** Corrected and tested.
   - NaN and +∞ are rejected for advantages and budgets.
   - −∞ means exact zero probability.
   - Duplicate, ambiguous and non-numeric inputs are rejected.
   - JSON is strict, checked by parsing with non-standard constants refused.
6. **F-102.** Explicit domain and statuses (EXACT_VERIFIED / UNREACHABLE_PROVEN / NOT_FOUND_WITHIN_BOUNDS / ASYMPTOTIC_UNVERIFIED). Search is bounded at 2^20.
   - p = 1, s = 1/2 → k = 0.
   - p = 1/2, s = 0.99 → UNREACHABLE_PROVEN.
   - H320 158.6515 … 138.6515 is bit-identical to v2.
7. **F-103 / F-104.** FORS typical-history figure reclassified as an expected-occupancy heuristic, not a concentration bound; truncation documented. Chain-domain requirement registered (conceptual only; BQSAM v2 untouched).
8. **Mathematical results.** v3: {"passed": 38, "total": 38}.
   - Disclosure: the first run scored 37/38 because a sweep check wrongly expected EXACT_VERIFIED at p = 1/2, s ∈ {0.9, 0.99}, where UNREACHABLE_PROVEN is mathematically correct. The check was corrected; the model was not changed.
   - Historical v1/v2 outputs: git diff 0; v2 rerun byte-identical.
9. **Owner decisions.** Recorded in MATHEMATICAL-REMEDIATION-REGISTER-V0.2.md and here.
   - BQS-320-HIGH primary; BQS-256-REFERENCE historical only.
   - QSEC ≥ 128 at success ≥ 1/2.
   - ≤ 2^16 signatures per key: not consensus-enforced, not a proven bound.
   - Adversarial tree construction out of the v0.1 model.
   - BQSAM v3 chain domain is future work.
10. **Remaining obligations.** Unchanged from CP8D-B item 8, plus the formal FORS concentration bound (CP8D-A-R1). CP8D-A-R1 still needs the source PDFs (SOURCE-RECOVERY-HANDOFF.md).
11. **Archive.** BQS-CP8D-B-R1-source.tar.gz (cumulative, git HEAD). SHA-256 in CP8D-B-R1-ARCHIVE.sha256 and the delivery message.
12. **Interpretation calls.**
    - F-99: verbatim port preferred over citing overlapping tests.
    - F-102: the proven-unreachable class is limited to four exactly periodic probabilities. Achieved probabilities are verified in float64, not exact arithmetic.
