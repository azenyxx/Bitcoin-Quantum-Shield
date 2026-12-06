# FV v0.2 — Historical compatibility specification

**Preserved byte-identically:** `tools/fvmap.py`, `PROOF-OBLIGATIONS-V0.1.json`, `ASSUMPTION-REGISTRY-V0.1.json`, `TCB-MAP-V0.1.json`, `VERIFICATION-MAP-V0.1.json/.md`, and all CP1 and V0.1 manifests. The historical selftest still passes 10 of 10.

## Two distinguishable modes
| Mode | Purpose | Behaviour |
|---|---|---|
| `legacy` | Validate the historical baseline | Same structural, identifier, dependency, assumption, TCB, cycle, allowlist and path-confinement checks |
| `strict` (default) | Qualification-grade validation of new records | All requirements, including hashes, literature locators, review authorization and machine-check policy |

Legacy-mode specifics:
- Evidence without `sha256` is accepted only as **LEGACY-UNHASHED** (path verified to exist inside the repository, contents not pinned).
- A non-path descriptive reference is labelled **LEGACY-DESCRIPTIVE**.
- A literature reference without a locator is recorded as a qualification gap.
- **Every status must equal the pinned baseline.** Promotions are refused even if a trust policy is supplied, and new obligations must be OPEN.

The canonical registry passes legacy mode. In strict mode it shows 46 findings: missing SHA-256 fields and locators, descriptive references, and statuses whose only evidence is legacy. These stay visible as missing modern qualification records. They are not errors in the historical record, and they are not silently accepted.

**Not reinterpreted:** legacy evidence is never presented as newly verified, and no canonical status is changed. The CP2F and CP3A disposition overlays appear in the preview only as `PROPOSED-NOT-MERGED`, with their SHA-256 values.
