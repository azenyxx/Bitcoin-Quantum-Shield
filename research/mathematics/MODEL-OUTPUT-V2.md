# CP8D-B model output v2 (generated; do not edit)

## Commitment search units (success 1/2; idealized)

| n | T | nominal | Grover iterations | forward evals |
|---|---|---|---|---|
| 256 | 2^0 | 128.0000 | 126.6515 | 127.6515 |
| 256 | 2^10 | 123.0000 | 121.6515 | 122.6515 |
| 256 | 2^20 | 118.0000 | 116.6515 | 117.6515 |
| 256 | 2^30 | 113.0000 | 111.6515 | 112.6515 |
| 256 | 2^40 | 108.0000 | 106.6515 | 107.6515 |
| 288 | 2^0 | 144.0000 | 142.6515 | 143.6515 |
| 288 | 2^10 | 139.0000 | 137.6515 | 138.6515 |
| 288 | 2^20 | 134.0000 | 132.6515 | 133.6515 |
| 288 | 2^30 | 129.0000 | 127.6515 | 128.6515 |
| 288 | 2^40 | 124.0000 | 122.6515 | 123.6515 |
| 320 | 2^0 | 160.0000 | 158.6515 | 159.6515 |
| 320 | 2^10 | 155.0000 | 153.6515 | 154.6515 |
| 320 | 2^20 | 150.0000 | 148.6515 | 149.6515 |
| 320 | 2^30 | 145.0000 | 143.6515 | 144.6515 |
| 320 | 2^40 | 140.0000 | 138.6515 | 139.6515 |
| 384 | 2^0 | 192.0000 | 190.6515 | 191.6515 |
| 384 | 2^10 | 187.0000 | 185.6515 | 186.6515 |
| 384 | 2^20 | 182.0000 | 180.6515 | 181.6515 |
| 384 | 2^30 | 177.0000 | 175.6515 | 176.6515 |
| 384 | 2^40 | 172.0000 | 170.6515 | 171.6515 |
| 512 | 2^0 | 256.0000 | 254.6515 | 255.6515 |
| 512 | 2^10 | 251.0000 | 249.6515 | 250.6515 |
| 512 | 2^20 | 246.0000 | 244.6515 | 245.6515 |
| 512 | 2^30 | 241.0000 | 239.6515 | 240.6515 |
| 512 | 2^40 | 236.0000 | 234.6515 | 235.6515 |

## FORS (idealized; NOT a qualified attack)

| q | log2 p (mean) | log2 p (typical history) | iterations (mean) | iterations (typical) | transcript log2 q | revealed leaves log2 |
|---|---|---|---|---|---|---|
| 2^16 | -356.000 | -356.000 | 176.651 | 176.651 | 16.0 | 20.46 |
| 2^32 | -339.999 | -340.000 | 168.651 | 168.651 | 32.0 | 36.46 |
| 2^60 | -282.649 | -282.649 | 139.976 | 139.976 | 60.0 | 64.46 |
| 2^64 | -256.008 | -256.008 | 126.655 | 126.655 | 64.0 | 68.46 |

## Illustrative multi-user thresholds (HYPOTHETICAL; n = 256, c = 1, success 1/2; log2 q)

| alpha | U=1 | 2^10 | 2^20 | 2^30 | 2^40 |
|---|---|---|---|---|---|
| 1 | 255.0 | 245.0 | 235.0 | 225.0 | 215.0 |
| 2 | 127.5 | 122.5 | 117.5 | 112.5 | 107.5 |

## Checks

- PASS F-89 log2(pi/8) = -1.3485038705
- PASS H320 success-1/2 iterations 158.6515/153.6515/148.6515/143.6515/138.6515
- PASS historical nominal H320 table retained (160..140)
- PASS units distinct: forward evaluations = iterations + 1 (compute+uncompute)
- PASS exact vs asymptotic Grover agree at the switch (2^-60)
- PASS FORS mean reproduces CP8D-A v1 (log2 p = -256.01)
- PASS FORS typical-history estimate <= mean
- PASS FORS classified as idealized estimate, not a qualified attack
- PASS F-91: exponent loss = log2U/alpha (alpha=2 loses 20 bits at U=2^40, not 40)
- PASS F-93 compatible advantages aggregate (2^-10 + 2^-10 = 2^-9)
- PASS F-93 incompatible metric (attack-cost exponent) rejected
- PASS F-93 missing SIGNATURE -> INCOMPLETE
- PASS F-94 missing OTHER -> INCOMPLETE
- PASS F-93 inconsistent budgets rejected
- PASS F-93 incompatible units rejected
- PASS F-93 probability boundary: log2 adv > 0 rejected; total capped at 1
- PASS log-domain stability: 1000 terms of 2^-300 = 2^-290.034
- PASS S1 composition INCOMPLETE with no numeric guarantee
- PASS historical CP8D-A v1 outputs reproduce byte-identically (unchanged)
