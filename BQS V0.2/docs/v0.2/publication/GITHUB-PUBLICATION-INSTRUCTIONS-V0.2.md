# GitHub publication instructions (for the Owner; nothing has been pushed)

**Target:** `https://github.com/azenyxx/Bitcoin-Quantum-Shield`. **Proposed branch:** `research/v0.2-h320-milestone`.

**Do not force-push.** Do not move or recreate the `v0.1.0-research` tag. Do not merge without independent publication review.

## 1. Verify the remote baseline (Owner)
```
git fetch origin --tags
git rev-parse origin/main                          # publication was prepared against 526a477
git rev-parse 'v0.1.0-research^{commit}'           # expected bab6dc6…
git merge-base --is-ancestor 526a477 origin/main && echo "526a477 is in remote main"
```
- **If `origin/main` equals `526a477`:** continue.
- **If main has moved:** do not rebase silently. Review the new commits. Then either rebase the publication branch, which requires regenerating `PUBLIC-RELEASE-MANIFEST-V0.2.sha256` and rerunning the pre-merge checks, or ask for an updated candidate.

## 2. Create the branch from the candidate
**Use the reviewed candidate archive only, on a clean checkout of `526a477`.** Do not push the local research branch or its history. Verify the archive against its detached manifest before overlaying the files. Use a separate clean clone or worktree, with no unrelated untracked files:
```
git checkout -b research/v0.2-h320-milestone 526a477
tar -xzf BQS-V0.2-H320-RESEARCH-PUBLICATION-CANDIDATE.tar.gz
git add --pathspec-from-file=docs/v0.2/publication/PUBLIC-FILE-ALLOWLIST-V0.2.txt
git diff --cached --check -- README.md docs/v0.2 PUBLIC-RELEASE-MANIFEST-V0.2.sha256
# Historical research files can retain recorded trailing whitespace. Do not rewrite them.
# Run pre-merge checks and a dedicated secret scan before committing.
git commit -F docs/v0.2/publication/COMMIT-MESSAGE-V0.2.txt
```

## 3. Pre-merge verification (on the branch)
```
sha256sum -c PUBLIC-RELEASE-MANIFEST-V0.2.sha256
python3 -B -I research/v0.2/cp2f/bqs_qsec_models_v7.py
python3 -B -I research/v0.2/cp2e/cp2e_eval.py
python3 -B -I research/v0.2/cp3a/cp3a_evidence.py .
python3 -B -I research/formal-verification/v0.2/test_fvmap_v02.py .
python3 -B -I research/formal-verification/v0.2-r1/fvmap_v02r1.py validate --root . --mode legacy
git diff --name-status 526a477 HEAD | grep -v '^A' # expect only:  M  README.md
find . -name '__pycache__' -o -name '*.pyc' | grep -v '^./.git' | wc -l   # expect 0 tracked; ignored caches are not committed
```
Then open the Pull Request with the title and body in `PULL-REQUEST-DESCRIPTION-V0.2.md`.

## 4. Post-merge verification (on main)
```
git fetch origin && git checkout main && git pull --ff-only
sha256sum -c PUBLIC-RELEASE-MANIFEST-V0.2.sha256
git rev-parse 'v0.1.0-research^{commit}'           # unchanged
python3 -B -I research/v0.2/cp2f/bqs_qsec_models_v7.py
```
**No release tag is proposed.** Creating a V0.2 tag needs separate Owner authorization.
