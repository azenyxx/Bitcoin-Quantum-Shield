# BQS-V0.2-FV-001 — Report

**Overall: PASS (candidate, pending independent review).** QSEC128-NOT-ESTABLISHED is unchanged for full BQS. No canonical status was changed, and the machine-checked BQS proof count is **0**.

## Defects (G2, G3)
All four were reproduced on the unchanged historical validator, which accepted each one. All four are rejected by v0.2 in both legacy and strict modes.

| Defect | v0.2 diagnostic |
|---|---|
| FV-F01 fabricated checker-run | `CHECKER_RUN_INCOMPLETE` (plus machine-check rules) |
| FV-F02 CONDITIONAL-PAPER without review | `REVIEW_MISSING` |
| FV-F03 `{"type": "invented"}` | `EVIDENCE_TYPE_UNKNOWN` |
| FV-F04 absolute out-of-repository path | `PATH_ABSOLUTE`. The fixture is a synthetic temporary file; no system file was read |

## Verdicts
| Area | Verdict |
|---|---|
| Evidence integrity | **Pass** |
| Path confinement | **Pass** |
| Status-promotion governance | **Pass** |
| Independent-review validation | **Pass** |
| Machine-check evidence policy | **Pass** |
| Regression coverage | **Pass: 87/87** |
| Historical preservation | **Pass** |
| Verification Map V0.2 preview | **Pass** |

- **Evidence integrity.** Strict type allowlist; SHA-256 verification; self-reported results rejected.
- **Path confinement.** Absolute paths, traversal, symlink escapes, malformed paths and missing files are all rejected.
- **Promotion governance.** Pinned baseline; operator-authorized promotions only (strict mode); none permitted in legacy mode; scope and assumption changes detected.
- **Independent review.** Review records are tied to the obligation, the statement digest, the experiment and assumptions, and the artifact hash. Authorization comes only from an operator trust policy outside the registry.
- **Machine-check policy.** Defined. Invocations are never executed. MACHINE-CHECKED is frozen in FV-001.
- **Regression coverage:**

  | Part | Result |
  |---|---|
  | Original selftests | 10/10, plus an exit-code check |
  | Defect reproductions | 5/5 |
  | Remediations | 8/8 |
  | Ported original cases | 10/10 |
  | New negative tests | 38/38 |
  | Positive controls | 5/5 |
  | Canonical and safety checks | 10/10 |

- **Historical preservation.** The V0.1 registry, the historical validator and all manifests are byte-identical. The canonical registry passes legacy mode. Strict mode shows 46 missing modern qualification records.
- **Preview.** Generated deterministically and identical across runs. It states the required headline lines. Overlays are shown as PROPOSED-NOT-MERGED.

## Trust boundary
The validator checks integrity and governance, not mathematical truth, reviewer competence or checker soundness.

## CP3A addendum
F-V02-037 to 040 are recorded.

## Interpretation calls
1. Authorization records live in an operator-supplied trust file. FV-001 supplies none, so no review or promotion is authorized.
2. Legacy references with extra descriptive text keep the historical first-token parsing, and are labelled as such.
3. The delta manifest uses repository-relative paths, because the delta spans two directories.
