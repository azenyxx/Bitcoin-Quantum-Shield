# BQS V0.2 — Reproduction guide

Run every command from the repository root, using Python 3.10 or later with **no bytecode**: `python3 -B -I`. No third-party Python packages are needed. On macOS, use `shasum -a 256` in place of `sha256sum`.

## Expected successful checks
| Check | Command | Expected |
|---|---|---|
| Public-release manifest (V0.2) | `sha256sum -c PUBLIC-RELEASE-MANIFEST-V0.2.sha256` | All entries OK |
| Mathematical Model V7 | `python3 -B -I research/v0.2/cp2f/bqs_qsec_models_v7.py` | `MANDATORY CHECKS: 107 run, 107 passed, 0 failed`; exit 0 |
| CP2E numerics | `python3 -B -I research/v0.2/cp2e/cp2e_eval.py` | `RESULT: ALL CHECKS PASSED` (25 checks); output byte-identical to `cp2e_eval_output.txt` |
| CP3A evidence | `python3 -B -I research/v0.2/cp3a/cp3a_evidence.py .` | `CHECKS: 10 run, 10 passed, 0 failed` |
| FV-001 suite | `python3 -B -I research/formal-verification/v0.2/test_fvmap_v02.py .` | `TOTAL: 87/87 passed` |
| Legacy validation (R1) | `python3 -B -I research/formal-verification/v0.2-r1/fvmap_v02r1.py validate --root . --mode legacy` | `"valid": true`; exit 0 |
| Delta manifests CP2A–CP3A | `for d in cp2a cp2b cp2b-r1 cp2c cp2d cp2e cp2f cp3a; do (cd research/v0.2/$d && sha256sum -c DELTA-MANIFEST.sha256); done` | All OK |
| FV-001-R1 delta manifest | `sha256sum -c research/v0.2/fv001-r1/DELTA-MANIFEST.sha256` | 12/12 OK (repository-relative paths) |
| Verification Map regeneration | `python3 -B -I research/formal-verification/v0.2-r1/fvmap_v02r1.py generate-preview --root . --mode legacy --out /tmp/prev --overlay research/v0.2/cp2f/CP2F-PROOF-OBLIGATION-DISPOSITION.md --overlay research/v0.2/cp3a/CP3A-PROOF-OBLIGATION-DISPOSITION.md --overlay research/v0.2/cp3a/CP3A-A1-SECURITY-THEOREM.md && cmp /tmp/prev/VERIFICATION-MAP-V0.2-R1-PREVIEW.json research/formal-verification/v0.2-r1/preview/VERIFICATION-MAP-V0.2-R1-PREVIEW.json` | Identical (likewise for `.md`) |
| Figures | `python3 -B docs/v0.2/figures/generate_figures_v02.py && git diff --exit-code docs/v0.2/figures` | No differences |

## Expected failures (by design)
| Check | Command | Expected |
|---|---|---|
| Strict validation of the historical registry | `python3 -B -I research/formal-verification/v0.2-r1/fvmap_v02r1.py validate --root . --mode strict` | **Exit 1.** Missing modern qualification records (hashes, locators) are listed as visible findings. This is not a regression |
| V0.1 manifest on the publication tree | `sha256sum -c PUBLIC-RELEASE-MANIFEST.sha256` | 664/665. Only `README.md` differs, because it received the V0.2 section |
| CP1 manifest on the publication tree | `sha256sum -c research/v0.2/V0.2-CP1-MANIFEST.sha256` | 683/684. Only `README.md` differs |
| FV-001 delta manifest on the publication tree | `sha256sum -c research/v0.2/fv001/DELTA-MANIFEST.sha256` | 12/13. The generated `.pyc` it lists is intentionally excluded from the publication (see the hygiene report) |

To verify the historical manifests **completely**, use the original artifact sets:
- **V0.1, CP1 and the delta manifests at the research baseline:** use the preserved V0.1 and CP1 research archives and the relevant original delta archives. The local research revision `0e2d8d6bc926303f855bd2c4bfa3f70ac30c5ce6` is not required to be available in a public clone. For the original FV-001 manifest, use its original archive, including the excluded bytecode.
- **FV-001:** extract the preserved `BQS-V0.2-FV-001-DELTA.tar.gz` (SHA-256 `213ce51f…522a`) and run its manifest there.
- **CP2F cumulative:** use the separately preserved `BQS-V0.2-CP2F-H320-CUMULATIVE.tar.gz` and its detached manifest (743 entries).

## Checks that need separately preserved historical archives
- **FV-001-R1 suite:** `python3 -B -I research/formal-verification/v0.2-r1/test_fvmap_v02r1.py . /path/to/BQS-V0.2-FV-001-DELTA.tar.gz` → `NEW R1 CHECKS: 74/74`, plus the historical suite at 87/87. Its FV-F11 reproduction reads the historical FV-001 archive, which is not committed to the repository (`*.tar.gz` is gitignored).

## Not executed during publication preparation
- Rust and C++ test suites from V0.1 (`cargo test` and others). They were unchanged by V0.2 and not rerun.
- Bitcoin Core builds. They are out of scope; L4 is BLOCKED.
