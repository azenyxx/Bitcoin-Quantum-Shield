# Findings Disposition Overlay v0.1 (manual review; F-132)

- The automated registers (v1 `UNIFIED-FINDINGS-REGISTER.md` and the portable v2, which reproduces v1 row for row) are **preserved**.
- This overlay manually reconciles the material findings. Where it differs from the automated keyword mapping, **this overlay is the current disposition**.
- 128 registered identifiers are **not** 128 vulnerabilities. Most are research questions, documentation items or closed regressions. Twenty historical identifiers have no repository text and stay UNAVAILABLE (not reconstructed).

**Type key:** MATH = unresolved mathematical or proof question · IMPL = implementation defect or assurance · INTEG = node / consensus integration · DOC = documentation / publication · TEST = regression coverage.

| ID | Type | Manual disposition | Evidence | Note on the automated mapping |
|---|---|---|---|---|
| F-54 | MATH | **OPEN.** SLH-DSA quantum EUF-CMA margin: the isolated SM-UD term reaches ½ at 2^119.415; ITSR/DSPR are conjectured | SLH-DSA-THEOREM-MAPPING; register v0.4 | agrees (OPEN) |
| F-55 | INTEG | **As recorded at its latest source: BLOCKED.** Text: "/ F-55 transaction/block/chainstate qualification / OPEN (Level 4 blocked) / — /" | research/native/PENDING-REMEDIATION-REGISTER-V0.3.md (CP8B) | agrees; the description is quoted, not reinterpreted |
| F-71 | IMPL | **CLOSED IN TESTED SCOPE (Rust L2).** CP8B F-71/F-72 suite 10/10, re-executed in CP8E. Node-level behaviour untested (L4) | CP8E-TEST-RESULTS; reg_cp8b | the automated OPEN is a keyword artefact |
| F-72 | IMPL | **CLOSED IN TESTED SCOPE (Rust L2).** Explicit program, spent-output, index and wtxid checks; witness correspondence is structural. Node-level untested | same | the automated OPEN is a keyword artefact |
| F-86 | TEST | **CLOSED IN TESTED SCOPE.** The active Shield gate exits 0; the historical CP7 file is preserved | CP8E shield_tests_raw | agrees |
| F-99 | TEST | **CLOSED IN TESTED SCOPE.** 36-ID coverage mapping; 57/57 in CP8E; c12 non-vacuous (274/79/26) | ACTIVE-REGRESSION-COVERAGE-V0.3.1 | the automated OPEN is an artefact |
| F-100, F-101 | IMPL (model) | **CLOSED IN TESTED SCOPE.** NaN/inf rejection in v3+, reproduced recursively by v6 in CP8E | CP8E math_v6_repro | the automated OPEN is an artefact |
| F-105, F-106 | IMPL (model) | **CLOSED IN TESTED SCOPE.** Analytic/certified Grover statuses; representability checks (v4) | same | the automated OPEN is an artefact |
| F-112 | IMPL (model numerics) | **CLOSED IN TESTED SCOPE** for the numerics (v5 certified enclosures). The underlying FORS model stays CONDITIONAL (MATH) | FORS-NUMERICAL-QUALIFICATION-V0.2 | the automated OPEN is an artefact |
| F-119 | MATH | **OPEN.** The A1 advantage budget is INCOMPLETE (unknown terms are not set to zero) | A1-COMPOSITION-SECURITY | the automated CONDITIONALLY RESOLVED is too optimistic |
| F-121 | IMPL (export) | **CLOSED IN TESTED SCOPE.** Complete and outward interval export (v6, 8/8) | CP8D-A-R3 results | the automated OPEN is an artefact |
| F-124 | MATH | **OPEN.** The event decomposition is not a quantitative reduction | H320-QROM-QUALIFICATION | agrees |
| F-129 | DOC | **CONDITIONALLY RESOLVED.** New README; CP1 README preserved byte-identically | README.md; docs/archive/README-CP1.md | new |
| F-130 | DOC / legal | **CLOSED.** MIT LICENSE and notices. B-1 resolved in CP8E-R2 (NIST notice verified at the pinned commit); B-2 Owner attestation recorded in CP8E-R2 final closure | THIRD_PARTY_NOTICES.md; docs/public/OWNER-ATTESTATION-B2.md | updated in final closure |
| F-131 | IMPL (tooling) | **CLOSED IN TESTED SCOPE.** v2 generators regenerate 15 archive hashes and an identical register (20 UNAVAILABLE) from an extracted archive without .git | cp8e-r1/portable_validation.txt | new |
| F-132 | DOC | **CONDITIONALLY RESOLVED.** This overlay covers the listed material subset; the other rows remain automated (auditor to confirm) | this file | new |
| F-133 | DOC | **CONDITIONALLY RESOLVED.** Technical report integrated, numerically cross-checked, and corrected; RC1 claims superseded via CLAIMS-ERRATA-V0.1 | docs/report; docs/public | new |
| F-134 | DOC | **CONDITIONALLY RESOLVED.** References corrected; empty CP8E build log disclosed; public manifest; no self-hash | PUBLIC-PACKAGING-REPORT | new |
