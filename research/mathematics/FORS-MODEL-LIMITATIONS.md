# FORS Model Limitations (F-90)

| Aspect | Status |
|---|---|
| Average over signing histories | Computed (CP8D-A, unchanged): log2 p = −256.008 at q = 2^64 |
| Conditional on a fixed typical history | New estimate: contributions only from γ values whose expected instance count is ≥ 1 give −256.008. The rare-instance tail is negligible, so the average is representative in this idealized model |
| Distribution of conditional success | Approximated by typical vs tail only; full distribution not computed |
| Transcript cost | Obtaining 2^64 honest signatures under one key is required (classical signing-oracle calls); not reducible by quantum search |
| Offline preprocessing / membership | The quantum oracle must test coverage against ~q·k = 2^68.46 revealed leaf records. That needs quantum-accessible memory or an equivalent circuit, whose cost is NOT ESTABLISHED |
| Full authorization consequence | A covering forgery gives an SLH-DSA forgery for that key, and so a BQS spend of every UTXO committed to that leaf. **The end-to-end cost is not established** |

**Classification.** IDEALIZED ESTIMATE: 126.655 iterations at success 1/2 for q = 2^64, versus 168.651 at 2^32 and 176.651 at 2^16. It is **not a qualified BQS attack**. S3 is OPEN, no longer BELOW-TARGET.
