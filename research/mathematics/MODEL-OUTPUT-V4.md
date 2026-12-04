# CP8D-A-R1 model output v4 (generated; do not edit)

## FORS conditional-history bound (all but 2^-128 of histories; idealized)

| q | G (max occupancy bound) | log2 success bound | log2 mean (v2) | Grover log2 iterations from bound | dominant gamma | transcript bytes log2 | revealed-leaf bytes log2 |
|---|---|---|---|---|---|---|---|
| 1 | 2 | -372.000 | -372.000 | 184.651 | 1 | 14.86 | 9.46 |
| 2^16 | 4 | -336.131 | -356.000 | 166.717 | 3 | 30.86 | 25.46 |
| 2^24 | 5 | -326.999 | -348.000 | 162.151 | 4 | 38.86 | 33.46 |
| 2^32 | 6 | -319.918 | -339.999 | 158.610 | 5 | 46.86 | 41.46 |
| 2^48 | 11 | -297.917 | -318.904 | 147.610 | 10 | 62.86 | 57.46 |
| 2^56 | 18 | -281.075 | -298.950 | 139.189 | 17 | 70.86 | 65.46 |
| 2^60 | 27 | -267.590 | -282.649 | 132.447 | 26 | 74.86 | 69.46 |
| 2^64 | 46 | -250.152 | -256.008 | 123.728 | 45 | 78.86 | 73.46 |

## Reduction SM-UD term instantiated (CONDITIONAL): log2 q at which the bound reaches 1/2

| model | U=2^0 | U=2^10 | U=2^20 | U=2^30 | U=2^40 |
|---|---|---|---|---|---|
| single term c=12 | 123.415 | 113.415 | 103.415 | 93.415 | 83.415 |
| x w=16 (HK22 Thm 3) c=192 | 119.415 | 109.415 | 99.415 | 89.415 | 79.415 |
| x (w-2)=14 (EasyCrypt) c=168 | 119.608 | 109.608 | 99.608 | 89.608 | 79.608 |
| illustrative alpha=2, n=256 (HYPOTHETICAL) | 127.500 | 122.500 | 117.500 | 112.500 | 107.500 |

## Checks

- PASS F-105 v3 defect reproduced (p=1/2, s=0.5000000000000001 -> EXACT_VERIFIED k=2)
- PASS F-105 v4: same input -> UNREACHABLE_PROVEN (exact rational success set {1/2})
- PASS F-105 p=1, s=1/2 -> k=0 EXACT_ANALYTIC
- PASS F-105 p=1/4, s=0.9 -> k=1 EXACT_ANALYTIC (success exactly 1)
- PASS F-105 p=3/4, s=0.8 -> UNREACHABLE_PROVEN (success set {3/4, 0})
- PASS F-105 p=1/2, s=0.99 -> UNREACHABLE_PROVEN
- PASS F-105 threshold equal to a computed value -> NUMERICALLY_INCONCLUSIVE, never EXACT
- PASS F-105 sweep p=2^-3..2^-30 x 4 thresholds: all 112 certified (achieved - error >= s) or exact k=0 (p >= s)
- PASS F-105 bounded search preserved: p=0.3, s=0.99, bound=1 -> NOT_FOUND_WITHIN_BOUNDS
- PASS F-105 p=0.3, s=0.99 agrees with v3 k and is certified
- PASS H320 success-1/2 bit-identical to v3/v2 (158.6515 ... 138.6515)
- PASS F-106 v3 defect reproduced: q_threshold(256, alpha=1e-320) = inf
- PASS F-106 v3 defect reproduced: num(10**400) raises OverflowError
- PASS F-106 v4 rejects alpha=1e-320 (subnormal) and alpha=1e-300 (domain)
- PASS F-106 v4 num(10**400) -> InvalidInput (deterministic)
- PASS F-106 v4 rejects U=10**400, n=1e308, c=1e-320, success=5e-324
- PASS F-106 compose: v3 raises OverflowError on 10**400; v4 returns ERROR
- PASS F-106 compose: subnormal budget rejected; NaN still rejected; valid still COMPLETE
- PASS F-106 valid multi-user inputs reproduce v3
- PASS FORS q=1: bound equals exact value 2^-372
- PASS FORS bound monotone non-decreasing in q
- PASS FORS bound >= mean estimate at every q (high-probability bound is the conservative side)
- PASS Chernoff helper sanity: mu=2^40, tail 2^-130 needs m > mu
- PASS SM-UD term (12q/2^128) at success 1/2: 2^123.415 queries (< 2^128) for U=1
- PASS composition INCOMPLETE (all four terms unbounded at a common budget)
- PASS historical v3 rerun 38/38, byte-identical JSON+markdown (v2, v1 re-verified inside)
