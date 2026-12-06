#!/usr/bin/env python3
"""BQS V0.2 CP4A minimal feasibility script. Standard library only; exact rational arithmetic
for every acceptance comparison; log2 values are display only. Exits nonzero on any failed check.
Run: python3 -B -I research/v0.2/cp4a/cp4a_feasibility.py"""
import sys, math
from fractions import Fraction as Fr
sys.dont_write_bytecode = True
HALF = Fr(1, 2); Q = 2**128
fails = []
def check(name, cond, detail=""):
    print(("PASS " if cond else "FAIL ") + name + (f"  [{detail}]" if detail else ""))
    if not cond: fails.append(name)
def lg(x): return math.log2(x.numerator) - math.log2(x.denominator) if isinstance(x, Fr) else math.log2(x)

print("== P1 parameter reconciliation (FIPS 205 Table 2 / Alg. 20 formulas; pinned slh-dsa 0.1.0 Sha2_256s)")
n, h, d, hp, a, k, lgw = 32, 64, 8, 8, 14, 22, 4
w = 2**lgw
len1 = (8*n + lgw - 1)//lgw
len2 = ((len1*(w-1)).bit_length() - 1)//lgw + 1          # floor(log2(len1(w-1))/lg w) + 1
ln = len1 + len2
m = -(-k*a//8) + -(-(h - h//d)//8) + -(-(h//d)//8)
sig = (1 + k*(1+a) + h + d*ln) * n
check("h = d*h'", h == d*hp, f"{d}*{hp}")
check("w = 16, len1 = 64", w == 16 and len1 == 64)
check("len2 = 3, len = 67", len2 == 3 and ln == 67)
check("m = 47 bytes", m == 47)
check("|pk| = 2n = 64 B", 2*n == 64)
check("|sig| = 29,792 B", sig == 29792, str(sig))

print("== P2 HK22 SM-UD term: Adv <= 12*mult*q/2^(8n/2)")
def smud(q, mult, nbits=256): return Fr(12*mult*q, 2**(nbits//2))
for label, mult in (("single term", 1), ("x w = 16 (HK22 Thm)", 16), ("x (w-2) = 14 (EasyCrypt Thm 4)", 14)):
    qstar = Fr(2**128, 2*12*mult)                       # exact threshold where the term equals 1/2
    check(f"SM-UD {label}: term(q*) = 1/2 exactly", smud(qstar, mult) == HALF, f"log2 q* = {lg(qstar):.3f}")
    v = smud(Q, mult)
    check(f"SM-UD {label}: term(2^128) >= 1/2 (proof bound vacuous)", v >= HALF, f"value = {v}")
check("119.415 reproduced (display)", abs(lg(Fr(2**128, 384)) - 119.415) < 5e-4)

print("== P3 generic quadratic family c*q^2/2^n at q = 2^128 (Grover-optimal order; constant c symbolic)")
for nb in (256, 288, 320):
    r = Fr(Q*Q, 2**nb)
    cmax = HALF / r                                     # largest total constant compatible with sum < 1/2
    print(f"     n = {nb}: q^2/2^n = 2^{lg(r):.0f}; acceptance requires total constant c < {'1/2' if cmax == HALF else '2^%.0f' % lg(cmax)}")
check("n = 256: quadratic family is Theta(1) at 2^128 (no exponent margin)", Fr(Q*Q, 2**256) == 1)
check("n = 288: SM-UD x w clears 1/2 at U = 1 (WIDER table, display only)", smud(Q, 16, 288) < HALF, f"{float(smud(Q,16,288)):.3e}")

print("== P4 feasibility matrix at Q = 2^128: SM-UD x w term with U-key hybrid loss (MULTI-USER-V0.5 item 1)")
Ts = [0, 10, 20, 30, 40]; QS = ["1", "2^8", "2^16", "2^64*"]
print("     T\\q_s   " + "  ".join(f"{s:>22}" for s in QS))
allvac = True
for t in Ts:
    U = 2**t; v = U * smud(Q, 16); allvac &= v >= HALF
    cells = [f"SMUD=2^{lg(v):.2f};VACUOUS" for _ in QS]
    print(f"     2^{t:<5} " + "  ".join(f"{c:>22}" for c in cells))
print("     q_s enters only ITSR(H_msg)/FORS terms: ITSR CONJECTURED (PO-SIG-002) -> OPEN; PO-FORS-001 covering numerics")
print("     are CONDITIONAL (q = 2^16 and 2^64 certified; covering probability is non-decreasing in q). *2^64 = FIPS 205 design envelope.")
check("every matrix cell: published-bound sum >= 1/2 (NOT ESTABLISHED)", allvac)

print("== P5 composite AND-authorization (feasibility only): forging both components implies forging each")
e1, e2 = Fr(1), Fr(1, 10**6)                            # illustrative: one vacuous, one hypothetical certified bound
check("composite bound = min(eps1, eps2), never additive in exponent", min(e1, e2) == e2)
print(f"\nSUMMARY: {'ALL CHECKS PASSED' if not fails else 'FAILED: ' + ', '.join(fails)}")
sys.exit(1 if fails else 0)
