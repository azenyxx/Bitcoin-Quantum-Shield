# CP8E-R2 Publication Clearance Report — Bitcoin Quantum Shield v0.1.0-research

**STATUS: PARTIAL.** One blocker remains: **B-2 (Owner attestation) has not been received.**

**Verdict:** QSEC128-NOT-ESTABLISHED. Native L4 BLOCKED / NOT QUALIFIED. Shield is a synthetic-fixture research prototype. No independent cryptographic audit (Astra CP9 deferred). **Not published.**

| Item | Result | Evidence |
|---|---|---|
| Baseline | Public package c92f8172…ee4b, commit 93c5827, manifest 656/656 verified | — |
| **B-1 NIST ACVP** | **RESOLVED.** Commit c719d09… fetched from GitHub. Upstream source file sha256 = fc63f098…d0 (match). Subset sha256 = d496422a…656e (match). The pinned README "License" section permits copying, distribution and modification with the notice intact, a statement of changes, and acknowledgement of NIST. The full notice, NIST acknowledgement, modification statement and no-endorsement statement are in THIRD_PARTY_NOTICES §1. The 56 vectors are preserved; not relicensed under MIT | [acvp_verification.txt](../../evidence/checkpoints/cp8e-r2/acvp_verification.txt), [verbatim notice](../../evidence/checkpoints/cp8e-r2/acvp_license_section_verbatim.txt) |
| **B-2 Owner attestation** | **OPEN.** No separate attestation was supplied with the CP8E-R2 authorization. None was fabricated. The MIT grant takes effect only for BQS-owned material once attested | — |
| F-135 Bitcoin Core | The complete COPYING of v32.1 (f0de87f…) is reproduced verbatim and explicitly covers all three patches, including scripts/l4/bitcoin-core-v32.1-bqs-cp8b.patch. Fireblocks attribution and full license notice preserved (referenced, not included) | THIRD_PARTY_NOTICES §2–3 |
| F-136 Deterministic index | `build_evidence_index_v3.py` sorts the directory walk. Run twice from an extracted archive without .git, it produces identical JSON and Markdown, byte-identical to the committed V3 files (see the checks below). The Markdown links to its V3 JSON. v1/v2 generators and outputs are preserved | [cp8e-r2/determinism.txt](../../evidence/checkpoints/cp8e-r2/determinism.txt) |
| F-137 Documentation | README and technical report finalized with clickable relative links and publication status. SECURITY states that the owner must enable private vulnerability reporting. Fireblocks table, formulas, six SVGs and the generator preserved. B-1 references closed; B-2 kept | README, report |
| Cargo license metadata | **Not changed.** Adding `license = "MIT"` depends on B-2. Deferred until the attestation is received (interpretation call) | — |
| Implementation | No source, protocol, test or model change | git diff |

**Resources.** The percentage cannot be measured. Wall time about 70 s. 3 of 4 tool calls including delivery. No subagents, no spend.
