# BQS-V0.2-CP1-001 — Security Foundation & Formal Verification Architecture: REPORT

**RESULT: PASS (CP1 foundation gates G1–G9). QSEC-50 qualification: NOT ESTABLISHED (QSEC128-NOT-ESTABLISHED for every profile).** Passing CP1 does not imply QSEC-50 ≥ 128.

## G1 — Baseline provenance
- **Repository:** https://github.com/azenyxx/Bitcoin-Quantum-Shield, cloned at main **526a477436e6c1b8caa73888b52addb43e4aa320** (5 commits). Tag `v0.1.0-research` → bab6dc6 (not modified). Initial working tree clean.
- **Branch:** `v0.2-research`, created locally; **not pushed**.
- **Manifest:** the published PUBLIC-RELEASE-MANIFEST.sha256 verifies **665/665** ([v01-manifest-check](evidence/v01-manifest-check.txt)).
- **Comparison with the locally delivered V0.1 final package** (sha256 bec2c073…616d; local history 56aad55, not published):
  - the published tree relocates CHANGELOG, CONTRIBUTING, ROADMAP, SECURITY and THIRD_PARTY_NOTICES to `docs/`;
  - it changes README, OWNER-ATTESTATION-B2, PUBLICATION-CLEARANCE-REPORT and the technical report (Owner-side edits);
  - the published git history is a fresh 5-commit history, not the 25-commit research history;
  - no broken relative links were found in the published README;
  - details: [published-vs-local-final-diff](evidence/published-vs-local-final-diff.txt).
- **Observation (outside CP1 scope, not changed):** the published history does not carry the checkpoint commit log. The portable indices use the frozen provenance snapshot, so this does not break reproducibility.

## G2 — Security objective
[BQS-SECURITY-OBJECTIVE-V0.2.md](BQS-SECURITY-OBJECTIVE-V0.2.md) covers:
- the experiment, the Q accounting (all parallel queries counted) and QSEC-50;
- the sufficient condition Adv(2^128) < ½;
- the composition rule (strict sum < ½; no attack estimates in the sum);
- A1–A4, T ≤ 2^40, and the separation of cryptographic security from implementation assurance.

## G3 — Mathematical baseline
[BQS-V0.2-MATHEMATICAL-BASELINE.md](BQS-V0.2-MATHEMATICAL-BASELINE.md) reconciles all required subjects, including the CFHL history:
- CP8D-A-R3 had the abstract only.
- CP8E recorded the supervisor-verified Ex. 5.18.
- V0.2-CP1 read the text and confirmed that k is the number of parallel queries per round, the relation is fixed, and the database starts empty with no programming.

No obligation was closed by reconciliation.

## G4 — H320 hidden-input investigation
[H320-HIDDEN-INPUT-PROOF-INVESTIGATION.md](H320-HIDDEN-INPUT-PROOF-INVESTIGATION.md) contains the theorem statement and assumptions, the 7-point mismatch, the transfer lemmas T1–T3, approaches A–C, and the issues.

**Rigorous transfer is not currently supportable**, so PO-H320-003/004/005 are OPEN. It also contains two derived candidates:
- fixed-set bound (PO-H320-002);
- domain separation ≤ 3·2^-128 per key (PO-H320-006).

## G5 — Verification map
[research/formal-verification/](../formal-verification/) holds 27 obligations, 14 assumptions and 12 TCB components. The validator reports **VALID**, its selftest catches **10/10** injected defects, and generation is deterministic ([fvmap-validation](evidence/fvmap-validation.txt)).

| Status | Count |
|---|---|
| OPEN | 16 |
| CANDIDATE | 4 |
| CITED-THEOREM | 2 |
| EMPIRICAL | 2 |
| BLOCKED | 1 |
| SPECIFIED | 1 |
| CERTIFIED-NUMERIC | 1 |
| MACHINE-CHECKED | 0 |

## G6 — TCB and assumptions
TCB-MAP-V0.1.json separates cryptographic idealizations (ASSUMPTION-REGISTRY) from implementation, toolchain and proof-kernel components. All are trusted-unverified, tested, or not present.

## G7 — V0.1 preservation
The branch only **adds** `research/formal-verification/` and `research/v0.2/`. No V0.1 file, model, test, manifest or tag changed (`git diff --stat main`). The V0.2 manifest is separate: [V0.2-CP1-MANIFEST.sha256](V0.2-CP1-MANIFEST.sha256).

## G8 — No unsupported claims
- No status promotion. CITED-THEOREM is used only for published results and is never presented as BQS-specific.
- 2024/910 is not marked MACHINE-CHECKED, because it was not re-executed.
- Test evidence never supports proof statuses (the validator enforces this).

## G9 — CP2 scope
[BQS-V0.2-CP2-PROPOSED-SCOPE.md](BQS-V0.2-CP2-PROPOSED-SCOPE.md).

## Assumptions introduced or retained
- **Retained:** A-RO-SHA512, A-RO-SHA256, A-TRUNC, A-ENT, A-NA, A-PRF, A-ITSR, A-DSPR, A-TH-SHA2, A-HONEST-TREE.
- **Made explicit:** A-NO-ADVICE, A-CLASSICAL-SIGN, A-SPEC-CONFORMANT, A-QUERY-MODEL.
- **Replaced:** the former A-DS assumption is now the candidate obligation PO-H320-006.

## Resources
- The percentage cannot be measured.
- Wall time about 327 s of commands, plus one web read.
- Tool calls: 5 shell, 1 web read and 1 delivery, i.e. 7 of 8. No subagents, no paid services, no real funds or secrets.

## Interpretation calls
1. The mandatory source `docs/ROADMAP.md` exists in the published tree (relocated from the root), and the published tree is used as the baseline.
2. The V0.2 deliverables are placed under `research/v0.2/`.
3. The CFHL text was read through a web-reader extract, which is not hash-pinned.
4. Approach B's term shape (O2H) comes from general knowledge and is not asserted.
