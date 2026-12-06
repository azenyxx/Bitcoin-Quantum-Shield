# CP2E review addendum (F-V02-026 … 031)
CP2E artifacts are unchanged byte-for-byte.

| Finding | Disposition |
|---|---|
| F-V02-026 | **Erratum.** cp2e_eval.py performs **25** checks, matching the 25 PASS lines the supervisor observed. The "33 checks" in the CP2E delivery message was a miscount by me. CP2E-REPORT.md does not contain the figure. V7 prints its check count explicitly. |
| F-V02-027 | Accepted. `keygen_from_seeds` enforces nothing. Addressed by CP2F-SEED-POLICY-REQUIREMENTS: A-SEED-IND is a stated assumption, and O-ENT-SRC, O-SEED-DRBG and O-SEED-DOM are open obligations. |
| F-V02-028 | Accepted. See the clarification below. |
| F-V02-029 | Q is one total budget over SHA-256 and SHA-512. The proof charges only SHA-512 queries; SHA-256 is given as auxiliary information. Using Q_total is a conservative overcount (CP2F theorem §3). |
| F-V02-030 | T2-DUP remains **open** for intentional reuse and shared subtrees. Only accidental PK.seed duplicates are coupled. |
| F-V02-031 | The CP2F report and delivery message are kept within 600 words. |

**F-V02-028 clarification.** The CP2E "enumeration" is a **static** Python reconstruction of the crate's loop structure and ADRS layout (`address.rs`, `wots.rs`, `xmss.rs`, `signing_key.rs`). **No instrumented Rust execution was performed.** No dynamic verification is claimed. The count C = 274,943 is a static derivation, consistent with FIPS 205 parameters.
