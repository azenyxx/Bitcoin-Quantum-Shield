# BQS-V0.2-FV-001-R1 — Report

**Overall: PASS (candidate, pending independent review).** QSEC128-NOT-ESTABLISHED is unchanged for full BQS. No canonical status was changed, no real BQS authorization exists, and the machine-checked BQS proof count is **0**.

## Verdicts
| Finding | Verdict |
|---|---|
| FV-F05 (assumption substitution) | **Remediated** |
| FV-F06 (machine-check binding) | **Remediated** |
| FV-F07 (dependencies, limitations, TCB) | **Remediated** |
| FV-F08 (legacy evidence) | **Remediated** |
| FV-F09 (duplicate JSON keys) | **Remediated** |
| FV-F10 (trust-policy boundary) | **Remediated** (hardening) |
| FV-F11 (bytecode in archive) | **Remediated**; historical FV-001 archive preserved |

All seven findings were first reproduced against the preserved v0.2 validator (11/11 reproduction checks). Details are in FV-001-R1-FINDING-DISPOSITION.md.

## Design
- **Proof Context Digest (`bqs-fv-proof-context/v1`).** It covers the statement, experiment, target status, bound direction, the full assumption and TCB records, the dependency contexts (recursive, with cycles handled first), ordered criteria and gaps, and evidence identities and digests.
- **Layered binding.** Reviews, review authorizations, the checker context digest, machine-check authorizations, promotions and historical amendments each bind the layer below, so there are no circular digests.
- **Historical integrity.** All three registries are pinned. Historical records change only through an amendment authorization, and historical evidence is append-only.
- **Legacy compatibility.** It applies only to the authenticated historical items.
- **Trust policy.** It must be external to the repository, pinned by the operator, and fail-closed.
- **Scope.** Synthetic scope cannot touch real BQS IDs, and real-BQS authorization is disabled.
- **Trust boundary.** Integrity and governance only. A digest is not proof.

## Tests
| Suite | Result |
|---|---|
| Historical FV-001 suite (unchanged) | **87/87** |
| New R1 checks | **74/74** |

The new checks break down as: 11 reproductions, 44 negative, 8 positive (including deterministic digests and renewed authorization) and 11 system checks.

## Interpretation calls
1. Historical obligation fields change only through explicit amendment authorization. None exists for real BQS records.
2. A dependency's status is part of its context, so promoting a dependency invalidates dependent authorizations (conservative).
3. The ignored FV-001 `.pyc` stays in the workspace, because the historical FV-001 manifest lists it.
