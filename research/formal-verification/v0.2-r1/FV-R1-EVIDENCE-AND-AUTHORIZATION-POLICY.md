# FV-R1 — Evidence and authorization policy (supersedes the v0.2 policy for the r1 tool only)

This document lists only the differences from `../v0.2/FV-V0.2-*`.

## Strict parsing (FV-F09)
- All JSON is parsed with duplicate-key rejection at every nesting level (`DUPLICATE_JSON_KEY`) and rejection of NaN and ±Infinity (`NONSTANDARD_JSON`).
- This applies to registries, baselines, review records and trust policies.
- Required semantic strings must not be empty or whitespace. `note` is descriptive and may be empty.

## Historical integrity (FV-F05, FV-F07)
- **All three** V0.1 registries are pinned by SHA-256 (`BASELINE_PIN_MISMATCH`).
- **Historical obligation fields** — title, statement, experiment, bound direction, dependencies, assumptions, acceptance criteria, remaining gaps and TCB references — cannot change without a matching `historical-amendment` authorization. The codes are `SCOPE_CHANGED`, `DEPENDENCY_CHANGED`, `ASSUMPTION_SET_CHANGED`, `ACCEPTANCE_CHANGED`, `GAPS_CHANGED` and `TCB_REF_CHANGED`.
- **Historical assumption and TCB records** likewise need an amendment (`ASSUMPTION_MODIFIED`, `TCB_MODIFIED`, `*_REMOVED`).
- **Historical evidence is append-only** (`HISTORICAL_EVIDENCE_REMOVED`).
- **Legacy mode** allows no amendments, no added evidence and no status changes (`LEGACY_RECORD_MODIFIED`, `LEGACY_STATUS_CHANGED`).
- Every amendment also changes the PCD, which invalidates earlier reviews, promotions and machine-check authorizations.
- Each limitation in a review must remain among the obligation's remaining gaps (`REVIEWED_LIMITATION_REMOVED`).

## Legacy exemptions (FV-F08)
- The legacy relaxations (no SHA-256, descriptive references, missing literature locator) apply **only** to evidence items that equal, in canonical bytes, an item of the same obligation in the pinned baseline, and only in legacy mode.
- Any other item must meet strict requirements (`LEGACY_EXEMPTION_DENIED`).
- Historical descriptive references are kept and labelled "historical, authenticated by pinned baseline". They are never labelled as verified.

## Authorization records (trust policy `bqs-fv-trust/v0.3`)
**Fields:** `authorized_reviewers`, `supported_checkers` (each entry is checker, version and provenance), and `authorizations`.

**Authorization types:**

| Type | Bound fields |
|---|---|
| `review-authorization` | po_id, context_digest, review_sha256, reviewer |
| `promotion-authorization` | po_id, from, to, context_digest |
| `machine-check-authorization` | po_id, context_digest, checker_context_digest |
| `historical-amendment` | kind, record_id, old_digest, new_digest |

**Common fields:** every authorization carries `auth_id`, `type` and `scope`, where scope is `synthetic` or `bqs`.

**Rejection rules:**
- Unknown type → `AUTH_TYPE_UNKNOWN`.
- Duplicate `auth_id` → `AUTH_DUPLICATE_ID`.
- Empty or missing fields → schema errors.
- Self-claim keys → `SELF_REPORTED_RESULT`.
- **Any defect disables the whole policy (fail-closed).**

**Synthetic versus real:**
- `synthetic` scope applies only to IDs matching `PO-SYN…`, `A-SYN…` or `T-SYN…` (`SYNTHETIC_SCOPE_VIOLATION`). A synthetic fixture can never authorize a real BQS obligation.
- `bqs` scope is **disabled** in this build (`BQS_AUTHORIZATION_ENABLED = False`, giving `BQS_AUTHORIZATION_DISABLED`).
- MACHINE-CHECKED needs `--allow-machine-checked` **and** a synthetic ID. Real BQS obligations stay frozen.

**Machine-check (FV-F06):**
- The supported checker binds provenance.
- The authorization binds the CCD, so any change to invocation, provenance, artifact, log, theorem, assumptions, TCB or dependencies makes it stale.
- Invocations are never executed.

## Trust boundary (FV-F10)
- The trust policy is supplied only through `--trust`, together with an operator pin `--trust-sha256` (`TRUST_PIN_REQUIRED`, `TRUST_PIN_MISMATCH`).
- After `realpath` (symlinks resolved), it must lie **outside the repository** (`TRUST_IN_REPOSITORY`).
- Registry content cannot name or select a trust policy.
- Registry files themselves are resolved with repository confinement (`PATH_ESCAPE` for symlinked registry files).

**Residual trust:**
- the operator, who chooses and pins the policy;
- the execution environment: interpreter, filesystem and OS;
- review and checker honesty and competence;
- checker soundness.

**None of these is verified by the tool.**
