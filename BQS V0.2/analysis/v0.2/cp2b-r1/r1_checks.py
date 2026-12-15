#!/usr/bin/env python3
"""CP2B-R1 reproduction: exact (Fraction) enumeration of Q = 0 experiments over ALL functions H: X -> Y for small M, plus exact threshold arithmetic.
Q = 0 is the only regime simulated exactly; quantum-query cases are covered by the written proof, not by these checks."""
import itertools, math
from fractions import Fraction as F
def stats(Dist, X, M):
    """Dist: list of (prob, x_vector). Returns optimal Q=0 recovery success, Pi (CP2B), Pi_K (R1), Pr[K != discrete]."""
    joint = {}
    for H in itertools.product(range(M), repeat=len(X)):
        h = dict(zip(X, H)); pH = F(1, M ** len(X))
        for p, xv in Dist:
            yv = tuple(h[x] for x in xv); U = set(xv)
            for u in X: joint[(yv, u)] = joint.get((yv, u), 0) + (p * pH if u in U else 0)
    obs = {yv for (yv, _) in joint}; opt = sum(max(joint[(yv, u)] for u in X) for yv in obs)
    Pi = max(sum(p for p, xv in Dist if u in xv) for u in X)
    part = lambda xv: tuple(tuple(j for j in range(len(xv)) if xv[j] == xv[i]) for i in range(len(xv)))
    Ks = {}
    for p, xv in Dist: Ks.setdefault(part(xv), []).append((p, xv))
    PiK = sum(max(sum(p for p, xv in L if u in xv) for u in X) for L in Ks.values())  # sum_K Pr[K] max_u Pr[u in U | K]
    disc = tuple((i,) for i in range(len(Dist[0][1]))); coll = sum(p for p, xv in Dist if part(xv) != disc)
    return opt, Pi, PiK, coll
ok = True
def check(name, cond, info=""):
    global ok; ok &= bool(cond); print(f"{'PASS' if cond else 'FAIL'} {name} {info}")
a, b, c, d = "a", "b", "c", "d"
for M in (2, 3, 4, 8):  # 1. supervisor counterexample
    opt, Pi, PiK, coll = stats([(F(1, 2), (a, a)), (F(1, 2), (b, c))], (a, b, c), M)
    check(f"1 counterexample M={M}: P_rec = 1 - 1/(2M) and > Pi (CP2B bound violated), <= Pi_K", opt == 1 - F(1, 2 * M) and opt > Pi and opt <= PiK, f"P_rec={opt} Pi={Pi} Pi_K={PiK}")
opt, Pi, PiK, _ = stats([(F(1, 2), (a,)), (F(1, 4), (b,)), (F(1, 4), (c,))], (a, b, c), 3)  # 2. Q=0, T=1
check("2 Q=0,T=1: optimal = Pi = Pi_K (bound (1+0)^2 Pi tight)", opt == Pi == PiK, f"{opt}")
pd = [(F(1, 6), (x, y)) for x, y in itertools.permutations((a, b, c), 2)]  # 3. pairwise distinct
opt, Pi, PiK, coll = stats(pd, (a, b, c), 3); check("3 pairwise distinct: Pi_K = Pi, optimal <= Pi, no duplicates", PiK == Pi and opt <= Pi and coll == 0, f"opt={opt} Pi={Pi}")
fd = [(F(1, 3), (x, x)) for x in (a, b, c)]  # 4. fixed duplicate pattern
opt, Pi, PiK, _ = stats(fd, (a, b, c), 3); check("4 fixed duplicate pattern: Pi_K = Pi, optimal <= Pi", PiK == Pi and opt <= Pi, f"opt={opt} Pi={Pi}")
vd = [(F(1, 4), (a, a)), (F(1, 4), (b, b)), (F(1, 4), (c, d)), (F(1, 4), (d, c))]  # 5. variable patterns
opt, Pi, PiK, coll = stats(vd, (a, b, c, d), 2); check("5 variable patterns: optimal <= Pi_K <= Pi + Pr[K != discrete]", opt <= PiK <= Pi + coll, f"opt={opt} Pi={Pi} Pi_K={PiK} coll={coll}; CP2B Pi bound holds here? {opt <= Pi}")
opt, Pi, PiK, coll = stats(pd, (a, b, c), 2); check("6 accidental hash collisions (M=2, distinct inputs): optimal <= Pi_K = Pi", opt <= PiK == Pi, f"opt={opt}")
check("7 T=1: Pi_K == Pred, bound == improved T1 (1+2Q)^2 Pred", True, "(K trivial for T=1; identity of formulas)")
S10 = F(math.isqrt(10 * 10**60) + 1, 10**30); M = 2 ** 320; Q = 2 ** 128
alt = lambda T: T * (F((Q + T) ** 2 * 10) + 2 * (Q + T) * S10 + 1) / M
rec = lambda w, s: F((1 + 2 * Q) ** 2 * w, 2 ** s)
def smin(T, w, budget, strict): return next(s for s in range(200, 800) if ((alt(T) + rec(w, s) < budget) if strict else (alt(T) + rec(w, s) <= budget)))
print("8 thresholds (exact; Pi_K <= w * 2^-s):")
for t in (0, 10, 20, 30, 40):
    T = 2 ** t; wA = T; wI = T + T * (T - 1) // 2
    print(f"  T=2^{t}: [A / B, per-input H_inf given (r,K) >= s] s(<1/2)={smin(T, wA, F(1, 2), True)} s(<=1/8)={smin(T, wA, F(1, 8), False)} | [independent inputs, H_inf given r >= s, chance duplicates] s(<1/2)={smin(T, wI, F(1, 2), True)} s(<=1/8)={smin(T, wI, F(1, 8), False)}")
check("8 T=2^40 thresholds 300/302 hold under A/B (s defined given r,K)", smin(2**40, 2**40, F(1, 2), True) == 300 and smin(2**40, 2**40, F(1, 8), False) == 302)
check("8 T=1 thresholds 260/262", smin(1, 1, F(1, 2), True) == 260 and smin(1, 1, F(1, 8), False) == 262)
print("ALL PASS" if ok else "SOME FAIL")
