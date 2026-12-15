"""BQS CP1: independent exact recomputation of p = Pr[uniform 32-byte string is strict-DER (BIP66
IsValidSignatureEncoding) incl. any hashtype byte]. Exact rational arithmetic; no upstream code used."""
from fractions import Fraction as F
import math
def f(L):  # Pr[L-byte random integer field is valid strict-DER: non-negative, minimally encoded]
    return F(1, 2) if L == 1 else F(127, 256) + F(1, 256) * F(1, 2)
def p_der(total=32):
    body = total - 1            # minus hashtype byte
    rs = body - 6               # minus 30 len 02 lenR 02 lenS
    return sum(f(a) * f(rs - a) for a in range(1, rs)) / F(2) ** 48, rs - 1
if __name__ == "__main__":
    p, splits = p_der()
    print(f"splits={splits} p={float(p):.6e} log2(1/p)={-math.log2(p):.4f}")
