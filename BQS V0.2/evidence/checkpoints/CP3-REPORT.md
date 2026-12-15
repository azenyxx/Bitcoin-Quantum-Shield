# BQS-001 / CP3 — CHECKPOINT REPORT
**STATUS: PASS (component and model level; not production; no node-level verification).** The CP2 status is recorded as PARTIAL, per the Owner; the CP2 documents are unchanged.

1. **Resources:** 7 tool calls in total (including this correction and the file delivery; one `rm` call was refused by a safety check and nothing ran); ~20 min; $0; no subagents, background processes, bitcoind or network broadcast. Resource % not measurable (2 vCPU / 7.8 GiB sandbox; all jobs bounded).
2. **Baseline integrity:** archive SHA-256 OK; CP2 manifest 58/58 OK; HEAD f8adfe7 clean before CP3.
3. **CP2 corrections:**
   - F-11 reproduced exactly: 2^59.20 → 2^68.44; 2^48.15 → 2^54.93; 2^50.83 → 2^65.11; n_256 = 178 / 154.
   - F-12: s=4 / c=8 are HYPOTHETICAL.
   - F-15: chain lifecycle analysed and tested for r=2 and 3.
   - F-16: renewal model derived.
4. **Owner model:** E = (1/p)(1 + Σ Π π)/Π π. PQB **2^47.198** (MC 2^47.193; p95 2^48.49; p99 2^49.03; ~$3.06 ESTIMATED) [DERIVED + simulated].
5. **H05:**
   - The key-gather ROLL cannot be removed in the PQB layout (lemma) [DERIVED].
   - The synthetic selection component is implemented and Core-verified [EXPERIMENTALLY VERIFIED]: s = 9 confirmed (9t+3 per round).
   - DHS (s≈4) remains HYPOTHETICAL with known defects.
6. **H08:**
   - The SHA-256 hash-chain shared table works for r=2,3 [EXPERIMENTALLY VERIFIED, synthetic].
   - 43 B per entry.
   - Multi-target bound ≈ 2^124.5, so SHA-256 does not by itself give 128.
7. **Measurements:** A/B/C dynamic ops 77/161/151 = model; peak stack 247/275/270; boundary 207 → "Operation limit exceeded".
8. **Pareto:**
   - Measured: max effective QSEC within 100× baseline = 64.85; ≥128 infeasible within 201 ops.
   - Hypothetical s=4: 108.27 at 2×; 128 at 2^107.
9. **Tests:** 4 configs.
   - Honest: 3 VALID; the 1 boundary case INVALID as designed.
   - Negatives: **19 INVALID** (N1, N2, N5, N6, N8 ×3 configs = 15; N3, N4 ×2 configs = 4), plus boundary D INVALID (op limit).
   - Expected-VALID controls: 9 (N9 reorder with identical digest ×3; M1 malleability consensus-VALID / policy-INVALID ×3; N10 forger-with-elided-puzzle ×3, documenting that tx binding is puzzle-only).
   - A2 probe consistent with independence at the stated power.
10. **QSEC/QRES:**
    - QSEC primary target unchanged and not reached.
    - QRES literature pinning **not done** (carried forward).
11. **vs PQB:** no measured-cost improvement beyond +0.8 bits. PQB's design point is close to optimal in its family under the 201-op limit [model; HEURISTIC A2].
12. **Blockers:**
    - Node-level / regtest (official binary unreachable).
    - Full-strength puzzles not executed (2^45 grind).
    - A2 unproven.
    - QRES constants.
    - Digest-cost scaling unmeasured.
    - DHS distinctness.
13. **Archive:** BQS-CP3-source.tar.gz. SHA-256 in CP3-ARCHIVE.sha256, which sits outside the archive.
14. **CP4 proposal (research):**
    - (a) DHS distinctness: proof or refutation with synthetic tests (seeded at reduced-size DER via OP_SIZE-free checks impossible ⇒ analytical first).
    - (b) Search for non-L binding layouts with < 9 ops per selection.
    - (c) CPU micro-benchmark of digest vs test cost.
    - (d) QRES literature pinning.
    - (e) Integrated full-stage synthetic script using the real mainnet puzzle solutions for stage mechanics.
15. **Owner decision:** recommended **CONDITIONAL GO** for CP4 limited to (a)–(e). Alternatively **STOP the no-fork 128 track within layout L** and keep only the non-L exploration.
