#!/usr/bin/env python3
"""BQS-001 CP8D-A-R2 mathematical models v5 (F-112): certified FORS concentration bound with outward-rounded Decimal interval arithmetic.
v1-v4 and their outputs are NOT modified (v4 imported read-only). Also: Candidate-B isolated SM-UD sensitivity and hypothetical size model.
Enclosure method: + - * / evaluated in ROUND_FLOOR / ROUND_CEILING contexts; ln/exp are correctly rounded (ROUND_HALF_EVEN, error <= 1/2 ulp),
so [r.next_minus(), r.next_plus()] encloses the true value. Usage: python3 -I bqs_qsec_models_v5.py <out.json> <out.md> <evidence-dir> <mathematics-dir>"""
import importlib.util, json, math, os, subprocess, sys, tempfile
from decimal import Decimal as D, Context, ROUND_FLOOR, ROUND_CEILING, ROUND_HALF_EVEN
from fractions import Fraction as Fr
HERE = os.path.dirname(os.path.abspath(__file__))
_sp = importlib.util.spec_from_file_location("bqs_v4", os.path.join(HERE, "bqs_qsec_models_v4.py")); V4 = importlib.util.module_from_spec(_sp); _sp.loader.exec_module(V4)
class Arith:
    def __init__(self, prec):
        self.F, self.C, self.N = (Context(prec=prec, rounding=r, Emin=-999999, Emax=999999) for r in (ROUND_FLOOR, ROUND_CEILING, ROUND_HALF_EVEN))
        self.ln2 = self.ln((D(2), D(2)))
    def fr(self, x): x = Fr(x); return (self.F.divide(D(x.numerator), D(x.denominator)), self.C.divide(D(x.numerator), D(x.denominator)))
    def add(self, a, b): return (self.F.add(a[0], b[0]), self.C.add(a[1], b[1]))
    def sub(self, a, b): return (self.F.subtract(a[0], b[1]), self.C.subtract(a[1], b[0]))
    def mul(self, a, b):
        lo = [self.F.multiply(x, y) for x in a for y in b]; hi = [self.C.multiply(x, y) for x in a for y in b]; return (min(lo), max(hi))
    def div(self, a, b):
        assert b[0] > 0
        lo = [self.F.divide(x, y) for x in a for y in b]; hi = [self.C.divide(x, y) for x in a for y in b]; return (min(lo), max(hi))
    def ln(self, a):
        assert a[0] > 0; return (self.N.ln(a[0]).next_minus(self.N), self.N.ln(a[1]).next_plus(self.N))
    def exp(self, a): return (self.N.exp(a[0]).next_minus(self.N), self.N.exp(a[1]).next_plus(self.N))
    def chernoff_ln(self, mu, m):
        """Enclosure of -mu + m(1 + ln mu - ln m) (natural log of the Chernoff tail bound e^-mu (e mu/m)^m)."""
        Mi = (D(m), D(m)); return self.sub(self.mul(Mi, self.add((D(1), D(1)), self.sub(self.ln(mu), self.ln(Mi)))), mu)
    def log2(self, a): return self.div(a, self.ln2)
def mu_bar(q, g, h):
    """Exact rational upper bound on E[#instances with >= g signatures]: 2^h * min(1, (q 2^-h)^g / g!) (union over g-subsets)."""
    return Fr(2 ** h) * min(Fr(1), Fr(q, 2 ** h) ** g / math.factorial(g))
def certify_m(A, mu, alloc_ln_lo, m):
    return Fr(m) > mu and A.chernoff_ln(A.fr(mu), m)[1] <= alloc_ln_lo
def select_m(A, mu, alloc_ln_lo):
    lo = math.floor(mu) + 1; step, prev, hi = 1, lo - 1, lo
    while not certify_m(A, mu, alloc_ln_lo, hi): prev, hi, step = hi, lo + step, step * 2
    while hi - prev > 1:
        mid = (prev + hi) // 2
        if certify_m(A, mu, alloc_ln_lo, mid): hi = mid
        else: prev = mid
    return hi
def fors_certified(q, prec=80, h=64, a=14, k=22, fail=Fr(1, 2 ** 128)):
    """For all but a `fail` fraction of histories (ROM uniform selection; negative association, Dubhashi-Ranjan), the conditional probability that one fresh
    H_msg output is fully covered is <= S / 2^(h + k a), S = sum_g m_g (g^k - (g-1)^k). Every numerical inequality is checked with outward rounding."""
    A = Arith(prec); half = fail / 2; G = 1
    while not (G > q or mu_bar(q, G, h) <= half): G += 1
    assert G < 2 ** a
    eps_G = Fr(0) if G > q else mu_bar(q, G, h)
    alloc = half / max(G - 1, 1); alloc_ln_lo = A.ln(A.fr(alloc))[0]
    S, used, rows = 0, Fr(0), []
    for g in range(1, G):
        cap = q // g
        if cap == 0: rows.append((g, 0, "zero")); continue
        mu = mu_bar(q, g, h); mc = select_m(A, mu, alloc_ln_lo)
        if mc >= cap: m, how = cap, "deterministic cap floor(q/g)"
        else: m, how = mc, "Chernoff (certified)"; used += alloc
        S += m * (g ** k - (g - 1) ** k); rows.append((g, m, how))
    total_fail = eps_G + used
    l2 = A.sub(A.log2(A.ln((D(S), D(S))) if S > 1 else (D(0), D(0))) if S > 1 else (D(0), D(0)), (D(h + k * a), D(h + k * a)))
    if S > 1: l2 = A.sub(A.div(A.ln((D(S), D(S))), A.ln2), (D(h + k * a), D(h + k * a)))
    return dict(q=q, G=G, S=S, m=[(g, m, how) for g, m, how in rows], eps_G=eps_G, total_failure=total_fail, failure_ok=total_fail <= fail,
                log2_bound_hi=l2[1], log2_bound_lo=l2[0], prec=prec)
def main(outj, outm, evdir, mdir):
    R = {"version": "cp8d-a-r2-v5", "checks": []}; C = R["checks"]; A = Arith(80)
    def ck(n, ok, d=""): C.append(dict(name=n, ok=bool(ok), detail=str(d)[:300]))
    # 1. reproduce supervisor's failing v4 Chernoff selections (target -135)
    sup = {20: D("-135.02395445"), 30: D("-135.00107209"), 40: D("-134.99986584"), 48: D("-133.86633925")}
    R["v4_chernoff_reproduction"] = {}
    for e in (20, 30, 40, 48, 60):
        m4 = V4.chernoff_m(float(e), -135.0); v = A.log2(A.chernoff_ln((D(2) ** e, D(2) ** e), m4))
        R["v4_chernoff_reproduction"][f"2^{e}"] = dict(m_v4=m4, log2_tail_lo=str(v[0])[:22], log2_tail_hi=str(v[1])[:22], certified_fails=v[0] > -135, certified_meets=v[1] <= -135)
        if e in sup: ck(f"F-112 v4 chernoff_m(2^{e}, -135): certified log2 tail matches supervisor {sup[e]} (+-1e-8)", abs(v[0] - sup[e]) < D("1e-8") and abs(v[1] - sup[e]) < D("1e-8"), (v[0], m4))
    rr = R["v4_chernoff_reproduction"]
    ck("F-112 supervisor pattern: 2^20, 2^30 meet; 2^40, 2^48, 2^60 certified to FAIL -135", rr["2^20"]["certified_meets"] and rr["2^30"]["certified_meets"] and all(rr[f"2^{e}"]["certified_fails"] for e in (40, 48, 60)), {k_: v["log2_tail_hi"][:12] for k_, v in rr.items()})
    # 2. reproduce v4 q=2^64 scenario failures (uncapped Chernoff selections vs v4's own target)
    q, h = 1 << 64, 64; G4 = 1
    while True:
        T = V4.log2_bin_tail(q, G4, h)
        if T == V4.NEG or h + T <= -129: break
        G4 += 1
    tgt4 = -129 - math.log2(max(G4, 2)); fails = []
    for g in range(1, G4):
        mu_l = h + V4.log2_bin_tail(q, g, h); mc = V4.chernoff_m(mu_l, tgt4)
        mu = A.exp(A.mul((D(mu_l), D(mu_l)), A.ln2)); v = A.log2(A.chernoff_ln(mu, mc))
        if v[0] > D(tgt4) or Fr(mc) <= Fr(mu[1]): fails.append(dict(g=g, m=mc, log2_tail_lo=float(v[0]), target=tgt4))
    R["v4_q2^64_failing_uncapped_selections"] = dict(count=len(fails), supervisor_count=11, items=fails)
    ck(f"F-112 v4 q=2^64: certified-failing uncapped Chernoff selections reproduced (found {len(fails)}; supervisor reported 11)", len(fails) == 11, [f["g"] for f in fails])
    # 3. certified v5 FORS bounds
    R["fors_certified"] = {}; prev = None; mono = True
    for lbl, qq in (("1", 1), ("2^16", 1 << 16), ("2^24", 1 << 24), ("2^32", 1 << 32), ("2^48", 1 << 48), ("2^56", 1 << 56), ("2^60", 1 << 60), ("2^64", 1 << 64)):
        r = fors_certified(qq); r120 = fors_certified(qq, prec=120)
        ok_m = all(how != "Chernoff (certified)" or certify_m(A, mu_bar(qq, g, 64), A.ln(A.fr(Fr(1, 2 ** 129) / max(r["G"] - 1, 1)))[0], m) for g, m, how in r["m"])
        it = math.log2(math.pi / 8) - float(r["log2_bound_hi"]) / 2
        R["fors_certified"][lbl] = dict(G=r["G"], log2_success_bound_upper=str(r["log2_bound_hi"])[:24], log2_success_bound_lower_enclosure=str(r["log2_bound_lo"])[:24],
            idealized_grover_log2_iterations_from_bound=it, failure_le_2pow_minus128=r["failure_ok"], failure_log2_upper=math.log2(r["total_failure"]) if r["total_failure"] > 0 else None,
            m_selection=[dict(g=g, m=m, method=how) for g, m, how in r["m"] if m], prec120_same_selection=[x[:2] for x in r["m"]] == [x[:2] for x in r120["m"]],
            prec120_bound_diff=float(abs(r["log2_bound_hi"] - r120["log2_bound_hi"])), log2_mean_v2=V4.V2.fors(qq)["log2_p_mean"], status="CERTIFIED (numerics); CONDITIONAL (model: ROM, negative association)")
        x = R["fors_certified"][lbl]
        ck(f"FORS q={lbl}: every Chernoff threshold re-verified with outward rounding; total failure <= 2^-128 (exact); prec 120 identical selection", ok_m and r["failure_ok"] and x["prec120_same_selection"] and x["prec120_bound_diff"] < 1e-30, (x["G"], x["log2_success_bound_upper"][:10], x["failure_log2_upper"]))
        if prev is not None and r["log2_bound_hi"] < prev: mono = False
        prev = r["log2_bound_hi"]
    ck("FORS q=1: certified bound encloses exact -372", D(R["fors_certified"]["1"]["log2_success_bound_upper"]) >= -372 and D(R["fors_certified"]["1"]["log2_success_bound_upper"]) < D("-371.999999"))
    ck("FORS certified bounds monotone in q", mono)
    # 4. Candidate B sensitivity (isolated SM-UD term, Adv <= 12 w q / 2^(n/2), w = 16, success 1/2)
    R["candidate_B_isolated_sm_ud_log2_q_threshold"] = {str(n): {f"U=2^{u}": n / 2 - math.log2(384) - u for u in (0, 10, 20, 30, 40)} for n in (256, 288, 320, 384, 512)}
    cb = R["candidate_B_isolated_sm_ud_log2_q_threshold"]
    ck("Candidate B n=256, U=1: 119.415 (matches supervisor 2^119.415)", abs(cb["256"]["U=2^0"] - 119.415) < 1e-3, cb["256"]["U=2^0"])
    def sizes(N, k=None):
        l1 = 2 * N; l2 = math.floor(math.log2(l1 * 15) / 4) + 1; k = k or math.ceil(22 * N / 32)
        return dict(n_bytes=N, k=k, len=l1 + l2, sig=(1 + k * 15 + 64 + 8 * (l1 + l2)) * N, pk=2 * N)
    R["candidate_B_hypothetical_sizes"] = {str(8 * N): sizes(N) for N in (32, 36, 40, 48, 64)}
    ck("FIPS 205 Alg. 20 size formula reproduces SHA2-256s signature 29,792 B", sizes(32, 22)["sig"] == 29792)
    d = tempfile.mkdtemp(); r4 = subprocess.run([sys.executable, "-I", os.path.join(HERE, "bqs_qsec_models_v4.py"), os.path.join(d, "v4.json"), os.path.join(d, "v4.md"), evdir, mdir], capture_output=True, text=True)
    ck("historical v4 rerun 26/26, byte-identical JSON+markdown (v3, v2, v1 re-verified inside)", r4.returncode == 0 and open(os.path.join(d, "v4.json"), "rb").read() == open(os.path.join(evdir, "CP8D-A-R1-MATHEMATICAL-RESULTS.json"), "rb").read() and open(os.path.join(d, "v4.md"), "rb").read() == open(os.path.join(mdir, "MODEL-OUTPUT-V4.md"), "rb").read(), r4.stdout.strip()[:60])
    R["summary"] = dict(passed=sum(c["ok"] for c in C), total=len(C))
    out = json.dumps(V4.V3.jsafe(R), indent=1, allow_nan=False, default=str); json.loads(out); open(outj, "w").write(out)
    with open(outm, "w") as f:
        f.write("# CP8D-A-R2 model output v5 (generated; do not edit)\n\n## Certified FORS conditional-history bound (numerics CERTIFIED; model CONDITIONAL)\n\n| q | G | log2 success bound (upper) | log2 mean (v2) | idealized Grover log2 iterations | failure <= 2^-128 | prec-120 identical |\n|---|---|---|---|---|---|---|\n")
        for l, v in R["fors_certified"].items(): f.write(f"| {l} | {v['G']} | {v['log2_success_bound_upper'][:10]} | {v['log2_mean_v2']:.3f} | {v['idealized_grover_log2_iterations_from_bound']:.3f} | {v['failure_le_2pow_minus128']} | {v['prec120_same_selection']} |\n")
        f.write("\n## Candidate B isolated SM-UD term (w = 16): log2 q at Adv = 1/2 (NOT a construction security result)\n\n| n | U=1 | 2^10 | 2^20 | 2^30 | 2^40 |\n|---|---|---|---|---|---|\n")
        for n, row in cb.items(): f.write(f"| {n} | " + " | ".join(f"{x:.3f}" for x in row.values()) + " |\n")
        f.write("\n## Hypothetical sizes (HYPOTHETICAL; h=64, d=8, a=14, w=16, k scaled with n; not standardized)\n\n| n bits | k | len | pk B | sig B |\n|---|---|---|---|---|\n")
        for n, s in R["candidate_B_hypothetical_sizes"].items(): f.write(f"| {n} | {s['k']} | {s['len']} | {s['pk']} | {s['sig']} |\n")
        f.write("\n## Checks\n\n" + "\n".join(f"- {'PASS' if c['ok'] else 'FAIL'} {c['name']}" for c in C) + "\n")
    print(json.dumps(R["summary"])); [print("FAIL", c["name"], c["detail"]) for c in C if not c["ok"]]
    for l, v in R["fors_certified"].items(): print(f"q={l:5} G={v['G']:3} bound<= {v['log2_success_bound_upper'][:10]} mean={v['log2_mean_v2']:.3f} iters={v['idealized_grover_log2_iterations_from_bound']:.3f} fail_log2={v['failure_log2_upper']}")
    print("v4 repro:", {k_: (v["m_v4"], v["log2_tail_hi"][:14]) for k_, v in rr.items()}, "q2^64 fails:", len(fails), [f_["g"] for f_ in fails])
    print("B:", {n: round(r_["U=2^0"], 3) for n, r_ in cb.items()}, {n: (s["k"], s["sig"]) for n, s in R["candidate_B_hypothetical_sizes"].items()})
    return 0 if R["summary"]["passed"] == R["summary"]["total"] else 1
if __name__ == "__main__": sys.exit(main(*sys.argv[1:5]))
