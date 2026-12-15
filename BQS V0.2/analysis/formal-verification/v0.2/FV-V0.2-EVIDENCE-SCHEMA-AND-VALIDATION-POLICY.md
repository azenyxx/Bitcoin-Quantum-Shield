# FV v0.2 — Evidence schema and validation policy

## Registry schema (strict, fail-closed)
The three V0.1 files keep their schema identifiers.

**Obligation record**
- Required fields and types:

  | Field | Type |
  |---|---|
  | `id`, `title`, `statement`, `experiment`, `bound_direction`, `status` | non-empty str |
  | `depends_on`, `assumptions`, `remaining_gaps`, `acceptance_criteria` | list of non-empty str |
  | `evidence` | list of objects |

- Optional: `tcb` (list of str).
- Unknown fields cause `SCHEMA_UNKNOWN_FIELD`.

**Assumption record:** `id`, `statement`, `type`; optional `note`.

**TCB record:** `id`, `component`, `category`, `trust_status`; optional `evidence` (descriptive text, labelled LEGACY-DESCRIPTIVE).

**Identifiers**
- Formats: `PO-…`, `A-…` and `T-…`, using uppercase alphanumeric segments.
- Identifiers must be unique across all three files.

**Structural checks:** unknown dependencies, assumptions and TCB references are rejected, and dependency cycles are detected.

**Malformed input:** malformed JSON, missing files and wrong types produce coded diagnostics and exit code 1. They never produce an uncaught exception.

## Evidence-type allowlist
Any other type causes `EVIDENCE_TYPE_UNKNOWN`.

| Type | Required fields (strict) | Meaning and limits |
|---|---|---|
| document | ref, sha256 | A repository file such as a proof write-up or specification |
| literature | ref (citation), locator (theorem or section) | A published result. Optional artifact_ref plus artifact_sha256 for a pinned copy |
| test | ref, sha256 | Test source or result. **Never proof** |
| model-run | ref, sha256 (optional output_ref plus output_sha256) | A numerical script run |
| numeric-certificate | ref, sha256, output_ref, output_sha256 | A certified computation. It does not prove the underlying theorem |
| review-record | ref, sha256 | An independent review file (schema `bqs-fv-review/v0.2`) |
| checker-run | artifact_ref, artifact_sha256, checker, checker_version, provenance, theorem_id, invocation, log_ref, log_sha256, verification_record_id | A machine-check claim. The invocation is text only and is **never executed** |

**Self-reported fields are rejected** (`SELF_REPORTED_RESULT`) in evidence, review and trust records: `authorized`, `approved`, `verified`, `success`, `exit_code`, `passed`, `result`, `status`.

## Repository-confined resolution
Every evidence path is repository-relative POSIX text.

| Input | Diagnostic |
|---|---|
| Absolute path (`/…`, `~…`, `C:…`) | `PATH_ABSOLUTE` |
| Any `..` component | `PATH_TRAVERSAL` |
| Empty or `.` components, surrounding whitespace, backslashes or control characters | `PATH_MALFORMED` |
| A path whose `realpath` leaves `realpath(root)`, including through a symlink | `PATH_ESCAPE` |
| A missing or non-regular file | `EVIDENCE_MISSING` |

- Symlinks that stay inside the repository are allowed.
- Digests must be 64-character lowercase hexadecimal and must equal the file's SHA-256; otherwise `HASH_MISMATCH`.
- Path diagnostics are reported even when another field of the same record is invalid.

## Review records (FV-F02)
**Required fields:** schema, po_id, statement_sha256 (SHA-256 of the exact statement text), experiment, assumptions, artifact_ref, artifact_sha256, reviewer, decision (`ACCEPT` / `ACCEPT-WITH-LIMITATIONS` / `REJECT`) and limitations.

**Integrity checks:**

| Check | Failure |
|---|---|
| Reviewed obligation | `REVIEW_WRONG_OBLIGATION` |
| Statement digest | `REVIEW_STATEMENT_MISMATCH` |
| Experiment and assumptions | `REVIEW_SCOPE_MISMATCH` |
| The reviewed artifact still hashes to artifact_sha256 | `REVIEW_STALE_ARTIFACT` |
| The artifact is one of the obligation's document evidence items | `REVIEW_ARTIFACT_NOT_EVIDENCE` |

**Authorization is separate from integrity.**
- A record is authorized only if the operator-supplied trust policy (`--trust`, schema `bqs-fv-trust/v0.2`) lists the reviewer and the exact (po_id, review SHA-256, reviewer) triple.
- A trust policy inside the registry directory is refused (`TRUST_IN_REGISTRY`). The registry therefore cannot authorize its own review.
- Integrity and authorization still do **not** establish reviewer competence or mathematical correctness.

## Outputs
- Validation is read-only.
- The JSON report and preview are deterministic (sorted keys and order, no timestamps).
- `generate-preview` writes nothing if mandatory validation fails.
