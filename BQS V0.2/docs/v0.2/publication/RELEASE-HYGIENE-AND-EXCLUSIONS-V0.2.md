# Release hygiene and exclusion report (V0.2 publication candidate; finding FV-F12)

## Excluded generated files
| Path | SHA-256 (from the historical FV-001 manifest) | Reason |
|---|---|---|
| `research/formal-verification/v0.2/__pycache__/fvmap_v02.cpython-313.pyc` | `d259b35c1f01063d290f80ba923698a80753c95ad32a3cfa54cfeb6354733be2` | Generated CPython bytecode. It is gitignored (`__pycache__/`), was never committed, and is excluded from the publication |

- No other `.pyc`, `__pycache__` or cache directory is in the candidate (0 found).
- All Python reproduction commands use `python3 -B`.

## Historical manifests: preserved, not rewritten
| Manifest | On the publication tree | Full verification requires |
|---|---|---|
| `research/v0.2/fv001/DELTA-MANIFEST.sha256` (13 entries) | **12/13**: the excluded `.pyc` is missing | The original FV-001 archive `BQS-V0.2-FV-001-DELTA.tar.gz` (SHA-256 `213ce51f…522a`). Verified there: 13/13 |
| `PUBLIC-RELEASE-MANIFEST.sha256` (V0.1, 665) | **664/665**: `README.md` gained the V0.2 section | Research baseline `0e2d8d6` (or the V0.1 release). Verified there: 665/665 |
| `research/v0.2/V0.2-CP1-MANIFEST.sha256` (684) | **683/684**: `README.md` | Research baseline `0e2d8d6`. Verified there: 684/684 |
| CP2F cumulative (743, detached) | Not applicable | The original cumulative archive. Verified there: 743/743 |

**None of these historical manifests is claimed to verify fully against the publication tree.** The publication tree is covered by the new `PUBLIC-RELEASE-MANIFEST-V0.2.sha256`, which lists every file except itself, so there is no circular hash.

## FV-F12 — Git diff content versus detached packaging metadata
- The R1 Git diff artifact (`research/v0.2/fv001-r1/FV-001-R1.diff`) reproduces **11 content files**: the first R1 commit.
- The R1 archive holds those 11 files **plus two packaging-metadata files**, `DELTA-MANIFEST.sha256` and `FV-001-R1.diff`. Those two were created after the diff and committed separately.
- The R1 hygiene statement "tracked == archive == git changes == manifest+self (13 files)" compared the Git changes over **both** R1 commits. It does not mean the diff artifact reproduces 13 files.
- The same pattern holds for every earlier delta: its diff covers the content commit, not its own manifest or diff.

## This candidate
- The archive contains exactly the allowlisted files (`PUBLIC-FILE-ALLOWLIST-V0.2.txt`): 130 added files plus the modified `README.md`, relative to public main `526a477`.
- Tar contains no directory entries. Owner, group and mtime are normalized.
- The archive's detached manifest is kept **outside** the archive and is not part of the tree.
