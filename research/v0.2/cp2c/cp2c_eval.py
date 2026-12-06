#!/usr/bin/env python3
"""CP2C: exact / conservatively enclosed evaluation of the dependent-Merkle bound, plus CP2B-R1 addendum checks.
Bound (sequential worst case, d_max = 32 so the verifier adds V = 33 queries):
  P[win] <= N(N-1)/(2M) + ( sqrt(eps_ref) + 2 (Q+V) sqrt(pi) )^2,
  eps_ref = T ((Q+V) sqrt(10/M) + 1/sqrt(M))^2,  pi = L 2^-s + 2B/M^2,  N = L + B.
Decisions use rationals with every square root replaced by a rational UPPER bound (conservative)."""
import itertools, math
from fractions import Fraction as F
SC = 10 ** 40
def sqrt_up(x: F) -> F:  # rational upper bound on sqrt(x)
    n, d = x.numerator, x.denominator; r = F(math.isqrt(n * d * SC * SC) + 1, d * SC); assert r * r >= x; return r
M = 2 ** 320; Q = 2 ** 128; V = 33
def bound(T, L, B, s):
    N = L + B; eref = T * (F((Q + V) ** 2 * 10) + 2 * (Q + V) * sqrt_up(F(10)) + 1) / M
    pi = F(L, 2 ** s) + F(2 * B, M * M)
    return F(N * (N - 1), 2 * M) + (sqrt_up(eref) + 2 * (Q + V) * sqrt_up(pi)) ** 2, eref
def lg(x: F): n, d = x.numerator, x.denominator; return math.ceil(((n.bit_length() - d.bit_length()) + math.log2((n / 2 ** (n.bit_length() - 64)) / (d / 2 ** (d.bit_length() - 64)))) * 1e6 + 1) / 1e6
def smin(T, L, B, budget, strict):
    lo, hi = 200, 1200
    while lo < hi:
        mid = (lo + hi) // 2; v, _ = bound(T, L, B, mid)
        if (v < budget) if strict else (v <= budget): hi = mid
        else: lo = mid + 1
    return lo
print("Full binary forest: T trees, 2^d leaves each (L = T*2^d, B = T*(2^d - 1)); smallest integer s (leaf-input min-entropy) meeting each budget")
rows = []
for t in (0, 10, 20, 30, 40):
    for d in (0, 1, 8, 16, 32):
        T = 2 ** t; L = T * 2 ** d; B = T * (2 ** d - 1); _, er = bound(T, L, B, 600)
        a, b8 = smin(T, L, B, F(1, 2), True), smin(T, L, B, F(1, 8), False); rows.append((t, d, a, b8))
        print(f"  T=2^{t:<2} d={d:<2} L=2^{t+d:<2} B~2^{t+d:<2}: log2 eps_ref<={lg(er):10.4f}  s(<1/2)={a}  s(<=1/8)={b8}")
v, _ = bound(2 ** 40, 2 ** 72, 2 ** 40 * (2 ** 32 - 1), 336); print(f"Stress envelope T=2^40, d=32 at s=336: log2 bound <= {lg(v)}; <=1/8: {v <= F(1, 8)}")
for s in (302, 320, 336):
    Lmax = max(l for l in range(0, 80) if bound(2 ** 40, 2 ** l, 2 ** l, s)[0] <= F(1, 8)); print(f"Qualifying envelope (T=2^40, B<=L) at s={s}: largest L=2^l with bound<=1/8: l={Lmax}")
print("Collision term at full stress (N ~ 2^73): log2 <=", lg(F((2 ** 73) ** 2, 2 * M)))
# ---- CP2B-R1 addendum checks (exact Q = 0 enumeration) ----
def stats(Dist, X, Mm):
    joint = {}
    for H in itertools.product(range(Mm), repeat=len(X)):
        h = dict(zip(X, H)); pH = F(1, Mm ** len(X))
        for p, xv in Dist:
            yv = tuple(h[x] for x in xv)
            for u in X:
                if u in xv: joint[(yv, u)] = joint.get((yv, u), 0) + p * pH
    obs = {yv for (yv, _) in joint}; opt = sum(max(joint.get((yv, u), 0) for u in X) for yv in obs)
    Pi = max(sum(p for p, xv in Dist if u in xv) for u in X)
    part = lambda xv: tuple(tuple(j for j in range(len(xv)) if xv[j] == xv[i]) for i in range(len(xv)))
    Ks = {}
    for p, xv in Dist: Ks.setdefault(part(xv), []).append((p, xv))
    PiK = sum(max(sum(p for p, xv in Lst if u in xv) for u in X) for Lst in Ks.values())
    return opt, Pi, PiK
ok = True
def check(n, c, info=""):
    global ok; ok &= bool(c); print(f"{'PASS' if c else 'FAIL'} {n} {info}")
X3 = ("a", "b", "c")
for D1 in ([(F(1, 2), ("a",)), (F(1, 3), ("b",)), (F(1, 6), ("c",))], [(F(1, 3), (x,)) for x in X3]):
    opt, Pi, PiK = stats(D1, X3, 3)
    check("F-V02-013 case 7 (T=1): Pi_K == Pi == optimal Q=0 recovery; bound (1+2Q)^2 Pi_K == improved T1 at Q in {0,1,5,2^128}", Pi == PiK == opt and all((1 + 2 * q) ** 2 * PiK == (1 + 2 * q) ** 2 * Pi for q in (0, 1, 5, Q)), f"Pi={Pi}")
opt, Pi, PiK = stats([(F(1, 2), ("a", "a")), (F(1, 2), ("b", "c"))], X3, 1)
check("F-V02-012 M=1: P_rec = 1 - 1/(2M) = 1/2 = Pi (no strict violation); strict only for M > 1", opt == F(1, 2) == Pi, f"P_rec={opt}")
for Nn, T in ((3, 2), (4, 2), (4, 3)):
    Xs = tuple(range(Nn)); Dist = [(F(1, Nn ** T), xv) for xv in itertools.product(Xs, repeat=T)]
    _, Pi, PiK = stats(Dist, Xs, 1); EU = sum(p * len(set(xv)) for p, xv in Dist)
    check(f"F-V02-014 iid uniform N={Nn}, T={T}: Pi_K == E|U|/N <= T/N", PiK == EU / Nn and PiK <= F(T, Nn), f"Pi_K={PiK}")
D2 = [(F(1, 4), ("a", "b")), (F(1, 4), ("b", "a")), (F(1, 4), ("c", "c")), (F(1, 4), ("a", "a"))]
_, Pi, PiK = stats(D2, X3, 1); print(f"F-V02-011 illustration (K varies, independence may still fail or hold): Pi={Pi} Pi_K={PiK}")
print("ALL CHECKS PASS" if ok else "SOME CHECKS FAIL")
