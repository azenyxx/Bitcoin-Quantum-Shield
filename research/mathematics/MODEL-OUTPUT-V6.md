# CP8D-A-R3 model output v6 (generated; do not edit)

## A1 opening search (idealized) and constant tolerance for the ASSUMED bound c*T*(q+1)^2/2^320 at q = 2^128

| T | nominal | Grover iterations (success 1/2) | log2 c_max (Adv <= 1/2) | log2 c_max (Adv <= 1/8) |
|---|---|---|---|---|
| T=2^0 | 160.0 | 158.6515 | 63.000 | 61.000 |
| T=2^10 | 155.0 | 153.6515 | 53.000 | 51.000 |
| T=2^20 | 150.0 | 148.6515 | 43.000 | 41.000 |
| T=2^30 | 145.0 | 143.6515 | 33.000 | 31.000 |
| T=2^40 | 140.0 | 138.6515 | 23.000 | 21.000 |

## Seed search: log2 Grover iterations at success 1/2 (common-domain multi-target where T > 1)

| s | T=2^0 | T=2^10 | T=2^20 | T=2^30 | T=2^40 |
|---|---|---|---|---|---|
| s=256 | 126.651 | 121.651 | 116.651 | 111.651 | 106.651 |
| s=259 | 128.151 | 123.151 | 118.151 | 113.151 | 108.151 |
| s=288 | 142.651 | 137.651 | 132.651 | 127.651 | 122.651 |
| s=320 | 158.651 | 153.651 | 148.651 | 143.651 | 138.651 |
| s=384 | 190.651 | 185.651 | 180.651 | 175.651 | 170.651 |
| s=512 | 254.651 | 249.651 | 244.651 | 239.651 | 234.651 |

## Minimum seed min-entropy for >= 128 iterations

| T | success 1/2 | success 1/8 |
|---|---|---|
| T=2^0 | 258.697 | 260.937 |
| T=2^10 | 268.697 | 270.937 |
| T=2^20 | 278.697 | 280.937 |
| T=2^30 | 288.697 | 290.937 |
| T=2^40 | 298.697 | 300.937 |

## F-121 complete intervals (log2 FORS covering bound)

| q | lower (outward) | upper (outward) | v5 lower truncation inward |
|---|---|---|---|
| 1 | -372.000000000000000000000000000000 | -372.000000000000000000000000000000 | False |
| 2^16 | -336.130630664302476660493569773192 | -336.130630664302476660493569773191 | True |
| 2^24 | -326.998712282470232037495666989779 | -326.998712282470232037495666989778 | True |
| 2^32 | -319.917561591164839854320127420679 | -319.917561591164839854320127420678 | True |
| 2^48 | -297.917289355031483402264775457958 | -297.917289355031483402264775457957 | True |
| 2^56 | -281.075465528412656734394068527642 | -281.075465528412656734394068527641 | True |
| 2^60 | -267.590042440007263140716200798567 | -267.590042440007263140716200798566 | True |
| 2^64 | -249.442425834141055276776263179522 | -249.442425834141055276776263179521 | True |

## Checks

- PASS F-121 complete Decimal export round-trips exactly and lower <= upper for all 8 q
- PASS F-121 v5 truncated UPPER strings are outward (>= full upper) and match the full value prefix: certified v5 upper bounds preserved
- PASS F-121 v5 truncated LOWER strings that moved inward identified (7: ['2^16', '2^24', '2^32', '2^48', '2^56', '2^60', '2^64'])
- PASS F-121 malformed intervals rejected (lo>hi, NaN, +inf, non-Decimal)
- PASS A1 opening T=1: 158.6515 iterations; c_max(1/2) = 2^63; T=2^40: c_max = 2^23
- PASS entropy: single target s_min(1/2) = 258.697; common domain T=2^40 -> 298.697; 256-bit master at T=2^40 -> 106.65 iterations
- PASS A1 budget: all terms unknown -> INCOMPLETE; illustrative 4 x 2^-3 sums to exactly 2^-1 (boundary, not below)
- PASS historical v5 rerun 19/19 byte-identical JSON+markdown (v4..v1 re-verified inside)
