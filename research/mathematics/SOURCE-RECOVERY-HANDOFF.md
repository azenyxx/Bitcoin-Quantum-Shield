# Source-Recovery Handoff for CP8D-A-R1

Environment facts:
- Direct downloads were refused by the proxy (HTTP 403) in CP8D-A and were **not retried**.
- Web-fetch extraction is not hash-pinnable.
- **No document hashes exist yet**, and none have been fabricated.

| Document | Needed for | Required content | Provide as |
|---|---|---|---|
| FIPS 205 (2024-08-13) | Parameter and instantiation pinning | full PDF | local file + SHA-256 |
| ePrint 2022/346 (rev. 2022-08-19) | F-54 theorem mapping | main EUF-CMA theorem, assumptions, coefficients, QROM statements | local PDF |
| ePrint 2024/910 | Scope of the formal proof | Theorem 4 (the supervisor reports having read its text: useful provenance, **not** a substitute) and the classical/quantum scope | local PDF |
| ePrint 2022/1061 | Residual applicability to SHA-256 F/PRF | attack construction, affected functions | local PDF |
| NIST SP 800-230 (ipd) | Compact-signature research | status, parameter sets, signing limits | local PDF + status page |

**Procedure.**
1. Place the files in a repository folder.
2. Record SHA-256 and version for each.
3. Transcribe theorem statements verbatim (within copyright limits).
4. Map each bound term to SHA2-256s parameters.
5. Feed the advantage terms into the typed composition interface.
