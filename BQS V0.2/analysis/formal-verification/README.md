# BQS Formal Verification Architecture (v0.1)

- **Canonical data:**
  - [PROOF-OBLIGATIONS-V0.1.json](PROOF-OBLIGATIONS-V0.1.json)
  - [ASSUMPTION-REGISTRY-V0.1.json](ASSUMPTION-REGISTRY-V0.1.json)
  - [TCB-MAP-V0.1.json](TCB-MAP-V0.1.json)
- **Generated:** [VERIFICATION-MAP-V0.1.json](VERIFICATION-MAP-V0.1.json) and [VERIFICATION-MAP-V0.1.md](https://github.com/azenyxx/Bitcoin-Quantum-Shield/blob/f5dfa7a77b8917d72b873947d343516db4eb9e94/research/formal-verification/VERIFICATION-MAP-V0.1.md).
- **Tool:** `python3 -I tools/fvmap.py validate|generate|selftest research/formal-verification` (standard library only; deterministic).

**Validation rules:**
- duplicate IDs;
- invalid or missing dependencies, assumptions and TCB references;
- missing fields, evidence or evidence files;
- test-only evidence promoting to proof-class statuses;
- MACHINE-CHECKED without a reproducible checker run (command, artifact, checker);
- closed status over open dependencies;
- dependency cycles.

**Status vocabulary:** OPEN, BLOCKED, SPECIFIED, CANDIDATE (sketch, unreviewed), EMPIRICAL (tests only), CITED-THEOREM (published, not re-executed), CONDITIONAL-PAPER (reviewed proof under listed assumptions), CERTIFIED-NUMERIC, MACHINE-CHECKED.

Phil verification-map materials have **not** been integrated. That may happen in a later checkpoint, after the materials are received and reviewed.
