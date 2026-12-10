#!/usr/bin/env python3
"""CP11-B1 route-level check (ideal random function only; no SHA-2, no SLH-DSA data, no forgery).
Evaluates the standard Grover success formula sin^2((2k+1)θ_t), sinθ_t = sqrt(t/N), for the
single-target preimage game of a uniformly random n-bit -> n-bit function, N = 2^n, where the
target's preimage count t = 1 + Poisson(1) (image of a random point). k is fixed to the t=1
optimum. This lower-bounds the worst-case SM-PRE advantage at query budget k; it is NOT a lower
bound on signature forgery (F-V02-041)."""
import math, json
def value(n, k):
    N = 2.0 ** n; tot = 0.0; w = math.exp(-1.0); out = []
    for t in range(1, 60):
        p = w / math.factorial(t - 1)
        th = math.asin(math.sqrt(t / N)); s = math.sin((2 * k + 1) * th) ** 2
        tot += p * s
    return tot
res = {}
for n in (256, 320):
    k_opt = math.floor(math.pi / (4 * math.asin(math.sqrt(1 / 2.0 ** n))))
    res[f"n={n}"] = {"k_opt_log2": math.log2(k_opt), "k_opt<=2^128": k_opt <= 2 ** 128,
                    "E_t[success] at k_opt (if k_opt<=2^128)": value(n, k_opt) if k_opt <= 2 ** 128 else None,
                    "E_t[success] at k=2^128": value(n, 2 ** 128) if n == 320 else None}
res["n=256"]["E_t[success] at k=2^125"] = value(256, 2 ** 125)
print(json.dumps(res, indent=1))
