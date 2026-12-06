# CP4 integrated obligation register (CP4A–CP4E; the canonical registry is unchanged)
**Status key:**
- SPEC = specification-level remediation (no mathematical closure)
- OPEN / CANDIDATE / PROPOSED / UNRESOLVED / CITED-THEOREM / CERTIFIED-NUMERIC = historical or local status (preserved)

| ID | Source | Status | Required evidence | Depends on | Roadmap |
|---|---|---|---|---|---|
| PO-A2-001 | Canonical | OPEN | Adv_A2(2^128) < ½ | L-COV, A-SIG, BIND1, HID1, PO-BIND | A2 |
| PO-A3-001 | Canonical | OPEN | Adv_A3(2^128) < ½ | L-COV-A3, A-SIG-A3, DS2/DS3 | A3 |
| PO-A4-001 | Canonical | OPEN | Adv_A4(2^128) < ½ under specified reuse | L-COV-A4, A-SIG-A4, BIND2, T2-DUP | A4 |
| PO-H320-001 | Canonical | CITED-THEOREM | — | — | — |
| PO-H320-002 | Canonical | CANDIDATE | Review | — | CP5 |
| PO-H320-003/004/005 | Canonical | OPEN | Hidden-input, depth-32 and any-target theorems | A-ENT | CP5 |
| PO-H320-006 | Canonical | CANDIDATE | Domain-separation review | — | CP5 |
| PO-KEY-001 | Canonical | OPEN | Key-search bound in query units | F-126 | CP5 / CP7 |
| PO-BIND-001 | Canonical | CANDIDATE | Serialization injectivity review | — | CP6 |
| PO-BIND-002/003 | Canonical | OPEN | Digest binding; chain binding | F-V02-051 | CP6 |
| PO-FORS-001 | Canonical | CERTIFIED-NUMERIC (conditional) | Not ITSR | — | — |
| PO-SIG-001…004 | Canonical | OPEN | Quantum EUF-CMA; ITSR; DSPR; SHA-2 | — | — |
| PO-SIG-005 | Canonical | CITED-THEOREM | — | — | — |
| O-CP4A-DS1/2/3 | CP4A (DS2 restated CP4D) | OPEN | Shared-H_512 separation; PRF_msg; adaptive ITSR | O-CP4D-RO1 | A2–A4 |
| O-CP4B-BIND1 | CP4B | OPEN | Post-disclosure binding | PO-H320-003/004 | A2–A4 |
| O-CP4C-HID1 | CP4C | OPEN | Hidden-leaf conditions under disclosure | A-ENT, T2-DUP | CP5 / A2–A4 |
| O-CP4D-RO1 | CP4D | OPEN | Compression-level ↔ whole-message RO relation | — | A3 |
| O-CP4E-BIND2 | CP4E (new) | OPEN | Shared-root binding | BIND1, AMB-17/19 | A4 |
| R-QA1–3 | CP4D | OPEN | Reduction-overhead statement and inventory | F-126 | All |
| L-COV / L-COV-A3 / L-COV-A4 | CP4C / D / E | PROPOSED | Coverage proofs | AMB resolution, A1-INC review | A2–A4 |
| P-REL | CP4D | PROPOSED | Conditions (i)–(v) | AMB-2/6/14 | A2–A3 |
| A-SIG / A-SIG-A3 / A-SIG-A4 | CP4C / D / E | UNRESOLVED | Explicit-constant multi-key theorem in BQS units | PO-SIG-* | — |
| A-AUTH-SIGN | CP4E (new) | NAMED, not adopted | Owner decision | AMB-10 | CP6 |
| F-126 | Earlier | OPEN | Unit conversion | — | All |
| F-V02-041…046 | CP4A review | SPEC (CP4B addendum); mathematical items carried in BIND1, P-REL, A-SIG | — | — | — |
| F-V02-047…051 | CP4B review | OPEN (047, 049, 050); SPEC-documented, mathematically open (048, 051) | — | — | CP6 (051) |
| F-V02-052…056 | CP4C review | SPEC (CP4D) | — | — | — |
| F-V02-057…061 | CP4D review | SPEC (CP4E §3–4, A-SIG-A4) | — | — | — |
| AMB-1…22 | CP4C / D / E | OPEN | Owner / CP6 decisions | — | CP6 / Owner |
