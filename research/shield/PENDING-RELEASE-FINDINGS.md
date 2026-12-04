# Shield — Pending Release Findings (registered CP8D-A; registration only)

These findings come from independent review and have not yet been reproduced. Shield v0.2 source is unchanged in CP8D-A. All six are PENDING reproduction and remediation in CP8D-B.

| ID | Finding | Status |
|---|---|---|
| F-83 | P2SH redeemScript limits: destination-policy validation does not fully establish redeemScript spendability, including the 520-byte stack-element limit | PENDING |
| F-84 | SegWit v0 key policy: compressed-key requirements and the consensus vs standard-relay distinction are not uniformly qualified | PENDING |
| F-85 | Exposure indexing completeness: public keys in unsupported output-script forms (including bare multisig) may be missing from the exposure index | PENDING |
| F-86 | Active regression gate: historical CP7 c03 fails under the intended v0.2 policy. The historical test stays unchanged. A future active v0.2 suite must test both rejection without the witnessScript and acceptance with a valid supported witnessScript, and the active release test command must exit 0 | PENDING |
| F-87 | Output privacy: input-derived metadata may be reproduced in reports; privacy and non-disclosure claims must remain scoped | PENDING |
| F-88 | Typed input aggregate bounds: the typed `FixtureInput` API lacks an aggregate-byte bound equivalent to the JSON loader limit | PENDING |
