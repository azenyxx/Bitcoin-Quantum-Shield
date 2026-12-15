# Formal Verification Architecture v0.2 (FV-001)

This directory is additive. The historical validator `../tools/fvmap.py` and all V0.1 registry files are unchanged.

| File | Purpose |
|---|---|
| `fvmap_v02.py` | Hardened validator and preview generator (standard library only, deterministic, read-only by default) |
| `test_fvmap_v02.py` | Regression suite. Run as `python3 -I test_fvmap_v02.py <repo_root>`; any failure exits nonzero |
| `FV-V0.2-EVIDENCE-SCHEMA-AND-VALIDATION-POLICY.md` | Evidence types, fields, path confinement, digests |
| `FV-V0.2-STATUS-PROMOTION-POLICY.md` | Status dimensions, promotion authorization, machine-check evidence policy, trust boundary |
| `FV-V0.2-HISTORICAL-COMPATIBILITY.md` | Legacy mode versus strict mode |
| `preview/` | Generated Verification Map V0.2 **preview** (JSON and Markdown) |

To regenerate the preview:

```
python3 -I fvmap_v02.py generate-preview --root <repo> --mode legacy --out preview \
  --overlay research/v0.2/cp2f/CP2F-PROOF-OBLIGATION-DISPOSITION.md \
  --overlay research/v0.2/cp3a/CP3A-PROOF-OBLIGATION-DISPOSITION.md \
  --overlay research/v0.2/cp3a/CP3A-A1-SECURITY-THEOREM.md
```

**Validator acceptance does not constitute mathematical proof.**
