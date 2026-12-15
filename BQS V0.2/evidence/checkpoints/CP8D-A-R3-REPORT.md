# BQS-001 / CP8D-A-R3 — CHECKPOINT REPORT

**STATUS: RESEARCH PASS** (bounded gate completed; the A1 commitment layer is OPEN).

**SYSTEM VERDICT: QSEC128-NOT-ESTABLISHED.**

1. **Resources.** The percentage cannot be measured. Wall time about 224 s of commands. Tool calls: 2 web reads + 5 shell + 1 delivery = 8 of 8 (the second shell call fixed the v6 quantize error). No subagents, no spend.
2. **Baseline.** Archive 7aab203c…3e57 OK; HEAD c6f0876; clean tree. Frozen sources and models v1–v5: 0 diff.
3. **A1 game.** Defined exactly (A1-SECURITY-GAME-V0.1.md), with case taxonomy 1–6 and the exhaustive event lemma. **SLH-DSA unforgeability is not required pre-disclosure.**
4. **F-117.** CFHL theorem text was not obtained (abstract only), so the constant is UNKNOWN and gaps G1–G3 remain. The commitment layer is **OPEN**. The conditional tolerance (c ≤ 2^(63 − log2 T)) is confirmed.
5. **F-116 / F-120.**
   - Seed roles established. Requirement: joint H∞(SK.seed, PK.seed) ≥ 258.7 + log2 T_c bits.
   - One 256-bit master seed is BELOW REQUIREMENTS: 126.65 for one target, 106.65 at T_c = 2^40.
   - Entropy model: **CONDITIONALLY QUALIFIED** (specification level). Implementation: OPEN.
6. **F-119.** Union-bound decomposition derived; status INCOMPLETE. ⅛ × 4 = ½ is the boundary.
7. **F-118 / F-121 / F-122.** Corrected (register v0.5). v6 exports complete intervals; 7 inward v5 lower truncations identified; certified upper values preserved.
8. **Lifecycle.** PQ-KEY-LIFECYCLE-POLICY-V0.2.md, with an irreversible A1 → A2 transition.
9. **Final verdicts.**
   - A1 commitment layer: **OPEN**.
   - A1 entropy model: **CONDITIONALLY QUALIFIED** (specification).
   - A1 cryptographic authorization: **QSEC128-NOT-ESTABLISHED**.
   - A2–A4: **NOT ESTABLISHED**.
   - Native L3: isolated harness. Native L4: BLOCKED / DEFERRED. Shield V0.3.1: frozen research prototype.
10. **Remaining prerequisite.** Full text of a QROM multi-target preimage theorem with constants covering hidden-input and Merkle targets. Plus LEAKAGE and OTHER assurance, and a production entropy source.
11. **Archive.** BQS-CP8D-A-R3-source.tar.gz; SHA-256 in CP8D-A-R3-ARCHIVE.sha256 and the delivery message.
12. **Owner decision required.** The final architectural decision. No further checkpoint is started automatically.

**Interpretation calls.**
- Precomputation is counted in q, and non-uniform advice is excluded.
- A-DS (H320 domains independent of other SHA-512 uses) is an assumption.
- T_c denotes the targets sharing a searchable domain.
