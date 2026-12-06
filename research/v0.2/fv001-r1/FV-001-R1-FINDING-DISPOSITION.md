# FV-001-R1 — Supervisor finding disposition

"Reproduced" means a computed test in `FV-001-R1-TEST-RESULTS.txt`, part R, run against the preserved v0.2 validator.

| Finding | Reproduced | Remediation in v0.2-r1 | Verdict |
|---|---|---|---|
| FV-F05 Semantic assumption substitution | Yes: an authorized review stays accepted after substitution; canonical legacy accepts a modified assumption | Pinned assumption registry plus amendment authorization. The PCD binds full assumption records, so reviews and promotions go stale (tests N1–N3b) | **Remediated** |
| FV-F06 Incomplete machine-check binding | Yes: invocation, provenance, assumption and TCB changes are all accepted | The CCD binds the PCD and every checker field, and supported checkers bind provenance (tests N10–N12). Invocations are never executed; BQS MACHINE-CHECKED stays frozen | **Remediated** |
| FV-F07 Mutable dependencies, limitations and TCB | Yes: a removed dependency, a changed TCB trust status and replaced gaps are all accepted | All three registries pinned; per-field semantic diff; reviewed limitations retained; dependency context propagates (tests N4–N9 plus canonical cases) | **Remediated** |
| FV-F08 Unrestricted legacy compatibility | Yes: `not-a-real-file` is accepted as descriptive | Exemptions apply only to items byte-equal to the pinned baseline; historical evidence is append-only (tests N13, N14, N14b) | **Remediated** |
| FV-F09 Duplicate JSON keys | Yes: v0.2 accepts duplicate keys | Duplicate keys at every level, and NaN/Infinity, are rejected in registries, reviews and trust policies (tests N15a–e) | **Remediated** |
| FV-F10 Trust-policy boundary | Yes: v0.2 accepts a repository-local policy (a hardening issue, not an autonomous bypass) | External, `realpath`-checked, operator-pinned policy; fail-closed; residual trust documented (tests N16a–d) | **Remediated** |
| FV-F11 Bytecode in the delivery archive | Yes: the `.pyc` is in the FV-001 archive and manifest but absent from the Git diff | `-B` execution; release set taken from the Git-tracked list; four-way set-equality check; historical artifact preserved | **Remediated** |
