# Theorem register
Full hypotheses, scope, proof paths, SHA-256 and engineering obligations are in mathematical-theorem-register.json. CP9 contains 108 accepted structural declarations across five checkpoints (8, 20, 22, 34, 24). The formal directory reproduces the five sources; the CP9 archive supplies their dependencies and checker evidence.

A1Inc.R2.lean — Full typed statements and proofs reproduced verbatim in formal/A1Inc.R2.lean accepted structural declarations.

AuthorizationHistory.lean — Full typed statements and proofs reproduced verbatim in formal/AuthorizationHistory.lean accepted structural declarations.

BQSAMV2Serialization.lean — Full typed statements and proofs reproduced verbatim in formal/BQSAMV2Serialization.lean accepted structural declarations.

ScopedAuthorizationBinding.lean — Full typed statements and proofs reproduced verbatim in formal/ScopedAuthorizationBinding.lean accepted structural declarations.

RustCommit.lean — Full typed statements and proofs reproduced verbatim in formal/RustCommit.lean accepted structural declarations.

Event transfer — P(Wcan) ≤ P(Wres)+P(B). conditional.

Metadata — Pguess(X|Z,M) ≤ m Pguess(X|Z). accepted.

Common simulation — U_i=min(1,δ_i+e_i+Σ_j b_ij). Joint-event probability ≤ min of marginal upper bounds. conditional.

I1 — Distinct generation events have distinct immutable IDs. accepted within model.

I2 — Each key owns at most one reserved occurrence. accepted within model.

I3 — Restore retains original generation. accepted within model.

I4 — Recorded disclosure is monotone. accepted within model.

I5 — Accepted restore preserves controlling history. accepted within model.

I6 — Each signature has a prior matching request and approval. accepted within model.

I7 — Unknown conditions cannot silently become qualified. accepted within model.

Completion — C=∏_{j=0}^{K−1}(1−(j/N)^A); conditional on completion each ordered distinct tuple has probability 1/(N)_K. accepted.

Distinct leaves — Distinct admitted PK.seed implies distinct serialized leaf bytes. accepted.

Reference acceptance — P(accept)≤T(q√(10/M)+1/√M)². accepted.

Projection — Equal messages at corresponding gate positions imply equality of the complete designated 32-byte field. accepted.

H320 — Adv ≤ ε_domain+ε_duplicate+ε_collision+(√ε_ref+2Q′√π_avg)². OPEN integrated.

Objective — For each canonical P, Adv_P(2^128)<1/2 suffices for QSEC-50≥128. objective; unresolved.
