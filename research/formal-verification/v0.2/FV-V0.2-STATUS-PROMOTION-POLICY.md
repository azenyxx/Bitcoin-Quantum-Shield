# FV v0.2 — Status governance, promotion and machine-check evidence policy

## Separate dimensions (not a linear maturity scale)
The preview reports each obligation along these independent dimensions:
1. Mathematical statement (text and SHA-256).
2. Applicable experiment.
3. Assumptions (always retained).
4. Evidence types, with a qualification label for each item.
5. Review status: NONE / RECORDED-UNAUTHORIZED / AUTHORIZED-RECORD / INVALID.
6. Machine-check status: NONE / UNVERIFIED / VERIFIED-RECORD.
7. Remaining gaps.
8. Implementation assurance (TCB trust status; EMPIRICAL marked "tests only; not proof").

The canonical status label is a classification, not a ranking. The labels are OPEN, BLOCKED, SPECIFIED, CANDIDATE, EMPIRICAL, CITED-THEOREM, CONDITIONAL-PAPER, CERTIFIED-NUMERIC and MACHINE-CHECKED.

## Status-specific evidence requirements
| Status | Requirement |
|---|---|
| OPEN | None |
| All other statuses | At least one valid evidence item |
| Any status except OPEN, BLOCKED and EMPIRICAL | Test-only evidence → `TEST_ONLY_PROMOTION` |
| EMPIRICAL | Test evidence. It never implies proof |
| CITED-THEOREM | Literature evidence (strict mode also needs a locator). A published theorem does **not** discharge a BQS-specific obligation; applicability stays in remaining_gaps |
| CERTIFIED-NUMERIC | A model run or numeric certificate. The certificate does **not** establish its underlying theorem |
| CONDITIONAL-PAPER | A hashed proof document, non-empty assumptions, and a consistent **operator-authorized** independent review |
| MACHINE-CHECKED | A verified checker-run record, **plus** the explicit `--allow-machine-checked` flag. Without the flag → `MACHINE_CHECK_FROZEN`; nothing in FV-001 uses the flag |

Further rules:
- **Closure:** a status in {CITED-THEOREM, CONDITIONAL-PAPER, CERTIFIED-NUMERIC, MACHINE-CHECKED} may depend only on obligations in that same set.
- **Gaps:** every status except MACHINE-CHECKED needs non-empty remaining_gaps.

## Promotion authorization
- **Baseline:** statuses are compared with the canonical V0.1 registry, pinned by SHA-256 inside the validator (`BASELINE_PIN_MISMATCH` otherwise).
- **Strict mode:** any status change, or a new obligation that is not OPEN, needs an operator trust-policy entry (po_id, from, to, statement SHA-256). Otherwise → `UNAUTHORIZED_PROMOTION`.
- **Legacy mode:** status changes are refused outright (`LEGACY_STATUS_CHANGED`).
- **Statement or experiment changes** → `SCOPE_CHANGED`. Use a new obligation ID instead.
- **Removed assumptions** → `ASSUMPTION_REMOVED`.
- **Removed obligations** → `OBLIGATION_REMOVED`.

## Machine-check evidence policy (minimum for any future MACHINE-CHECKED)
1. The exact proof artifact and its SHA-256.
2. Checker identity and version, which must be in the operator's `supported_checkers`.
3. Checker or toolchain provenance.
4. The checked theorem identifier.
5. The reproducible invocation, recorded as text.
6. The execution log and its SHA-256.
7. Explicit assumptions and TCB (registry fields).
8. An authorized verification record in the operator trust policy matching po_id, theorem_id, artifact_sha256, log_sha256, checker and version.

Further constraints:
- The validator **never runs** the invocation.
- Claimed exit codes or success flags are rejected.
- Without a trusted verification record, MACHINE-CHECKED is rejected.
- **No BQS obligation is MACHINE-CHECKED; the count is 0.**

## Trust boundary
The validator checks evidence structure, path confinement, digests and governance. It does not check:
- the truth of mathematical statements;
- reviewer competence or honesty;
- the soundness of a checker or toolchain;
- the integrity of the operator's trust-policy file itself.

**Validator acceptance is not mathematical proof.**
