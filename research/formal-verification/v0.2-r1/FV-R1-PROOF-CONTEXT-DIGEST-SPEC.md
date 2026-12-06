# Proof Context Digest (PCD) — `bqs-fv-proof-context/v1`

**Purpose:** to identify the exact qualification context that a review, promotion or machine-check authorization refers to. **A digest does not prove mathematical correctness.**

## Canonical serialization
- UTF-8 JSON with sorted object keys, `(",", ":")` separators and no NaN or Infinity (`allow_nan=False`).
- Every digested object carries explicit `schema` and `digest_version` fields.
- Concatenation is never used, so there is no ambiguity about where one field ends and the next begins.

**Collections**
- `*_seq` fields are **ordered**, and their order is significant: `acceptance_criteria_seq`, `remaining_gaps_seq`.
- `*_set` fields are **unordered**. They are serialized sorted, by ID or by canonical bytes.
- Duplicate entries in an unordered reference set (`depends_on`, `assumptions`, `tcb`) are rejected with `DUPLICATE_REFERENCE`.
- Duplicate IDs are rejected with `DUPLICATE_ID`.

## PCD body (digest = `"pcd1:" + SHA-256(canonical body)`)

```
{schema: "bqs-fv-proof-context/v1", digest_version: 1,
 obligation: {id, title, statement, experiment, target_status, bound_direction,
              acceptance_criteria_seq, remaining_gaps_seq},
 assumptions_set:  [{id, record: <full assumption record: statement, type, note>}],
 tcb_set:          [{id, record: <full TCB record: component, category, trust_status, evidence>}],
 dependencies_set: [{id, status, context_digest: PCD(dependency)}],
 evidence_set:     [{record: <evidence item>, ref_resolved_sha256 / output_ref_resolved_sha256 / artifact_ref_resolved_sha256}]}
```

- `evidence_set` excludes review-record and checker-run items. This avoids circular dependencies.
- Resolved digests are computed from the current repository files, or `null` when a file does not resolve inside the repository.
- **Recursion:** dependency cycles are detected first. Obligations in or above a cycle get no PCD (`CONTEXT_UNAVAILABLE`), so they cannot be authorized.
- **Propagation:** a change anywhere in a dependency's context changes every dependent PCD and invalidates their authorizations. That includes its status, assumptions, TCB, gaps, criteria and evidence.

## Layered binding (no circular digests)
| Layer | Binding |
|---|---|
| 1. Qualification context | PCD |
| 2. Review record (`bqs-fv-review/v0.3`) | Carries `context_digest` = PCD. Its file SHA-256 is pinned by the registry evidence item |
| 3. Review authorization | Binds `(po_id, context_digest, review_sha256, reviewer)` |
| 4. Checker context digest (CCD, `"ccd1:"`, `bqs-fv-checker-context/v1`) | Binds `po_id`, PCD, `theorem_id`, the artifact reference and SHA-256, checker, version, provenance, invocation, and the log reference and SHA-256 |
| 5. Machine-check authorization | Binds `(po_id, context_digest, checker_context_digest)` |
| 6. Promotion authorization | Binds `(po_id, from, to, context_digest)` |
| 7. Historical amendment | Binds `(kind, record_id, old_digest, new_digest)`, where record digest = `"rd1:" + SHA-256(canonical {schema: "bqs-fv-record/v1", kind, record})`. For obligations, the record is the semantic view: every field except status and evidence |

**Stale bindings:** a context or record mismatch produces `REVIEW_CONTEXT_STALE`, `AUTH_CONTEXT_STALE`, `MACHINE_CHECK_AUTH_STALE` or `UNAUTHORIZED_PROMOTION`.
