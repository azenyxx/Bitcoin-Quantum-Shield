# Wider-Parameter Feasibility (Candidate B)

**Sensitivity model (isolated HK22 SM-UD term only).** Adv ≤ 12·w·q/2^(n/2) with w = 16, at success ½: log2 q* = n/2 − log2 384 − log2 U.

| n | U = 1 | 2^10 | 2^20 | 2^30 | 2^40 |
|---|---|---|---|---|---|
| 256 | 119.415 | 109.415 | 99.415 | 89.415 | 79.415 |
| 288 | 135.415 | 125.415 | 115.415 | 105.415 | 95.415 |
| 320 | 151.415 | 141.415 | 131.415 | 121.415 | 111.415 |
| 384 | 183.415 | 173.415 | 163.415 | 153.415 | 143.415 |
| 512 | 247.415 | 237.415 | 227.415 | 217.415 | 207.415 |

Under this term alone, ≥ 128 needs n ≥ 288 (U = 1), n ≥ 320 (U ≤ 2^20), or n ≥ 384 (U ≤ 2^40). **These figures do not establish the security of any complete wider construction:** the other terms, ITSR, DSPR, the instantiation and quantum lifting are all unaddressed.

**Hypothetical sizes.** Using FIPS 205 Alg. 20, |SIG| = (1 + k(1+a) + h + d·len)·n, which reproduces 29,792 B for 256s. Holding h = 64, d = 8, a = 14, w = 16 and scaling k ∝ n:

| n | k | len | pk | sig |
|---|---|---|---|---|
| 256 | 22 | 67 | 64 B | 29,792 B |
| 288 | 25 | 75 | 72 B | 37,440 B |
| 320 | 28 | 83 | 80 B | 45,960 B |
| 384 | 33 | 99 | 96 B | 64,896 B |
| 512 | 44 | 131 | 128 B | 113,472 B |

**Constraints.**
- Every n > 256 exceeds the FIPS 205 maximum (n ≤ 32 bytes): experimental, not SLH-DSA.
- Needs new hash instantiations at width n (SHA-256 cannot serve F or PRF), and an H_msg digest of at least k·a + h bits.
- PRF and seed entropy of 3n bits.
- Every n ≥ 288 breaks the 33,000-byte per-input witness cap, so a consensus parameter change is needed.
- Verification and signing cost scales roughly with n·len and k.
- No reference implementation exists, and a custom cryptographic implementation is not authorized.

**Disposition: REJECT UNDER STATED REQUIREMENTS** (non-standard, custom crypto, witness cap). It is still useful as evidence that the proof-margin shortfall comes from the n = 256 width.
