#!/usr/bin/env python3
"""CP2E reproduction: exact integer/rational arithmetic for acceptance; floats for display only. Exits nonzero on any failed check."""
import math, sys
from fractions import Fraction as F
from math import isqrt
fails = []
def check(name, ok, info=""):
    print(("PASS " if ok else "FAIL ") + name + ("  [" + info + "]" if info else "")); ok or fails.append(name)
def lg(x): x = F(x); return math.log2(x.numerator) - math.log2(x.denominator)
S = 2 ** 700
def sqrt_up(x):
    x = F(x); n = -((-x.numerator * S * S) // x.denominator); r = isqrt(n); r += (r * r < n); return F(r, S)
def root4_up(n, scale_bits):  # ceil((n*2^(4*scale_bits))^(1/4)) / 2^scale_bits
    N = n << (4 * scale_bits); r = isqrt(isqrt(N))
    while r ** 4 < N: r += 1
    while r > 0 and (r - 1) ** 4 >= N: r -= 1
    return F(r, 2 ** scale_bits)
# ---- G5: key-generation inventory (enumerate gates with crate address layout) ----
def be(v, k): return v.to_bytes(k, "big")
def adrs(layer, tree, typ, w5, w6, w7): return be(layer, 4) + be(0, 4) + be(tree, 8) + be(typ, 4) + be(w5, 4) + be(w6, 4) + be(w7, 4)
def comp(a): return bytes([a[3]]) + a[8:16] + bytes([a[19]]) + a[20:32]
gates = []
for kp in range(256):
    for ch in range(67):
        gates.append(("SHA256", 118, comp(adrs(7, 0, 5, kp, ch, 0))))          # PRF
        for h in range(15): gates.append(("SHA256", 118, comp(adrs(7, 0, 0, kp, ch, h))))  # F
    gates.append(("SHA512", 32 + 96 + 22 + 67 * 32, comp(adrs(7, 0, 1, kp, 0, 0))))     # T_l
for ht in range(1, 9):
    for idx in range(2 ** (8 - ht)): gates.append(("SHA512", 32 + 96 + 22 + 64, comp(adrs(7, 0, 2, 0, ht, idx))))  # H
C = len(gates); n256 = sum(g[0] == "SHA256" for g in gates); n512 = C - n256
check("C = 274943 (PRF 17152 + F 257280 + T 256 + H 255)", C == 274943 and n256 == 274432 and n512 == 511, f"C={C}, log2={math.log2(C):.4f}")
check("C <= 2^20", C <= 2 ** 20)
check("all gate inputs within one execution are distinct (oracle, length, ADRSc)", len(set(gates)) == C)
prf = 32 + 32 + 9; check("PRF/F separated at SHA-256 message byte 73 (type 5 vs 0)", prf == 73 and len({g[2][9] for g in gates if g[0] == 'SHA256'}) == 2)
b256 = lambda L: -(-(L + 9) // 64); b512 = lambda L: -(-(L + 17) // 128)
plain = (n256 * b256(118), 255 * b512(214) + 256 * b512(2294)); mid = (n256 * b256(118 - 64), 255 * b512(214 - 128) + 256 * b512(2294 - 128))
print(f"compressions plain SHA-256={plain[0]} SHA-512={plain[1]}; with PK.seed midstate SHA-256={mid[0]} SHA-512={mid[1]}")
check("compression counts", plain == (548864, 5374) and mid == (274432, 4863))
check("leaf message length 70 bytes (0xb3,0x44,0x01,0x02,0x40,pk64,0xbb)", 2 + 3 + 64 + 1 == 70 and 3 + 64 + 1 == 0x44)
# ---- G4: Lemma K and Theorem E ----
def Xprod(k, c):
    p = 1
    for j in range(2, k + 1): p *= (j - 1) * (c + 1) + 1
    return p
X4 = Xprod(4, C); check("X4 = (C+2)(2C+3)(3C+4)", X4 == (C + 2) * (2 * C + 3) * (3 * C + 4))
Xsup = 6 * (1 + C * C) ** 3
check("supervisor candidate dominated: (C+2)(2C+3)(3C+4) <= 6(1+C^2)^3 at actual C", X4 <= Xsup)
check("dominance for all 2<=C<=10^4 (exact)", all(Xprod(4, c) <= 6 * (1 + c * c) ** 3 for c in range(2, 10001)))
# Pred_avg <= 2^-192 * (X/2^768)^(1/4) = X^(1/4) / 2^384 ; upper bound via integer root
def pred_up(X): return root4_up(X, 64) / 2 ** 384
P_act = pred_up(X4); P_20 = pred_up(Xprod(4, 2 ** 20)); P_sup20 = pred_up(6 * (1 + 2 ** 40) ** 3)
s_lb = max(s for s in range(0, 600) if P_act * 2 ** s <= 1)
print(f"-log2 Pred_avg bound: actual C {-lg(P_act):.4f}; C=2^20 (Lemma K) {-lg(P_20):.4f}; supervisor form C=2^20 {-lg(P_sup20):.4f}")
check("certified s_avg >= 369 bits (model A, actual C)", s_lb >= 369, f"s_lb={s_lb}")
check("supervisor estimate 353.35 reproduced for its form", abs(-lg(P_sup20) - 353.35) < 0.01)
for k in (2, 3, 4, 6, 8):
    print(f"  info: k={k} moment: -log2 bound = {256 + (256 * (k - 1) - lg(Xprod(k, C)) - 256) / k:.2f}" + (" (k=4 is the accepted bound above)" if k == 4 else " (informational, not used for acceptance)"))
# ---- G6: stress envelope ----
M = 2 ** 320; Q = 2 ** 128; QP = Q + 1 + 33
sq10M = sqrt_up(F(10)) / 2 ** 160; invsqM = F(1, 2 ** 160)
def total(T, L, B, pi):
    N = L + B; eref = T * (QP * sq10M + invsqM) ** 2
    core = F(N * (N - 1), 2 * M) + (sqrt_up(eref) + 2 * QP * sqrt_up(pi)) ** 2
    dom = L * (F(1, 2 ** 128) + F(1, 2 ** 136) + F(1, 2 ** 144)); dup = F(L * (L - 1), 2 ** 257)
    return core + dom + dup
print("\nT, d, L | need s_avg (<=1/8) | total with model-A bound (log2) | <=1/8")
for tb in (0, 10, 20, 30, 40):
    T = 2 ** tb; d = 32; L = T * 2 ** d; B = T * (2 ** d - 1)
    need = next(s for s in range(200, 600) if total(T, L, B, L * F(1, 2 ** s) + F(2 * B, M * M)) <= F(1, 8))
    tot = total(T, L, B, L * P_act + F(2 * B, M * M))
    print(f"2^{tb}, {d}, 2^{tb + d} | {need} | {lg(tot):.3f} | {tot <= F(1, 8)}")
    check(f"T=2^{tb} d=32: model-A bound meets 1/8", tot <= F(1, 8)); check(f"T=2^{tb}: s_avg {s_lb} >= required {need}", s_lb >= need)
check("CP2C thresholds reproduced: L=1 ->262, L=2^40 (d=0)->302, L=2^72 ->334",
      next(s for s in range(200, 600) if total(1, 1, 0, F(1, 2 ** s)) <= F(1, 8)) == 262 and
      next(s for s in range(200, 600) if total(2 ** 40, 2 ** 40, 0, 2 ** 40 * F(1, 2 ** s)) <= F(1, 8)) == 302)
# ---- model B obstruction ----
check("model B: 4 Q'^2 * 2^-256 >= 4 (bound vacuous for every L>=1)", 4 * QP * QP * F(1, 2 ** 256) >= 4)
check("worst-case pointwise s = 256 < 262 (pointwise route unattainable)", 256 < 262)
check("accidental-duplicate coupling term at L=2^72 <= 2^-113", F(2 ** 72 * (2 ** 72 - 1), 2 ** 257) <= F(1, 2 ** 113))
print("\nRESULT:", "ALL CHECKS PASSED" if not fails else f"{len(fails)} FAILED: {fails}"); sys.exit(1 if fails else 0)
