#!/usr/bin/env python3
"""CP2D: mechanical domain inventory + exact domain-overlap and combined CP2C bounds. Exits nonzero on any failed check (F-V02-019)."""
import math, re, sys
from fractions import Fraction as F
src = open("crates/bqs-native/src/lib.rs", encoding="utf-8").read()
tags = sorted(set(re.findall(r'b"(BQS-320/[A-Za-z0-9/_-]+)"', src)))
fails = 0
def check(n, c, info=""):
    global fails; fails += 0 if c else 1; print(f"{'PASS' if c else 'FAIL'} {n} {info}")
pref = {t: bytes([len(t)]) + t.encode() for t in tags}
for t, p in pref.items(): print(f"  domain {t!r}: prefix = {p.hex()} ({len(p)} bytes = {8 * len(p)} bits)")
exp = {"BQS-320/leaf/v1": 128, "BQS-320/branch/v1": 144, "BQS-320/txctx/v1": 136}
check("supervisor prefix lengths reproduced", all(8 * len(pref[t]) == b for t, b in exp.items()), str({t: 8 * len(pref[t]) for t in exp}))
P = list(pref.values()); check("BQS domain prefixes pairwise non-prefix (disjoint message sets)", all(not a.startswith(b) for a in P for b in P if a != b))
check("every BQS prefix fits inside the 32-byte PK.seed that leads every keygen SHA-512 input (H, T_l)", all(len(p) <= 32 for p in P))
# exact overlap probability per key for uniform PK.seed: Pr[PK.seed[:len(p)] == p] = 2^-8len(p); events for distinct prefixes are disjoint
eps_commit = F(1, 2 ** 128) + F(1, 2 ** 144); eps_all = eps_commit + F(1, 2 ** 136)
print(f"  per-key overlap (leaf+branch) = 2^-128 + 2^-144; with txctx: + 2^-136")
SC = 10 ** 40
def sqrt_up(x: F) -> F: n, d = x.numerator, x.denominator; r = F(math.isqrt(n * d * SC * SC) + 1, d * SC); assert r * r >= x; return r
def lg(x: F):
    n, d = x.numerator, x.denominator; return math.ceil(((n.bit_length() - d.bit_length()) + math.log2((n / 2 ** (n.bit_length() - 64)) / (d / 2 ** (d.bit_length() - 64)))) * 1e6 + 1) / 1e6
for k in (0, 10, 20, 30, 40, 72): print(f"  K=2^{k:<2} keys: log2 eps_domain(commit) <= {lg(2 ** k * eps_commit):.6f}; with txctx <= {lg(2 ** k * eps_all):.6f}")
M = 2 ** 320; Q = 2 ** 128; QP = Q + 1 + 33   # +1 dummy classical query of the simulation, +33 verifier queries
def cp2c(T, L, B, s, q=QP):
    N = L + B; eref = T * (F(q * q * 10) + 2 * q * sqrt_up(F(10)) + 1) / M; pi = F(L, 2 ** s) + F(2 * B, M * M)
    return F(N * (N - 1), 2 * M) + (sqrt_up(eref) + 2 * q * sqrt_up(pi)) ** 2
def smin(T, L, B, K, budget, strict):
    lo, hi = 200, 1200
    while lo < hi:
        mid = (lo + hi) // 2; v = cp2c(T, L, B, mid) + K * eps_all
        if (v < budget) if strict else (v <= budget): hi = mid
        else: lo = mid + 1
    return lo
print("Combined (CP2C bound with Q' = Q+34, plus K * (2^-128+2^-136+2^-144), K = L keys): smallest s")
res = {}
for t in (0, 10, 20, 30, 40):
    for d in (0, 1, 8, 16, 32):
        T = 2 ** t; L = T * 2 ** d; B = T * (2 ** d - 1); a, b = smin(T, L, B, L, F(1, 2), True), smin(T, L, B, L, F(1, 8), False); res[(t, d)] = (a, b)
        print(f"  T=2^{t:<2} d={d:<2} L=K=2^{t + d:<2}: s(<1/2)={a} s(<=1/8)={b}")
check("thresholds unchanged by domain term and +1 query: T=1,d=0 -> 260/262; T=2^40,d=0 -> 300/302; T=2^40,d=32 -> 332/334", res[(0, 0)] == (260, 262) and res[(40, 0)] == (300, 302) and res[(40, 32)] == (332, 334), str((res[(0, 0)], res[(40, 0)], res[(40, 32)])))
check("domain term at K=2^72 leaves margin: K*eps_all <= 2^-55 (vs 1/8 budget)", (2 ** 72) * eps_all <= F(1, 2 ** 55), f"log2 <= {lg((2 ** 72) * eps_all)}")
print("ALL PASS" if not fails else f"{fails} FAILED"); sys.exit(1 if fails else 0)
