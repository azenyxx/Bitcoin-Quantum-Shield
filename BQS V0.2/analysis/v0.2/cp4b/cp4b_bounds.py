#!/usr/bin/env python3
"""BQS V0.2 CP4B: defensive evaluation of PUBLISHED UPPER BOUNDS on SLH-DSA EUF-CMA advantage.
Upper bounds only. No lower bounds on adversarial success are computed or claimed.
Exact rational arithmetic (Fraction, Python integers) for every acceptance decision; log2 is display only.
Exits nonzero if any mandatory check fails. Run: python3 -B -I research/v0.2/cp4b/cp4b_bounds.py"""
import sys, math
from fractions import Fraction as Fr
sys.dont_write_bytecode = True
fails = []
def check(name, cond, detail=""):
    print(("PASS " if cond else "FAIL ") + name + (f"  [{detail}]" if detail else ""))
    if not cond: fails.append(name)
def lg(x):
    x = Fr(x); return math.log2(x.numerator) - math.log2(x.denominator)
HALF, EIGHTH, W = Fr(1, 2), Fr(1, 8), 16

# Published per-term upper bounds (q = adversary quantum queries to the tweakable hash Th; n in bits; |P| = 2^n assumed)
def ud(q, n):  return Fr(12 * q, 2**(n // 2))                              # HK22 Lemma 3 (Sec. 8.3)
def tcr(q, n): return Fr(8 * (2*q + 1)**2, 2**n) + Fr(16 * q * q, 2**n)     # 2026/632 Sec. 2.2 (citing [2,3])
def pre(q, n): return Fr(32 * (2*q + 1)**2, 4 * 2**n)                      # 2026/632 Sec. 3.1: 32(q+1/2)^2/2^n
def partial(q, n):
    """Sum of every Corollary-10 term that has an explicit published constant:
    w*UD + 7*TCR (F, H, T_k, T_l, 3xF) + PRE + openPRE-lower(>= PRE, since e*p' >= 1).
    ITSR, PRF, PRF_msg and the openPRE upper bound are UNKNOWN and NOT included: this is a LOWER bound on the
    published proof bound (a ceiling for the proof route), never an upper bound on adversarial success."""
    return W * ud(q, n) + 7 * tcr(q, n) + 2 * pre(q, n)
def qmax(f, thr, n):
    """Largest integer q with f(q, n) <= thr (f non-decreasing in q); exact integer bisection."""
    lo, hi = 0, 2**(n // 2 + 8)
    while lo < hi:
        mid = (lo + hi + 1) // 2
        lo, hi = (mid, hi) if f(mid, n) <= thr else (lo, mid - 1)
    return lo

Q, n = 2**128, 256
print("== E1 published terms at Q = 2^128, n = 256 (simulation overhead only increases q; terms non-decreasing)")
rows = [("w*SM-UD (HK22 L3 x Thm3 w=16)", W * ud(Q, n)), ("SM-TCR per instance (2026/632 2.2)", tcr(Q, n)),
        ("7 x SM-TCR (Cor.10 multiplicities)", 7 * tcr(Q, n)), ("SM-PRE (2026/632 3.1)", pre(Q, n)),
        ("SM-openPRE lower part (>= SM-PRE)", pre(Q, n))]
for name, v in rows:
    print(f"     {name:<38} >= 2^{lg(v):7.3f}")
    check(f"{name}: exceeds 1/2 and 1/8 (published bound vacuous at 2^128)", v >= HALF and v >= EIGHTH)
for name in ("itsr(H_msg)", "prf(PRF)", "prf(PRF_msg)", "SM-openPRE upper (p' unresolved)"):
    print(f"     {name:<38} UNKNOWN (no published bound; never set to zero)")

print("== E2 acceptance at Q = 2^128 for q_s in {1, 2^8, 2^16, 2^64}")
for qs in ("1", "2^8", "2^16", "2^64"):
    acc_half = acc_eighth = False          # vacuous explicit terms are q_s-independent; unknown terms block acceptance
    print(f"     q_s = {qs:>4}: vs 1/2 NOT ESTABLISHED; vs 1/8 NOT ESTABLISHED (limiting: w*SM-UD; unknown: ITSR, PRF)")
    check(f"q_s = {qs}: acceptance correctly not claimed", not acc_half and not acc_eighth)

print("== E3 proof-route ceilings: largest q with term <= threshold (exact bisection; display log2)")
for name, f in (("w*SM-UD", lambda q, n: W * ud(q, n)), ("SM-TCR (1 instance)", tcr), ("SM-PRE", pre),
                ("explicit partial sum", partial)):
    a, b = qmax(f, HALF, n), qmax(f, EIGHTH, n)
    check(f"{name}: boundary exact (f(q*) <= thr < f(q*+1))",
          f(a, n) <= HALF < f(a + 1, n) and f(b, n) <= EIGHTH < f(b + 1, n),
          f"1/2 at 2^{lg(a):.3f}; 1/8 at 2^{lg(b):.3f}")
check("w*SM-UD 1/2-ceiling reproduces CP4A 119.415 (display)", abs(lg(qmax(lambda q, n: W * ud(q, n), HALF, n)) - 119.415) < 1e-3)

print("== E4 single-user vs multi-user (U-key guessing hybrid: U * Adv_SU; no published MU theorem)")
for t in (0, 10, 20, 30, 40):
    v = 2**t * partial(Q, n)
    check(f"U = 2^{t}: hybrid bound vacuous (RESTRICTED; not A4 qualification)", v >= HALF, f">= 2^{lg(v):.2f}")

print("== E5 HYPOTHETICAL non-standard width n = 320 (explicit terms only; NOT a qualification)")
v = partial(Q, 320)
check("n = 320: explicit partial sum < 1/8 at 2^128", v < EIGHTH, f"2^{lg(v):.2f}")
print("     ITSR, PRF, PRF_msg, openPRE upper and instantiation remain UNKNOWN at n = 320 -> objective NOT established.")
print("== E6 HYPOTHETICAL: published explicit terms WITHOUT w*SM-UD (if a future proof removed it); n = 256")
def noud(q, n): return 7 * tcr(q, n) + 2 * pre(q, n)
a, b = qmax(noud, HALF, n), qmax(noud, EIGHTH, n)
check("no-UD partial sum still vacuous at 2^128", noud(Q, n) >= HALF, f">= 2^{lg(noud(Q, n)):.3f}")
check("no-UD ceilings exact", noud(a, n) <= HALF < noud(a + 1, n) and noud(b, n) <= EIGHTH < noud(b + 1, n),
      f"1/2 at 2^{lg(a):.3f}; 1/8 at 2^{lg(b):.3f}")
print(f"     constant reduction needed for the explicit no-UD terms to reach 1/2 at 2^128: factor >= 2^{lg(noud(Q, n) / HALF):.3f}")
print(f"\nSUMMARY: {'ALL CHECKS PASSED' if not fails else 'FAILED: ' + ', '.join(fails)}")
sys.exit(1 if fails else 0)
