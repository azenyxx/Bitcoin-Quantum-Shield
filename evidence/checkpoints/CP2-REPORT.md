# BQS-001 / CP2 — CHECKPOINT REPORT
**STATUS: PASS (script-level scope).** Interpretation call: "actual Bitcoin Core consensus verification" was met with Core v32.1's own interpreter, built from the signature-verified tag, because the official binary was unreachable (R2 blocker). No bitcoind node or regtest was run. If node-level verification is required, read this as PARTIAL.

1. **Resources:** ~25 min wall; 8 tool calls (this report was written in call 7; call 8 delivers the files); $0; no subagents; no background processes; no bitcoind. Resource % not directly measurable (2 vCPU / 7.8 GiB sandbox, sequential bounded jobs).
2. **CP1 remediation:**
   - R1: CP1 manifest 14/14 OK. CP1 files unchanged. Source manifest excludes pyc, venv and temp files. Local commit made after an automated staged-list and secret gate.
   - R2: official binary BLOCKED (403), so a signed-tag source build was used.
   - R3: done at script level.
   - R4: `test_with_no_box_left_any_replacement_beats_none` passed 3/3 targeted reruns, and the full test_cloud module passed (119 OK, 98.6 s). Classification: **NOT REPRODUCIBLE** in bounded reruns. Likely cause is a temp-dir cleanup race with the module's threaded tests [HEURISTIC]. Root cause UNRESOLVED.
   - R5: the CP1 report said 7 tool calls because it was written in call 7; the 8th call delivered the files, so CP1 used 8. 481 = total cases including 33 skipped; 447 passed; 0 assertion failures; 1 execution error (an error, not a failure).
3. **Core verification [EXPERIMENTALLY VERIFIED]:**
   - Positive: 5 PQB/legacy spends + 1 QSB-family spend are VALID under consensus flags; every large-script spend is INVALID under standard policy (relay only).
   - Negative: 20/20 mutations INVALID.
   - Multiplicities 6/12/4 confirmed through VerifyScript.
4. **Opcode accounting [EXPERIMENTALLY VERIFIED]:** 199/201 = 180 static + 19 executed CHECKMULTISIG key increments. Per stage: guard 2, co-sig 4, pin 10, R1 86, R2 97. Round formula 9t+14 (+2). Sigops: legacy 45, accurate 24. Peak stack 307. Spend weight 6,032.
5. **Mathematical findings:**
   - 45.4259 [DERIVED exact].
   - 46.011 and 46.840 [HEURISTIC; reproduced to 0.002].
   - 45.840 and 68.76 [UPSTREAM best-case arithmetic].
   - SEC 128.1077, QSEC 64.0538, or 63.705 with the π/4 constant [DERIVED given A2].
   - A2 is HEURISTIC.
   - Owner cost: 2^47.01 tests, 2^40.58 digests/EC mults; p95 2.1× mean.
6. **QSEC/QRES:** primary target unchanged. QRES is symbolic. C0 might exceed the NIST Cat 1 gate cost [HEURISTIC]; this is **not** QSEC.
7. **Conditional bound:**
   - 68.76 is a limit of the analysed (two-round) parameter space, not of the PQB family.
   - Under measured costs, family F reaches QSEC 84.18 (owner 2^59.2); QSEC ≥ 128 needs owner ≈ 2^161.8.
   - If selection cost fell to ≤ 4 ops/entry, QSEC ≥ 128 at ≈ 2^50.8 [HEURISTIC model].
   - HASH160 caps effective QSEC near ~77–78, so H08 is required.
   - **Global objective: OPEN.**
8. **Candidate matrix:** H05 PROMISING; H08 and F-3R CONDITIONALLY FEASIBLE; H06, H07, H11 OPEN; H09 BLOCKED; H10 INSUFFICIENT EVIDENCE; P2TR and multi-input UNSOUND.
9. **Tests:** see CP2-TEST-RESULTS.txt (Core jobs 24 + negatives 20 + multiplicity sweep r=1..40 + trace + model scripts + R4 reruns).
10. **Remaining blockers:**
    - Official Core binary and regtest node.
    - A2 correlation experiments.
    - Pinned quantum-circuit constants.
    - Envelope recompute with 256-bit commitments.
    - Upstream resume-path review.
    - Harmless-malleability harness test.
11. **Archive:** `BQS-CP2-source.tar.gz` (git archive of the local commit). Its SHA-256 is in `CP2-ARCHIVE.sha256`, outside the archive.
12. **Recommended CP3 (research only):**
    - (a) H05: formal layout proof for key-ROLL removal plus synthetic regtest-harness scripts measuring real op costs of candidate selection encodings.
    - (b) Envelope recompute with SHA-256 commitments and 256-bit menus.
    - (c) Reduced-parameter A2 correlation tests.
    - (d) Pin the QRES constants.
13. **Owner decision:** recommended **CONDITIONAL GO** for CP3 focused on H05/H08. A novel-construction prototype requires separate authorisation.
