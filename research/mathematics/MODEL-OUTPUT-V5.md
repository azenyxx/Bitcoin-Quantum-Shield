# CP8D-A-R2 model output v5 (generated; do not edit)

## Certified FORS conditional-history bound (numerics CERTIFIED; model CONDITIONAL)

| q | G | log2 success bound (upper) | log2 mean (v2) | idealized Grover log2 iterations | failure <= 2^-128 | prec-120 identical |
|---|---|---|---|---|---|---|
| 1 | 2 | -372 | -372.000 | 184.651 | True | True |
| 2^16 | 4 | -336.13063 | -356.000 | 166.717 | True | True |
| 2^24 | 5 | -326.99871 | -348.000 | 162.151 | True | True |
| 2^32 | 6 | -319.91756 | -339.999 | 158.610 | True | True |
| 2^48 | 11 | -297.91728 | -318.904 | 147.610 | True | True |
| 2^56 | 18 | -281.07546 | -298.950 | 139.189 | True | True |
| 2^60 | 27 | -267.59004 | -282.649 | 132.447 | True | True |
| 2^64 | 47 | -249.44242 | -256.008 | 123.373 | True | True |

## Candidate B isolated SM-UD term (w = 16): log2 q at Adv = 1/2 (NOT a construction security result)

| n | U=1 | 2^10 | 2^20 | 2^30 | 2^40 |
|---|---|---|---|---|---|
| 256 | 119.415 | 109.415 | 99.415 | 89.415 | 79.415 |
| 288 | 135.415 | 125.415 | 115.415 | 105.415 | 95.415 |
| 320 | 151.415 | 141.415 | 131.415 | 121.415 | 111.415 |
| 384 | 183.415 | 173.415 | 163.415 | 153.415 | 143.415 |
| 512 | 247.415 | 237.415 | 227.415 | 217.415 | 207.415 |

## Hypothetical sizes (HYPOTHETICAL; h=64, d=8, a=14, w=16, k scaled with n; not standardized)

| n bits | k | len | pk B | sig B |
|---|---|---|---|---|
| 256 | 22 | 67 | 64 | 29792 |
| 288 | 25 | 75 | 72 | 37440 |
| 320 | 28 | 83 | 80 | 45960 |
| 384 | 33 | 99 | 96 | 64896 |
| 512 | 44 | 131 | 128 | 113472 |

## Checks

- PASS F-112 v4 chernoff_m(2^20, -135): certified log2 tail matches supervisor -135.02395445 (+-1e-8)
- PASS F-112 v4 chernoff_m(2^30, -135): certified log2 tail matches supervisor -135.00107209 (+-1e-8)
- PASS F-112 v4 chernoff_m(2^40, -135): certified log2 tail matches supervisor -134.99986584 (+-1e-8)
- PASS F-112 v4 chernoff_m(2^48, -135): certified log2 tail matches supervisor -133.86633925 (+-1e-8)
- PASS F-112 supervisor pattern: 2^20, 2^30 meet; 2^40, 2^48, 2^60 certified to FAIL -135
- PASS F-112 v4 q=2^64: certified-failing uncapped Chernoff selections reproduced (found 11; supervisor reported 11)
- PASS FORS q=1: every Chernoff threshold re-verified with outward rounding; total failure <= 2^-128 (exact); prec 120 identical selection
- PASS FORS q=2^16: every Chernoff threshold re-verified with outward rounding; total failure <= 2^-128 (exact); prec 120 identical selection
- PASS FORS q=2^24: every Chernoff threshold re-verified with outward rounding; total failure <= 2^-128 (exact); prec 120 identical selection
- PASS FORS q=2^32: every Chernoff threshold re-verified with outward rounding; total failure <= 2^-128 (exact); prec 120 identical selection
- PASS FORS q=2^48: every Chernoff threshold re-verified with outward rounding; total failure <= 2^-128 (exact); prec 120 identical selection
- PASS FORS q=2^56: every Chernoff threshold re-verified with outward rounding; total failure <= 2^-128 (exact); prec 120 identical selection
- PASS FORS q=2^60: every Chernoff threshold re-verified with outward rounding; total failure <= 2^-128 (exact); prec 120 identical selection
- PASS FORS q=2^64: every Chernoff threshold re-verified with outward rounding; total failure <= 2^-128 (exact); prec 120 identical selection
- PASS FORS q=1: certified bound encloses exact -372
- PASS FORS certified bounds monotone in q
- PASS Candidate B n=256, U=1: 119.415 (matches supervisor 2^119.415)
- PASS FIPS 205 Alg. 20 size formula reproduces SHA2-256s signature 29,792 B
- PASS historical v4 rerun 26/26, byte-identical JSON+markdown (v3, v2, v1 re-verified inside)
