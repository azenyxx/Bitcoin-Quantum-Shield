# Publication Clearance Report — Bitcoin Quantum Shield v0.1.0-research (final, CP8E-R2 closure)

**STATUS: CLEARED for an open-source research release.** Publication is not performed by the executor. **Not a production security system.**

**Verdict:**
- QSEC128-NOT-ESTABLISHED; the primary objective QSEC-50 ≥ 128 remains open.
- Native L4: BLOCKED / NOT QUALIFIED.
- Shield: synthetic-fixture research prototype.
- No independent cryptographic audit (Astra CP9 deferred).
- Never fund experimental witness-v3 outputs on stock networks.

| Item | Result | Evidence |
|---|---|---|
| B-1 NIST ACVP | **CLOSED** (CP8E-R2). Pinned upstream commit fetched and both hashes matched; full NIST notice, acknowledgement and modification statement included; not relicensed | [acvp_verification.txt](../../evidence/checkpoints/cp8e-r2/acvp_verification.txt), [THIRD_PARTY_NOTICES §1](../../THIRD_PARTY_NOTICES.md) |
| B-2 Owner attestation | **CLOSED.** Attestation received and recorded verbatim | [OWNER-ATTESTATION-B2.md](OWNER-ATTESTATION-B2.md) |
| Bitcoin Core / Fireblocks notices | Complete, covering all three patches (F-135) | THIRD_PARTY_NOTICES §2–3 |
| Deterministic index | v3 verified from an extracted archive without .git (F-136) | [determinism.txt](../../evidence/checkpoints/cp8e-r2/determinism.txt) |
| Cargo metadata | `license = "MIT"` added to bqs-pqcrypto, bqs-native and bqs-shield. Cargo.lock unchanged; locked offline build OK | git diff |
| Implementation | No cryptographic, protocol, test-semantic or dependency change | git diff |
| History | The CP8E-R2 version of this report is preserved at [history/PUBLICATION-CLEARANCE-REPORT-CP8E-R2.md](history/PUBLICATION-CLEARANCE-REPORT-CP8E-R2.md). Earlier reports are unchanged | — |
| After repository creation | The owner must enable GitHub private vulnerability reporting ([SECURITY.md](../../SECURITY.md)) | — |
