#!/usr/bin/env python3
"""CP2A: exact-rational upper bounds for Lemma T1 (no floating point in the inequality; log2 printed rounded UP to 1e-6).
Term A (alternative preimage): ((q+1)*sqrt(10k/M) + 1/sqrt(M))^2 = ((q+1)^2*10k + 2(q+1)*sqrt(10k) + 1)/M, sqrt(10k) <= R_UP (rational).
Term B (original-input recovery): (1 + 4*q*sqrt(k))^2 / 2^s.  Evaluated for k = 1 (q = Q), the worst case in total-query units."""
import math
from fractions import Fraction as F
def sqrt_up(n, den=10**30):  # rational r with r >= sqrt(n)
    r = F(math.isqrt(n * den * den) + 1, den); assert r * r >= n; return r
def log2_up(x: F):  # upper bound on log2 of a positive rational, rounded up to 1e-6
    n, d = x.numerator, x.denominator; v = (n.bit_length() - d.bit_length()) + math.log2((n / 2 ** (n.bit_length() - 53)) / (d / 2 ** (d.bit_length() - 53))) if n.bit_length() > 60 and d.bit_length() > 60 else math.log2(n) - math.log2(d)
    return math.ceil(v * 1e6 + 1) / 1e6
def termA(q, k, logM): a = q + 1; return (F(a * a * 10 * k) + 2 * a * sqrt_up(10 * k) + 1) / F(2 ** logM)
def termB(q, k, s): return (1 + 4 * q * sqrt_up(k)) ** 2 / F(2 ** s)
Q = 2 ** 128
print(f"Term A, Q=2^128, k=1, M=2^320: log2 <= {log2_up(termA(Q, 1, 320))}")
for s in (256, 259, 263, 288, 320, 384, 506, 512): print(f"Term B, Q=2^128, k=1, s={s}: log2 <= {log2_up(termB(Q, 1, s))}")
tot = termA(Q, 1, 320) + termB(Q, 1, 320); print(f"Total at s=320: log2 <= {log2_up(tot)}; below 1/2: {tot < F(1, 2)}")
smin = next(s for s in range(200, 600) if termA(Q, 1, 320) + termB(Q, 1, s) < F(1, 2)); print(f"Smallest integer s with total < 1/2: {smin}; with total <= 1/8: {next(s for s in range(200, 600) if termA(Q, 1, 320) + termB(Q, 1, s) <= F(1, 8))}")
