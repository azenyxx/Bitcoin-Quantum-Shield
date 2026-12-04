"""BQS CP3: reproduce independent-review F-11 (commitment-width sensitivity) with the CP2 owner() model, other params fixed.
256-bit bytes: table entry 10+33=43 B, menu entry 33 B  (CP2 approx: 31 / 21)."""
import math
L = 45.42585923361415
def owner(ts, n, mK):
    per, lp, a = 2**L, 0.0, n
    for t in ts:
        sp = math.comb(a, t) * mK; per += min(2**L, sp); lp += math.log2(-math.expm1(-sp / 2**L)); a -= t
    return math.log2(per) - lp
for name, ts, K, m in (("3R current s=9", (5,5,5), 16, 12), ("3R no-key-ROLL s=8", (6,6,6), 16, 12), ("5R compact s=4", (6,6,7,7,7), 16, 4)):
    r = len(ts); n160 = min((9800 - 21*K*(r+1))//31, 450); n256 = min((9800 - 33*K*(r+1))//43, 450)
    print(f"{name}: n160={n160} owner160=2^{owner(ts,n160,m*K):.2f} | n256={n256} owner256=2^{owner(ts,n256,m*K):.2f}")
