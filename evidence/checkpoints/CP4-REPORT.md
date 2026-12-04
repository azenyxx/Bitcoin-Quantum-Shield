# BQS-001 / CP4 — CHECKPOINT REPORT
**STATUS: PASS (research level).** No new architecture qualifies; 128-bit QSEC not achieved; no production claim.

1. **Resources:** 7 tool calls (including file delivery), ~25 min, $0, no subagents, no background processes, no bitcoind. Resource % not measurable; all jobs bounded with timeouts.
2. **Baseline:** CP3 archive SHA-256 OK; HEAD 7e78a9d clean; CP3 manifest 144/144 OK.
3. **CP3 findings F-21–F-25:** recorded in SECURITY-BOUND-LIMITATIONS and ASYMMETRY-ANALYSIS.
4. **Novel architecture research** (NOVEL-ARCHITECTURES-V0.4):
   - Information-flow lemma: the DER-puzzle is the only owner-feasible z-predicate; hash OTS over z is blocked [DERIVED].
   - Dial lemma: FindAndDelete is the only scalable dial [DERIVED].
   - Non-executed-branch table: 2 ops, 0 stack [EXPERIMENTALLY VERIFIED].
   - SegWit v0 blocked; Tapscript unsound [DERIVED].
5. **DHS:** **NOT QUALIFIED — CURRENT CONSTRUCTION**. 35/35 multisets VALID with 15 = 2^4−1 distinct digests, and the filler is accepted [EXPERIMENTALLY VERIFIED]. Setup ≈ 2^54–55 [DERIVED].
6. **Asymmetry** (HYPOTHETICAL-cost model, A2 HEURISTIC): QSEC_eff ≥ 128 at ≤ 3× PQB owner work needs s ≲ 2 and c ≲ 8.

   | s / c | Result |
   |---|---|
   | 2 / 6 | 128 at 2^48.24 (2.1×, ~$6.3 est) |
   | 3 / 6 | 125.4 max at 2×; 128 needs 2^67.3 |
   | 4 / 6 | 108.3 max at 2× |
   | 9 / 14 (measured) | 64.85 max |

   Bytes and stack are not the binding limit; opcode cost per selection is.
7. **Experimental implementation:** DHS semantics experiment (hypothesis, control, positive and negative cases); `bench` harness mode. No new protocol implemented; none justified.
8. **Benchmarks (CPU, 1 core, relative):** sighash ≈ 3.07 ns/B (14.5 µs at 4.6 kB); recovery 33.8 µs; candidate test 2.35 µs (unbatched); PQB digest share of CPU owner time ≈ 19% (≈ 24% at 10 kB). Not GPU-validated.
9. **vs PQB:** no candidate beats PQB's practical design point at measured or demonstrated costs.
10. **QSEC/QRES:**
    - QSEC: 128 target open; nothing qualifies.
    - QRES: RNSL (arXiv:1706.06752) and Amy et al. (arXiv:1603.09383) pinned with abstract figures; Häner et al. (arXiv:2001.09580) identifier only; others UNVERIFIED. The model stays symbolic.
11. **Emergency reference:** EMERGENCY-PROTECTION-TRACK (hidden-key ≠ PQ spending security).
12. **Blockers:**
    - No ≤ 2-op gating mechanism.
    - A2 unproven.
    - QSEC_eff is a modelled-attack minimum.
    - Full-stage protocol not executed.
    - No node-level verification (binary unreachable).
    - G_SHA constant not extracted.
13. **Archive:** BQS-CP4-source.tar.gz. SHA-256 in CP4-ARCHIVE.sha256 (outside the archive).
14. **Decision gate: PIVOT-C** (interpretation call: the investigated no-fork paths fail the combined security + practicality requirement; the one residual hypothesis, ≤ 2-op gating, has no supporting mechanism, so GO-B is not evidence-justified). PIVOT-B is the strongest alternative, since a practical defensive value exists now.
15. **CP5 proposal (requires Owner authorisation):** a minimal-consensus *research* prototype confined to a modified **copy** of the Core interpreter in the harness (no network, no fork deployment). Compare:
    - (i) a P2MR-like leaf with OP_CAT-class WOTS
    - (ii) a native SLH-DSA verify opcode

    on QSEC (SHA-256 multi-target), witness size, ops and validation cost. Keep the no-fork ≤ 2-op gating question as a documented open problem.
