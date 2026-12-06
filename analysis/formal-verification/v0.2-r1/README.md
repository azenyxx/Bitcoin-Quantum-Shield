# Formal Verification Architecture v0.2-r1 (FV-001-R1)

This directory is additive. `../v0.2/` (FV-001), `../tools/fvmap.py` and the three V0.1 registries are unchanged.

| File | Purpose |
|---|---|
| `fvmap_v02r1.py` | Hardened validator and preview generator |
| `test_fvmap_v02r1.py` | Regression suite. Run as `python3 -B -I test_fvmap_v02r1.py <repo> <FV-001 archive>` |
| `FV-R1-PROOF-CONTEXT-DIGEST-SPEC.md` | Proof Context Digest specification |
| `FV-R1-EVIDENCE-AND-AUTHORIZATION-POLICY.md` | Updated evidence, authorization, trust-boundary and legacy policy |
| `FV-R1-RELEASE-HYGIENE.md` | Packaging procedure (no bytecode) |
| `preview/` | Generated Verification Map V0.2-R1 preview (JSON and Markdown) |

Always run with `python3 -B` (or `PYTHONDONTWRITEBYTECODE=1`).

**Validator acceptance does not constitute mathematical proof.**
