# FV-R1 — Release hygiene (FV-F11)

- **Run with `python3 -B`** or `PYTHONDONTWRITEBYTECODE=1`. The suite also sets `sys.dont_write_bytecode`.
- **The release file set is the Git-tracked file list** (`git ls-files <delta dirs>`). It is not a directory walk. `__pycache__/` and `*.pyc` are already gitignored.
- **The manifest and archive are built from that list.** The packaging step checks that these four file sets are equal:
  1. the Git changes (base..head);
  2. the manifest entries plus the manifest itself;
  3. the archive members;
  4. the tracked files.

  It also checks that no `.pyc` file or `__pycache__` directory is present.
- **Excluded packaging metadata (intentional):** the tar archive contains no directory entries. Owner, group and mtime are normalized (`--owner=0 --group=0 --numeric-owner --mtime=2026-12-06`). Nothing else is excluded.
- **Historical:** the FV-001 archive and manifest, which include `research/formal-verification/v0.2/__pycache__/fvmap_v02.cpython-313.pyc`, are preserved unchanged. That ignored workspace file is kept so the FV-001 manifest still verifies, and it is **not** part of any R1 deliverable.
