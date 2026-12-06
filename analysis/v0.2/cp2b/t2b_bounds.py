#!/usr/bin/env python3
"""CP2B exact-rational evaluation (decisions use exact Fractions; displayed log2 values are approximations rounded UP to 1e-6).
Sequential worst case (k = 1, q = Q). Fixed-set / planted alternative-preimage term (union over <= T distinct targets, CFHL Ex. 5.18 per target):
  eps_alt(T) = T * ((Q + T)^2 * 10 + 2 (Q + T) sqrt(10) + 1) / M        [B makes T extra classical queries -> q'' = Q + T rounds]
Recovery term (direct hybrid): eps_rec(T, s) = (1 + 2Q)^2 * T * 2^-s   [Pi <= sum_i Pred(x_i) <= T 2^-s]
CP2A original recovery constant for comparison: (1 + 4Q)^2 * 2^-s."""
import math
from fractions import Fraction as F
S10 = F(math.isqrt(10 * 10**60) + 1, 10**30); assert S10 * S10 >= 10
M = 2 ** 320; Q = 2 ** 128
def alt(T): a = Q + T; return T * (F(a * a * 10) + 2 * a * S10 + 1) / M
def rec(T, s, c=2): return F((1 + c * Q) ** 2 * T, 2 ** s)
def lg(x): n, d = x.numerator, x.denominator; v = math.log2(n) - math.log2(d) if max(n.bit_length(), d.bit_length()) < 1000 else (n.bit_length() - d.bit_length()) + math.log2(n / 2 ** (n.bit_length() - 60) / (d / 2 ** (d.bit_length() - 60)) * 2 ** 0); return math.ceil(v * 1e6 + 1) / 1e6
def smin(T, budget, c=2): return next(s for s in range(200, 700) if alt(T) + rec(T, s, c) < budget if budget == F(1, 2)) if budget == F(1, 2) else next(s for s in range(200, 700) if alt(T) + rec(T, s, c) <= budget)
print("Single target, improved constant (1+2Q)^2:")
for s in (259, 260, 261, 262): t = alt(1) + rec(1, s); print(f"  s={s}: total < 1/2: {t < F(1, 2)}; total <= 1/8: {t <= F(1, 8)}; log2(total) ~ {lg(t)}")
print(f"  smallest s (total < 1/2) = {smin(1, F(1, 2))}; (total <= 1/8) = {smin(1, F(1, 8))}; CP2A constant (1+4Q)^2 gives {smin(1, F(1, 2), 4)} / {smin(1, F(1, 8), 4)}")
print("Multi-target (any-target), T = 2^t:")
for t in (0, 10, 20, 30, 40):
    T = 2 ** t; print(f"  t={t:2}: log2 eps_alt <= {lg(alt(T))}; s_min(total < 1/2) = {smin(T, F(1, 2))}; s_min(total <= 1/8) = {smin(T, F(1, 8))}; log2 eps_rec at s=320 <= {lg(rec(T, 320))}")
print("Honest target collisions among T distinct inputs: Pr <= T(T-1)/(2M); T=2^40: log2 <=", lg(F(2**40 * (2**40 - 1), 2 * M)))
