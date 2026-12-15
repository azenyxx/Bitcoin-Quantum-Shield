# Proposed Pull Request

**Title:** Research: BQS V0.2 H320 milestone — conditional commitment theorem, restricted A1-R, FV architecture V0.2-R1 (experimental)

**Body:**

This PR adds the V0.2 research milestone. It is **experimental research and not for real funds**.

- **Restricted A1-R: conditional analytical qualification.**
- **Full BQS: QSEC128-NOT-ESTABLISHED.**
- **Machine-checked BQS cryptographic proofs: 0.**

### Contents (additive; only `README.md` is modified)
- `research/v0.2/`: CP1–CP3A research artifacts, FV-001 and FV-001-R1 records, including candidate results and their corrective addenda.
- `research/formal-verification/`: V0.1 registries and the historical validator (CP1); the hardened validators `v0.2/` and `v0.2-r1/`; the Verification Map V0.2-R1 preview.
- `docs/v0.2/`: the technical report, research summary, reproduction guide, five reproducible SVG figures (standard-library generator) and publication documents.
- `PUBLIC-RELEASE-MANIFEST-V0.2.sha256`: SHA-256 of every file in the public tree except itself.
- `README.md`: one added section, "V0.2 research milestone".

### Claims (conditional; candidates pending independent review)
- Integrated H320 bound ≤ 6 × 10^-7 at Q = 2^128.
- Conditions: random-oracle SHA-2, A-SEED-IND, K = L preassigned keys, no reuse, pre-disclosure (no key, leaf, authentication path, signature or internal node disclosed), seed-independent initial public/auxiliary data and topology (except data derived from the published roots), no oracle-dependent advice, and the specification-conformant verifier, and the theoretical envelope T ≤ 2^40, d ≤ 32, L ≤ 2^72.

### Not claimed
- Complete 128-bit BQS security or post-disclosure security.
- Production readiness or a qualified seed source.
- Formal verification of the proofs.
- Real-SHA-2 equivalence to a random oracle.
- Consensus enforcement of witness v3.
- Physical attack costs.

### Verification
| Check | Result |
|---|---|
| `sha256sum -c PUBLIC-RELEASE-MANIFEST-V0.2.sha256` | All OK |
| V7 | 107/107 |
| CP2E | 25/25 |
| CP3A | 10/10 |
| FV-001 | 87/87 |
| FV-001-R1 | 74/74 (needs the preserved FV-001 archive) |
| Legacy validation | Valid |
| Strict validation | Exit 1 by design (visible findings) |

The V0.1, CP1 and FV-001 manifests differ only where documented: README for V0.1 and CP1, the excluded `.pyc` for FV-001. Details are in `docs/v0.2/REPRODUCTION-GUIDE-V0.2.md`.

### Licensing
MIT scope and third-party notices are unchanged. No external papers are redistributed.
