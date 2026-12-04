# CP8E-R1 Public Packaging Report — Bitcoin Quantum Shield v0.1.0-research

**STATUS: PARTIAL.** The package content is complete, but two publication blockers remain (below).

**Release verdict: QSEC128-NOT-ESTABLISHED.**
- Native L4: BLOCKED / NOT QUALIFIED.
- Shield: synthetic-fixture research prototype.
- No independent cryptographic audit; Astra CP9 deferred.
- Experimental outputs must never be funded on stock networks.
- No GitHub publication was performed.

| Item | Result |
|---|---|
| Baseline | RC1 archive 3338a2e9…ed66 verified; commit 824b500; manifest 628/628 |
| Preservation | No implementation, protocol, test, model or historical-evidence change. The root README was moved byte-identically to docs/archive/README-CP1.md (sha256 2e04036a…854a) |
| F-129 README | new public README |
| F-130 License | MIT LICENSE (Copyright (c) 2026 Cyberdyne Systems) for BQS-owned material; THIRD_PARTY_NOTICES.md carries the Bitcoin Core MIT notice (patch context) and the Fireblocks PQB notice (referenced only, not included). SECURITY, CONTRIBUTING, CHANGELOG, ROADMAP added |
| F-131 Portable indices | `build_*_v2.py` plus the frozen provenance snapshot (ae86f27) and the verified ledger. Regenerated from an extracted archive **without .git**: 15 archive hashes, 20 UNAVAILABLE, row-identical to the RC1 register (cp8e-r1/portable_validation.txt). v1 scripts and outputs are preserved |
| F-132 Overlay | docs/audit/FINDINGS-DISPOSITION-OVERLAY-V0.1.md covers F-54, F-55, F-71, F-72, F-86, F-99, F-100, F-101, F-105, F-106, F-112, F-119, F-121, F-124 and F-129–F-134, typed as MATH / IMPL / INTEG / DOC / TEST |
| F-133 Technical report | docs/report/ holds the report, six SVG charts (checked: no scripts), the generator and the ledger (which matches all 15 local archive-hash records). Numbers cross-checked against repository evidence: SEC 128.1077, QSEC 64.0538, 2^47.198, $3.06, 199/201, 64.85, 1,508 vB, 7,591 vB, CP6 sign 539.6 ms, 7,667,872 → 479,242 parsed bytes, 2^-60.678, 119.415, FORS bounds, 258.697. Corrections: p shown at repository precision (2^-45.4259 instead of 2^-45.425859); license, open-source and publication rows; portability and build-log disclosure. Broad RC1 claims superseded in docs/public/CLAIMS-ERRATA-V0.1.md. The Fireblocks comparison table is preserved |
| F-134 Reproducibility | References to unavailable files corrected in the errata (archive-hash files, /home/claude/btc/l4src, third_party/pqb). The CP8E build log is empty and preserved unchanged. Locked builds (`--locked`). Charts regenerate with matplotlib 3.11.2, but not byte-identically (different SVG output). Public manifest PUBLIC-RELEASE-MANIFEST.sha256. **No self-hash inside the archive**; the archive SHA-256 is delivered separately |
| Exclusions | No .git, target/, venv, third_party/pqb, datadirs, chainstate, keys or binaries (git-archive of tracked files) |

**Publication blockers.**
- **B-1:** the redistribution terms of the NIST ACVP-Server test data (tests/native/acvp/…json) were not verified. Resolve by verifying the terms, or by excluding the file and referencing it by commit and hash.
- **B-2:** the Owner must attest ownership of the BQS-authored material and of the supervisor-supplied report package, so that the MIT grant is valid.

**Resources.** The percentage cannot be measured. Wall time about 232 s of commands. 6 of 6 tool calls including delivery. No subagents, no spend.

**Interpretation calls.**
- The RC1 documents are treated as historical and left unchanged; current claims live in the README, the technical report and the errata.
- The technical report is placed at docs/report/ so its relative chart links resolve.
