"""BQS CP2: exact/heuristic reconstruction of 45.4259, 46.011, 46.840, 45.840, 68.76, 0.0459; multiplicities by exact curve
arithmetic; owner-cost model in separated units. Assumption labels: EXACT = exact counting; HEUR = 'x is on the curve w.p. 1/2'."""
import math
from fractions import Fraction as Fr
P = 2**256 - 2**32 - 977; N = 0xFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFEBAAEDCE6AF48A03BBFD25E8CD0364141
def rng(L): return (0 if L == 1 else 2**(8*L - 9), 2**(8*L - 1))      # valid minimal non-negative DER ints of L bytes
def cnt(lo, hi, a, b): return max(0, min(hi, b) - max(lo, a))
def p_der(total, verify):
    rs = total - 7; tot = Fr(0)
    for a in range(1, rs):
        b = rs - a; lr, hr = rng(a); ls, hs = rng(b)
        if not verify: R = Fr(hr - lr); S = Fr(hs - ls)
        else:   # r,s in [1,n); recovery succeeds iff lift_x(r) or (r+n<p and lift_x(r+n)) exists  [HEUR: each 1/2]
            R = Fr(3, 4) * cnt(lr, hr, 1, P - N) + Fr(1, 2) * cnt(lr, hr, P - N, N); S = Fr(cnt(ls, hs, 1, N))
        tot += R * S / Fr(2)**(8 * (a + b))
    return tot / Fr(2)**48
for t in (32, 20):
    for v in (False, True):
        print(f"DER total={t}B form={'verify(recoverable)' if v else 'DER-only'}: log2(1/p)={-math.log2(p_der(t, v)):.4f}  [{'HEUR' if v else 'EXACT'}]")
print(f"SINGLE-class filter cost = -log2(31/32) = {-math.log2(31/32):.4f} bits  [EXACT]")
print(f"45.840 = 46.840 - log2(2) (m>=2: (x,+-y) indistinguishable); 3*45.840 = {3*45.840:.2f} SEC; /2 = {3*45.840/2:.2f} Grover  [arithmetic on upstream best case]")
def on(x): return x < P and pow((x**3 + 7) % P, (P - 1) // 2, P) == 1
pts = {r: 2*on(r) + 2*(r + N < P and on(r + N)) for r in range(1, 41)}
print("recovery points by r (EXACT curve arithmetic):", ' '.join(f"{r}:{k}" for r, k in pts.items()))
print("r=1: lift(1) on curve:", on(1), " lift(1+n) on curve:", on(1 + N), " -> m_pin = pts*3 encodings =", pts[1] * 3)
print("first r with 4 points:", [r for r in pts if pts[r] == 4][:5], "-> m=4*3=12 (all encodings), 4*1=4 (OP_SIZE 33: compressed only)")
L = math.log2(1 / float(p_der(32, False)))
print(f"SEC(6,12,4) = {3*L - math.log2(6*12*4):.10f}; QSEC = {(3*L - math.log2(6*12*4))/2:.10f}  [EXACT given model]")
print("\nOWNER COST (expected; units separated). K: pin 12, R1 16, R2 16 [UPSTREAM CLAIM]")
tot_d = tot_t = 0
for name, m, K in (('pin', 6, 12), ('R1', 12, 16), ('R2', 4, 16)):
    tests = 2**L; dig = tests / (m * K); tot_d += dig; tot_t += tests
    print(f"  {name}: candidate tests 2^{L:.3f}; digest evals (=EC scalar mults) 2^{math.log2(dig):.3f}; point additions ~ tests")
print(f"  total candidate tests 2^{math.log2(tot_t):.3f}; total digests 2^{math.log2(tot_d):.3f}")
try:
    from scipy.stats import gamma
    print(f"  sum of 3 ~equal exponential stages: p50={gamma.ppf(.5,3)/3:.2f}x p95={gamma.ppf(.95,3)/3:.2f}x p99={gamma.ppf(.99,3)/3:.2f}x mean")
except Exception as e: print("scipy unavailable", e)
for rate in (4.7e9, 6.4e9):
    print(f"  @ {rate:.1e} tests/s/RTX4090 [UPSTREAM CLAIM]: mean {tot_t/rate/3600:.2f} GPU-h")
print(f"\nC(109,8)=2^{math.log2(math.comb(109,8)):.2f}; C(101,9)=2^{math.log2(math.comb(101,9)):.2f}; needed per round ~2^{L - math.log2(192):.2f} (R1) / 2^{L - math.log2(64):.2f} (R2)")
