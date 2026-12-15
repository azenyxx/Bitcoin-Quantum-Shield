"""BQS CP4 IDEALISED-COST paradigm bound (derived from family_bound_v3; HYPOTHETICAL costs).
Question: even with near-free selection gating, does the DER-puzzle-stack paradigm reach QSEC_eff>=128 inside 201 ops / 10,000 B at practical owner cost?
Original v3 docstring follows.
 Units: candidate tests (primary), digests; $ only as ESTIMATED.
Owner model (renewal, exact expectation under A2): attempt = pin search (Exp, mean 1/p) then rounds k with
pi_k = 1-exp(-rho_k), rho_k = C(n_k,t_k) m_k K p; round cost E[min(Geom,S_k)] = pi_k/p (exact for geometric); failure of any round
discards the attempt (new tx => all digests change). E[tests] = (1/p) * (1 + sum_k prod_{j<=k} pi_j) / prod_k pi_k.
Effective QSEC: min over e extra table preimages (each 2^((w_t - log2 n)/2) Grover queries, gain = greedy sum log2 C(t_k+e_k,t_k))
and f extra menu preimages (each 2^((w_m - log2 sum K)/2), gain 1 bit) of log2(e*Cp + f*Cm + 2^((SEC-G-f)/2))  [HEURISTIC gains].
Costs: ops = 16 + sum_k (s t_k + c + x_k t_k + 2[m=4]); measured s=9,c=14 (s/c of selection+gather+CMS EXPERIMENTALLY VERIFIED
in CP3 synthetic as 9t+3; menu 7 + puzzle 4 measured in CP2); x_k = chain rung extra ops. Bytes/scriptSig calibrated to PQB 4,696 / 1,424."""
import math, itertools
import numpy as np
L = 45.42585923361415; P2 = 2.0**L; RATE, USD_H = 5.5e9, 0.375
def C(n, k): return math.comb(n, k) if 0 <= k <= n else 0
def owner_v3(ts, n, mKs, mKpin):
    a, pis, rhos = n, [], []
    for t, mK in zip(ts, mKs):
        if a < t: return None
        rho = C(a, t) * mK / P2; a -= t; pis.append(-math.expm1(-rho)); rhos.append(rho)
    run, acc, dig = 1.0, 1.0, 1.0 / mKpin
    for pi, mK in zip(pis, mKs): dig += run * pi / mK; run *= pi; acc += run
    if run <= 0: return None
    return dict(E=math.log2(acc / run) + L, D=math.log2(dig / run) + L, Pi=run, pis=pis, rhos=rhos)
def owner_cp2(ts, n, mK):
    per, lp, a = P2, 0.0, n
    for t in ts: sp = C(a, t) * mK; per += min(P2, sp); lp += math.log2(-math.expm1(-sp / P2)); a -= t
    return math.log2(per) - lp
def mc(o, N=100000, seed=12345):
    rng = np.random.default_rng(seed); tot = np.zeros(N); done = np.zeros(N, bool); it = 0
    while not done.all() and it < 20000:
        idx = np.flatnonzero(~done); k = len(idx); cost = rng.exponential(1.0, k); ok = np.ones(k, bool)
        for pi, rho in zip(o['pis'], o['rhos']):
            succ = rng.random(k) < pi; cs = -np.log1p(-rng.random(k) * pi); cost += np.where(ok, np.where(succ, cs, rho), 0.0); ok &= succ
        tot[idx] += cost; done[idx] = ok; it += 1
    q = np.percentile(tot, [50, 95, 99]); return [math.log2(x) + L for x in q], math.log2(tot.mean()) + L
def rung_extra(w, r): return [max(0, math.ceil((r - k) / 2) - 1) for k in range(r)] if w == 256 else ([0] * r if r <= 2 else [r - k - 1 for k in range(r)])
def spk_bytes(n, ts, K, wt, wm, x, X=0, menus=True):
    tb = n * (11 + wt // 8 + 1) + max(0, n - 127); rd = sum(1 + t * (10 + 1 + xi) + 42 + 2 + 4 * (t + 1) + 1 for t, xi in zip(ts, x))
    return 5 + tb + rd + ((len(ts) + 1) * K * (1 + wm // 8) if menus else 0) + X
PQB_menu = 44 * 21; X_CAL = 4696 - (spk_bytes(109, (8, 9), 0, 160, 160, [0, 0], menus=False) + PQB_menu)
def ss_bytes(ts): return sum(t * 35 + (t + 1) * 34 for t in ts) + 51 + 44 * (len(ts) + 1)
G = dict(n=109, ts=(8, 9))
b = owner_v3((8, 9), 109, (192, 64), 72); W0 = b['E']
print(f"X_CAL={X_CAL} B; model PQB spk={spk_bytes(109,(8,9),0,160,160,[0,0],menus=False)+PQB_menu+X_CAL} (4696) scriptSig={ss_bytes((8,9))} (1424)")
print(f"synthetic byte-model check (no menus/pin/cosig): A={spk_bytes(109,(8,),0,160,160,[0],menus=False)} B={spk_bytes(109,(8,9),0,256,256,[0,0],menus=False)} C={spk_bytes(109,(5,5,5),0,256,256,rung_extra(256,3),menus=False)}")
mcq, mcm = mc(b)
print(f"PQB baseline v3: E=2^{W0:.3f} tests (CP2 formula 2^{owner_cp2((8,9),109,128):.2f} w/ mixed mK approx; CP2 report 2^47.45) digests=2^{b['D']:.2f} "
      f"P(attempt ok)={b['Pi']:.3f} MC: mean 2^{mcm:.3f} p50 2^{mcq[0]:.2f} p95 2^{mcq[1]:.2f} p99 2^{mcq[2]:.2f}  $est={2**W0/RATE/3600*USD_H:.2f}")
for ts, n, mK in (((5, 5, 5), 272, 192), ((5, 5, 5), 178, 192), ((6, 6, 7, 7, 7), 154, 64)):
    o = owner_v3(ts, n, [mK] * len(ts), 72); print(f"  old-vs-new t={ts} n={n} mK={mK}: CP2 2^{owner_cp2(ts,n,mK):.2f} vs v3 2^{o['E']:.2f}")
SC = {'hyp_s3_c6': (3, 6), 'hyp_s4_c6': (4, 6), 'hyp_s2_c8': (2, 8)}; res = []
for scn, (s, c) in SC.items():
    for r in range(1, 9):
        for wt in (160, 256):
            for wm in (160, 256):
                x = rung_extra(wt, r)
                for K in (16, 64, 256):
                    for m in (12, 4):
                        SEC = (L - math.log2(6)) + r * (L - math.log2(m))
                        for ts in itertools.combinations_with_replacement(range(4, 11), r):
                            for order in {ts[::-1], ts}:
                                ops = 16 + sum(s * t + c + xi * t + (2 if m == 4 else 0) for t, xi in zip(order, x))
                                if ops > 201: continue
                                nmax = 0
                                for n in range(sum(order) + 1, 451):
                                    if spk_bytes(n, order, K, wt, wm, x, X_CAL) > 10000: break
                                    nmax = n
                                if nmax == 0: continue
                                ssi = sum(3 * t + 1 for t in order) + 2 * (r + 1) + 4
                                if ssi + 1 + 2 * nmax + (r + 1) * K > 1000: continue
                                o = owner_v3(order, nmax, [m * K] * r, 6 * K)
                                if o is None: continue
                                res.append(dict(scn=scn, r=r, wt=wt, wm=wm, K=K, m=m, ts=order, n=nmax, ops=ops, SEC=SEC, o=o,
                                                bytes=spk_bytes(nmax, order, K, wt, wm, x, X_CAL), ss=ss_bytes(order)))
# effective QSEC (cache G per ts)
Gc = {}
for d in res:
    key = d['ts']
    if key not in Gc:
        ek, g, Gs = [0] * len(key), 0.0, [0.0]
        for _ in range(16):
            gains = [math.log2(C(t + e + 1, t) / C(t + e, t)) for t, e in zip(key, ek)]; i = max(range(len(key)), key=lambda i: gains[i]); g += gains[i]; ek[i] += 1; Gs.append(g)
        Gc[key] = Gs
    cp = (d['wt'] - math.log2(d['n'])) / 2; cm = (d['wm'] - math.log2((d['r'] + 1) * d['K'])) / 2; best = d['SEC'] / 2
    for e in range(17):
        for f in range(d['r'] + 2):
            terms = ([math.log2(e) + cp] if e else []) + ([math.log2(f) + cm] if f else []) + [(d['SEC'] - Gc[key][e] - f) / 2]
            mx = max(terms); best = min(best, mx + math.log2(sum(2**(t - mx) for t in terms)))
    d['Q'] = best
print(f"\nconfigs evaluated={len(res)}")
def fmt(d): return (f"Qeff={d['Q']:.2f} (nom {d['SEC']/2:.2f}) E=2^{d['o']['E']:.2f} [{2**(d['o']['E']-W0):.1f}x PQB, ${2**d['o']['E']/RATE/3600*USD_H:.1f} est] "
                    f"r={d['r']} t={d['ts']} n={d['n']} K={d['K']} m={d['m']} w={d['wt']}/{d['wm']} ops={d['ops']} spk={d['bytes']}B ss~{d['ss']}B wt~{4*(d['ss']+84)}")
for scn in SC:
    R = [d for d in res if d['scn'] == scn]; print(f"\n=== scenario {scn} ({'MEASURED s,c' if scn=='measured' else 'HYPOTHETICAL-IDEAL s,c'}) ===")
    for Qt in (64, 72, 80, 96, 112, 128):
        ok = [d for d in R if d['Q'] >= Qt]
        if not ok: print(f"  Qeff>={Qt}: none"); continue
        d = min(ok, key=lambda d: d['o']['E'])
        try: q, _ = mc(d['o'], 40000) if 1 / d['o']['Pi'] < 3000 else (None, None)
        except Exception: q = None
        print(f"  Qeff>={Qt}: " + fmt(d) + (f" p95=2^{q[1]:.2f} p99=2^{q[2]:.2f}" if q else " p95: n/a (restart prob too high for MC)"))
    for mult in (1, 2, 5, 10, 100):
        ok = [d for d in R if d['o']['E'] <= W0 + math.log2(mult)]
        if ok: d = max(ok, key=lambda d: (d['Q'], -d['o']['E'])); print(f"  envelope {mult:>3}x baseline: max " + fmt(d))
        else: print(f"  envelope {mult}x: none")
    for w in (160, 256):
        R2 = sorted([d for d in R if d['wt'] == w and d['wm'] == w], key=lambda d: (-d['Q'], d['o']['E'])); fr, bestE = [], 1e9
        for d in R2:
            if d['o']['E'] < bestE - 0.05: fr.append(d); bestE = d['o']['E']
        print(f"  Pareto (Qeff vs owner E), w={w}: " + '; '.join(f"Q{d['Q']:.1f}@2^{d['o']['E']:.1f}" for d in fr[:14]))
print("\nsetup work (all configs): n*r SHA-256 + (r+1)*K EC mults  <= 2^13 operations (negligible) [MATHEMATICALLY DERIVED]")
