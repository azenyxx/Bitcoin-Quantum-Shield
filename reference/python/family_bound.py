"""BQS CP2: owner-cost envelope for the PQB-like family F under MAX_OPS_PER_SCRIPT=201 (legacy).
F = guard(2)+cosig(4)+pin(10) [F0=16] + r rounds; round(t) ops = s*t + c (+2 if compressed-only m=4); measured s=9,c=14.
SEC = (L - log2 6) + sum_i (L - log2 m_i) under A2; QSEC = SEC/2 (idealised).  Owner: expected candidate tests with re-pin on
round exhaustion: log2[(2^L + sum_i min(2^L, C(n_i,t_i) m K)) / prod_i (1 - exp(-rho_i))], rho_i = C(n_i,t_i) m K / 2^L.
Bytes: 31 n + 21 K (r+1) + 200 <= 10000; stack: n <= 450. Grid: r<=6, t_i<=12, K in {16,64,256}, uniform m in {12,4}."""
import math, itertools
L = 45.42585923361415
def owner(ts, n, mK):
    per, lp, avail = 2**L, 0.0, n
    for t in ts:
        if avail < t: return None
        sp = math.comb(avail, t) * mK; rho = sp / 2**L; per += min(2**L, sp); avail -= t
        lp += math.log2(-math.expm1(-rho))
    return math.log2(per) - lp
print("calibration PQB (t=8,9; n=109; mK=192,64): owner ~2^%.2f tests" % (math.log2(3*2**L) - math.log2(-math.expm1(-math.comb(109,8)*192/2**L)) - math.log2(-math.expm1(-math.comb(101,9)*64/2**L))))
SC = {'measured(s=9,c=14)': (9, 14), 'no_key_roll(s=8,c=13)': (8, 13), 'compact(s=4,c=8)': (4, 8), 'hypothetical(s=2,c=6)': (2, 6)}
for name, (s, c) in SC.items():
    pts = []
    for r in range(1, 7):
        for K in (16, 64, 256):
            nmax = min((9800 - 21 * K * (r + 1)) // 31, 450)
            if nmax < r: continue
            for m in (12, 4):
                q = ((L - math.log2(6)) + r * (L - math.log2(m))) / 2; ex = 2 if m == 4 else 0
                for ts in itertools.combinations_with_replacement(range(1, 13), r):
                    ops = 16 + sum(s * t + c + ex for t in ts)
                    if ops > 201: continue
                    for order in {ts, ts[::-1]}:
                        o = owner(order, nmax, m * K)
                        if o is not None: pts.append((q, o, ops, r, K, m, order, nmax))
    print(f"\n[{name}] configs={len(pts)}")
    for Q in (64, 72, 80, 96, 112, 128):
        ok = [p for p in pts if p[0] >= Q]
        if not ok: print(f"  QSEC>={Q}: NO configuration fits 201 ops"); continue
        b = min(ok, key=lambda p: p[1])
        print(f"  QSEC>={Q}: min owner 2^{b[1]:.1f} tests (QSEC={b[0]:.2f}, ops={b[2]}, rounds={b[3]}, K={b[4]}, m={b[5]}, t={b[6]}, n={b[7]})")
    for W in (47.5, 50, 55, 60):
        ok = [p for p in pts if p[1] <= W]
        print(f"  owner<=2^{W}: max QSEC {max(p[0] for p in ok):.2f}" if ok else f"  owner<=2^{W}: none")
