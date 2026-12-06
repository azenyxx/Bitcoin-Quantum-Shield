#!/usr/bin/env python3
"""BQS QSEC model V7 (CP2F): integrated conditional H320 commitment theorem.
Standard library only. Acceptance decisions use exact rationals with upward-rounded square/fourth roots.
Displayed log2 values are for reading only and are never used in a decision. Exit code 1 on any failed mandatory check.
Pr[Win] <= eps_domain + eps_duplicate + eps_collision + (sqrt(eps_ref) + 2Q'sqrt(pi_avg))^2
No empirical constants; every constant is derived in CP2A-CP2E."""
import math, sys
from fractions import Fraction as F
from math import isqrt
M = 2 ** 320; Q = 2 ** 128; QP = Q + 34; BUDGET = F(1, 8)
C_ACT = 274943; C_CONS = 2 ** 20
TS = [0, 10, 20, 30, 40]; DS = [0, 1, 8, 16, 32]
ASSUME = {
    "eps_domain": "A-RO-SHA512, A-SEED-IND (=> A-PKSEED per-key marginal); CP2D DS3; K = L",
    "eps_duplicate": "A-SEED-IND (uniform PK.seed); without-replacement coupling, CP2E s7",
    "eps_collision": "A-RO-SHA512 via DS1; CP2C Step 2; R1",
    "eps_ref": "A-RO-SHA512, A-QUERY-MODEL, A-NO-ADVICE; CFHL Ex 5.18 (not hash-pinned) via CP2B P2; Q' = Q+34",
    "hybrid/pi_avg": "CP2E T2-avg + Theorem E/Lemma K; A-SEED-IND, A-RO-SHA256/512, R1-R4, pre-disclosure",
}
results = []
def check(name, ok, info=""):
    results.append(bool(ok)); print(("PASS " if ok else "FAIL ") + name + (f"  [{info}]" if info else ""))
def lg(x):
    x = F(x)
    if x == 0: return float('-inf')   # display only (e.g. eps_collision with N = 1)
    return math.log2(x.numerator) - math.log2(x.denominator)
S = 2 ** 700
def sqrt_up(x):
    x = F(x); n = -((-x.numerator * S * S) // x.denominator); r = isqrt(n); r += (r * r < n); return F(r, S)
def root4_up(n, bits):
    N = n << (4 * bits); r = isqrt(isqrt(N))
    while r ** 4 < N: r += 1
    while r > 0 and (r - 1) ** 4 >= N: r -= 1
    return F(r, 2 ** bits)
def X4(c): return (c + 2) * (2 * c + 3) * (3 * c + 4)
def pred_up(c): return root4_up(X4(c), 64) / 2 ** 384      # upper bound on Pred_avg
def cert_bits(P):  # largest integer s with P <= 2^-s (exact)
    s = max(0, P.denominator.bit_length() - P.numerator.bit_length() - 2)
    while P * 2 ** (s + 1) <= 1: s += 1
    return s
SQ10 = sqrt_up(10)
def terms(tb, d, pred):
    T = 2 ** tb; L = T * 2 ** d; B = T * (2 ** d - 1); N = L + B; K = L
    t = {}
    t["eps_domain"] = K * (F(1, 2 ** 128) + F(1, 2 ** 136) + F(1, 2 ** 144))
    t["eps_duplicate"] = F(L * (L - 1), 2 ** 257)
    t["eps_collision"] = F(N * (N - 1), 2 * M)
    t["eps_ref"] = T * (QP * SQ10 / 2 ** 160 + F(1, 2 ** 160)) ** 2
    t["pi_avg"] = L * pred + F(2 * B, M * M)
    t["hybrid"] = (sqrt_up(t["eps_ref"]) + 2 * QP * sqrt_up(t["pi_avg"])) ** 2
    t["total"] = t["eps_domain"] + t["eps_duplicate"] + t["eps_collision"] + t["hybrid"]
    add = {k: t[k] for k in ("eps_domain", "eps_duplicate", "eps_collision", "hybrid")}
    lim = max(add, key=add.get)
    inner = "eps_ref" if t["eps_ref"] >= 4 * QP * QP * t["pi_avg"] else "4Q'^2 pi_avg"
    return T, L, B, t, lim + ("(" + inner + ")" if lim == "hybrid" else "")
print("BQS QSEC model V7 - integrated H320 commitment theorem (CP2F)\nQ = 2^128 total (SHA-256 + SHA-512), Q' = Q + 34, M = 2^320, budget 1/8\nAssumptions per term:")
for k, v in ASSUME.items(): print(f"  {k}: {v}")
check("C = 274943 <= 2^20 (static inventory, CP2E; not dynamic)", C_ACT <= C_CONS)
P = {"actual C=274943": pred_up(C_ACT), "conservative C=2^20": pred_up(C_CONS)}
check("X4 monotone: conservative Pred bound >= actual", P["conservative C=2^20"] >= P["actual C=274943"])
sb = {k: cert_bits(v) for k, v in P.items()}
print(f"certified s_avg lower bounds (exact): {sb}; display -log2: " + ", ".join(f"{k} {-lg(v):.6f}" for k, v in P.items()))
check("certified s_avg >= 369 (actual C)", sb["actual C=274943"] >= 369)
check("certified s_avg >= 368 (C <= 2^20)", sb["conservative C=2^20"] >= 368)
mx = None
for name, pred in P.items():
    print(f"\n== {name} ==  (log2 columns are DISPLAY ONLY; 'certified' column is the exact decision)")
    print("T     d   L     | log2: eps_dom  eps_dup  eps_coll  eps_ref  pi_avg   hybrid   TOTAL   | certified<=1/8 | <1/2 | limiting term")
    prev_t = {}
    for tb in TS:
        prev = None
        for d in DS:
            T, L, B, t, lim = terms(tb, d, pred)
            ok8 = t["total"] <= BUDGET; ok2 = t["total"] < F(1, 2)
            print(f"2^{tb:<3} {d:<3} 2^{tb + d:<3} | {lg(t['eps_domain']):8.2f} {lg(t['eps_duplicate']):8.2f} {lg(t['eps_collision']):9.2f} {lg(t['eps_ref']):8.2f} {lg(t['pi_avg']):8.2f} {lg(t['hybrid']):8.3f} {lg(t['total']):8.3f} | {ok8!s:14} | {ok2!s:5}| {lim}")
            check(f"[{name}] T=2^{tb} d={d}: total <= 1/8 (exact)", ok8)
            if prev is not None: check(f"[{name}] T=2^{tb} d={d}: monotone in d", t["total"] >= prev)
            prev = t["total"]
            if mx is None or t["total"] > mx[0]: mx = (t["total"], name, tb, d)
            prev_t[(tb, d)] = t["total"]
    for d in DS:
        check(f"[{name}] d={d}: monotone in T", all(prev_t[(TS[i + 1], d)] >= prev_t[(TS[i], d)] for i in range(len(TS) - 1)))
print(f"\nmaximum certified total: {float(mx[0]):.8e} (log2 {lg(mx[0]):.4f}) at {mx[1]}, T=2^{mx[2]}, d={mx[3]}")
act_max = terms(40, 32, P["actual C=274943"])[3]["total"]
check("max (actual C, T=2^40, d=32) reproduces supervisor 5.97624543e-7 (relative 1e-6, display)", abs(float(act_max) / 5.97624543e-7 - 1) < 1e-6, f"{float(act_max):.8e}")
def need_s(tb, d):
    T = 2 ** tb; L = T * 2 ** d; B = T * (2 ** d - 1); N = L + B
    for s in range(200, 600):
        pi = L * F(1, 2 ** s) + F(2 * B, M * M)
        tot = (L * (F(1, 2 ** 128) + F(1, 2 ** 136) + F(1, 2 ** 144)) + F(L * (L - 1), 2 ** 257) + F(N * (N - 1), 2 * M)
               + (sqrt_up(T * (QP * SQ10 / 2 ** 160 + F(1, 2 ** 160)) ** 2) + 2 * QP * sqrt_up(pi)) ** 2)
        if tot <= BUDGET: return s
r = (need_s(0, 0), need_s(40, 0), need_s(40, 32))
check("required-entropy thresholds 262 / 302 / 334 reproduced (objective not lowered)", r == (262, 302, 334), str(r))
check("model B (256-bit master): hybrid term >= 4 Q'^2 2^-256 >= 4 (vacuous; not qualified)", 4 * QP * QP * F(1, 2 ** 256) >= 4)
n = len(results); p = sum(results)
print(f"\nMANDATORY CHECKS: {n} run, {p} passed, {n - p} failed")
sys.exit(0 if p == n else 1)
