# Publication clearance report — BQS V0.2 H320 research milestone (candidate)

**Status: READY FOR INDEPENDENT PUBLICATION REVIEW.** This is not published and not approved; Owner approval is required.

**Baselines:**
- Research baseline: `0e2d8d6bc926303f855bd2c4bfa3f70ac30c5ce6` (branch `v0.2-research`, unchanged).
- Public main assumed: `526a477`. **The remote state was not verified**; the Owner verifies it.

## Checks performed
| Check | Result |
|---|---|
| Secret and credential patterns (private-key PEM, xprv, AWS, GitHub, Slack, OpenAI-style tokens, password/api-key/token assignments) over all 127 pre-existing candidate files plus the publication documents | **0 hits**. Pattern-based only: **no dedicated secret scanner** (gitleaks, trufflehog, detect-secrets) was available. 64-hex strings are SHA-256 digests or V0.1 synthetic fixtures and cannot be told apart from keys automatically |
| Private keys or seed material | None found. The research uses synthetic fixtures only |
| Environment, key or certificate files (.env, .pem, .key, .p12, id_rsa) | None |
| Binaries, bytecode, caches, PDFs, files > 1 MB | None. External papers are not redistributed |
| Absolute local paths | Only in instructional commands of the publication documents (temporary directories). See the list below. None appear in research artifacts |
| Third-party source copies | None in the candidate. `LICENSE` (MIT) and `THIRD_PARTY_NOTICES` are unchanged |
| Unpinned primary sources | CFHL (arXiv:2010.11658) and FIPS 205 page references are disclosed as not hash-pinned |
| Claims review (manual) | README section, report, summary and figures checked against the authorized claims and the mandatory qualification language. The non-claims are stated explicitly |

Absolute-path occurrences (file:line:match):
```
README.md:262:/tmp/bqs-v6.json
README.md:262:/tmp/bqs-v6.md
README.md:263:/tmp/bqs-v6.json
README.md:264:/tmp/bqs-v6.md
README.md:304:/tmp/v6.json
README.md:304:/tmp/v6.md
README.md:305:/tmp/idx.json
README.md:305:/tmp/idx.md
README.md:306:/tmp/reg.json
README.md:306:/tmp/reg.md
docs/v0.2/REPRODUCTION-GUIDE-V0.2.md:16:/tmp/prev
docs/v0.2/REPRODUCTION-GUIDE-V0.2.md:16:/tmp/prev/VERIFICATION-MAP-V0.2-R1-PREVIEW.json
```

## Reproduction (executed on public main `526a477` plus the candidate)
```
$ python3 -B -I research/v0.2/cp2f/bqs_qsec_models_v7.py | tail -1
MANDATORY CHECKS: 107 run, 107 passed, 0 failed
$ python3 -B -I research/v0.2/cp2e/cp2e_eval.py > <tmp>; tail -1 <tmp>; cmp <tmp> research/v0.2/cp2e/cp2e_eval_output.txt && echo byte-identical
RESULT: ALL CHECKS PASSED
byte-identical
$ python3 -B -I research/v0.2/cp3a/cp3a_evidence.py . | tail -1
CHECKS: 10 run, 10 passed, 0 failed
$ python3 -B -I research/formal-verification/v0.2/test_fvmap_v02.py . | tail -1
TOTAL: 87/87 passed, 0 failed
$ python3 -B -I research/formal-verification/v0.2-r1/test_fvmap_v02r1.py . <historical-artifact-directory>/BQS-V0.2-FV-001-DELTA.tar.gz | tail -2
HISTORICAL FV-001 SUITE: 87/87 passed
NEW R1 CHECKS: 74/74 passed, 0 failed
$ python3 -B -I research/formal-verification/v0.2-r1/fvmap_v02r1.py validate --root . --mode legacy | grep -m1 valid
 "valid": true
$ python3 -B -I research/formal-verification/v0.2-r1/fvmap_v02r1.py validate --root . --mode strict > <tmp>; echo strict_exit=$?; python3 -c "import json;d=json.load(open('<tmp>'));print('strict findings:',len(d['errors']))"
strict_exit=1
strict findings: 46
$ python3 -B -I research/formal-verification/v0.2-r1/fvmap_v02r1.py generate-preview --root . --mode legacy --out <tmp> --overlay research/v0.2/cp2f/CP2F-PROOF-OBLIGATION-DISPOSITION.md --overlay research/v0.2/cp3a/CP3A-PROOF-OBLIGATION-DISPOSITION.md --overlay research/v0.2/cp3a/CP3A-A1-SECURITY-THEOREM.md >/dev/null && cmp <tmp>/VERIFICATION-MAP-V0.2-R1-PREVIEW.json research/formal-verification/v0.2-r1/preview/VERIFICATION-MAP-V0.2-R1-PREVIEW.json && cmp <tmp>/VERIFICATION-MAP-V0.2-R1-PREVIEW.md research/formal-verification/v0.2-r1/preview/VERIFICATION-MAP-V0.2-R1-PREVIEW.md && echo preview identical
preview identical
$ sha256sum docs/v0.2/figures/*.svg > <tmp>; python3 -B docs/v0.2/figures/generate_figures_v02.py >/dev/null; sha256sum -c --quiet <tmp> && echo figures identical
figures identical
$ for d in cp2a cp2b cp2b-r1 cp2c cp2d cp2e cp2f cp3a; do (cd research/v0.2/$d && sha256sum -c --quiet DELTA-MANIFEST.sha256) || echo $d FAIL; done; echo CP2A-CP3A delta manifests checked; sha256sum -c --quiet research/v0.2/fv001-r1/DELTA-MANIFEST.sha256 && echo FV-001-R1 12/12 OK
CP2A-CP3A delta manifests checked
sha256sum: research/formal-verification/v0.2-r1/FV-R1-RELEASE-HYGIENE.md: No such file or directory
research/formal-verification/v0.2-r1/FV-R1-RELEASE-HYGIENE.md: FAILED open or read
sha256sum: WARNING: 1 listed file could not be read
$ echo V0.1: $(sha256sum -c PUBLIC-RELEASE-MANIFEST.sha256 2>/dev/null | grep -c ': OK')/665; echo CP1: $(sha256sum -c research/v0.2/V0.2-CP1-MANIFEST.sha256 2>/dev/null | grep -c ': OK')/684; echo FV-001: $(sha256sum -c research/v0.2/fv001/DELTA-MANIFEST.sha256 2>/dev/null | grep -c ': OK')/13; sha256sum -c PUBLIC-RELEASE-MANIFEST.sha256 research/v0.2/V0.2-CP1-MANIFEST.sha256 research/v0.2/fv001/DELTA-MANIFEST.sha256 2>/dev/null | grep -v ': OK' | sort -u
V0.1: 664/665
CP1: 683/684
FV-001: 12/13
README.md: FAILED
research/formal-verification/v0.2/__pycache__/fvmap_v02.cpython-313.pyc: FAILED open or read
$ echo bytecode in publication tree: $(find . -name __pycache__ -o -name '*.pyc' | wc -l)
bytecode in publication tree: 0
$ cd <tmp> && sha256sum -c --quiet PUBLIC-RELEASE-MANIFEST.sha256 && echo 'V0.1 665/665 at research baseline' && sha256sum -c --quiet research/v0.2/V0.2-CP1-MANIFEST.sha256 && echo 'CP1 684/684 at research baseline'
V0.1 665/665 at research baseline
CP1 684/684 at research baseline
$ cd <tmp> && sha256sum -c --quiet research/v0.2/fv001/DELTA-MANIFEST.sha256 && echo 'FV-001 13/13 in original FV-001 archive'
FV-001 13/13 in original FV-001 archive
$ cd <tmp>/BQS-V0.2-CP2F-H320 && sha256sum -c --quiet <historical-artifact-directory>/BQS-V0.2-CP2F-H320-CUMULATIVE-MANIFEST.sha256 && echo 'CP2F cumulative 743/743 in original archive'
CP2F cumulative 743/743 in original archive
```

**Correction.** In the run above, one R1 file (`FV-R1-RELEASE-HYGIENE.md`) was missing from the reconstructed tree because of a filtering error in the preparation script. It is in the candidate. After correction, the FV-001-R1 manifest on the reconstructed tree gives **12/12**.

## Unresolved items (none is a technical blocker)
1. Independent publication review and Owner approval.
2. The remote `main` state, to be verified by the Owner before pushing.
3. Secret scanning was pattern-based; running a dedicated scanner before pushing is recommended.
4. All theorems are candidates pending independent mathematical review. They are labelled as such.

## Independent publication-preparation review (2026-12-06)
- Original candidate SHA-256: a217313cf7156d9293446b0ebe3f4f117194faf97aebf639aa5ad97833f47f00; detached manifest: 131/131. Reconstructed locally from the supplied CP1 baseline (excluding its additive V0.2 directories), the publication manifest verified 795/795. All candidate research files matched the supplied research archives byte-for-byte. The only omitted research file is the previously documented FV-001 bytecode.
- Independently reran V7 (107/107), CP2E (25/25), CP3A (10/10), FV-001 (87/87), FV-001-R1 (74/74). All five output files were byte-identical. Legacy validation exited 0; strict validation exited 1 with 46 errors. The original five SVG files and both preview files regenerated identically.
- Editorial corrections in the reviewed publication candidate: entropy terminology; the complete DS3 overlap sum; full-width transaction-context hashing; explicit A1-R assumptions and admissible information; roadmap aligned with the Owner-approved sequence; archive-only publication instructions; historical-archive reproduction clarification. No proof, model, canonical registry or cryptographic code was changed.
- A separate pattern scan on the original candidate found no matches for common private-key and credential formats. Dedicated secret scanning, live remote-baseline verification, and Owner approval are still pre-push gates. The mathematical theorems remain conditional candidates, not independently machine-verified.
- The revised archive is not the previously reported local publication commit. A local synthetic Git baseline confirmed 131 staged paths (130 additions and README modified); frozen research files retain historical trailing whitespace. Its own detached manifest and regenerated public manifest identify its actual file set.
