#!/usr/bin/env python3
"""BQS-001 CP8D-A-R1 mathematical models v4. v1-v3 and their outputs are NOT modified (imported read-only).
F-105 analytic/certified Grover statuses; F-106 representability/domain validation; FORS conditional-history bound (F-90/F-103);
multi-user and reduction-term instantiation (CONDITIONAL, from partially extracted HK22 Lemma 3).
Usage: python3 -I bqs_qsec_models_v4.py <out.json> <out.md> <evidence-dir> <mathematics-dir>"""
import importlib.util, json, math, os, subprocess, sys, tempfile
from fractions import Fraction
HERE = os.path.dirname(os.path.abspath(__file__))
def _load(name, fn):
    sp = importlib.util.spec_from_file_location(name, os.path.join(HERE, fn)); m = importlib.util.module_from_spec(sp); sp.loader.exec_module(m); return m
V2 = _load("bqs_v2", "bqs_qsec_models_v2.py"); V3 = _load("bqs_v3", "bqs_qsec_models_v3.py")
NEG, LN2 = -math.inf, math.log(2); l2sum, l2add, Term, REQUIRED = V2.l2sum, V2.l2add, V3.Term, V3.REQUIRED
class InvalidInput(V3.InvalidInput): pass
# ---------------- F-106 representability
def num(x, name, allow_neg_inf=False):
    if isinstance(x, bool) or not isinstance(x, (int, float)): raise InvalidInput(f"{name}: not a real number")
    try: f = float(x)
    except OverflowError: raise InvalidInput(f"{name}: not representable as IEEE-754 double")
    if math.isnan(f): raise InvalidInput(f"{name}: NaN")
    if f == math.inf: raise InvalidInput(f"{name}: +inf")
    if f == NEG and not allow_neg_inf: raise InvalidInput(f"{name}: -inf not supported here")
    if f != 0.0 and math.isfinite(f) and abs(f) < sys.float_info.min: raise InvalidInput(f"{name}: subnormal (precision loss)")
    return f
def prob(x, name):
    x = num(x, name)
    if not 0.0 < x <= 1.0: raise InvalidInput(f"{name}: outside (0, 1]")
    return x
def in_range(x, lo, hi, name):
    if not lo <= x <= hi: raise InvalidInput(f"{name}: outside supported domain [{lo}, {hi}]")
    return x
def finite_out(y, name):
    if not math.isfinite(y): raise InvalidInput(f"{name}: derived value not finite")
    return y
# ---------------- F-105 Grover with analytic / certified-numerical statuses
PERIODIC = {1.0: Fraction(1, 2), 0.75: Fraction(1, 3), 0.5: Fraction(1, 4), 0.25: Fraction(1, 6)}  # p -> theta/pi exactly
EXACT_SIN2 = {Fraction(0): Fraction(0), Fraction(1, 2): Fraction(1), Fraction(1, 3): Fraction(3, 4), Fraction(2, 3): Fraction(3, 4),
              Fraction(1, 4): Fraction(1, 2), Fraction(3, 4): Fraction(1, 2), Fraction(1, 6): Fraction(1, 4), Fraction(5, 6): Fraction(1, 4)}
EPS, ERRC, K_SEARCH_BOUND = 2.0 ** -53, 64.0, 1 << 20
def err(phi): return ERRC * EPS * (abs(phi) + 1.0)   # assumption A-LIBM: asin/sqrt/sin within a few ulp; 64 ulp-scale margin
def grover(p, success, bound=K_SEARCH_BOUND):
    p, s = prob(p, "p"), prob(success, "success")
    if isinstance(bound, bool) or not isinstance(bound, int) or bound < 0: raise InvalidInput("bound: non-negative integer required")
    if p >= s: return dict(status="EXACT_ANALYTIC", k=0, achieved=p, log2_k=None, note="initial success p already meets threshold (exact comparison)")
    if p in PERIODIC:
        r, S = PERIODIC[p], Fraction(s)
        vals = [EXACT_SIN2[((2 * k + 1) * r) % 1] for k in range(r.denominator)]
        for k, v in enumerate(vals):
            if v >= S: return dict(status="EXACT_ANALYTIC", k=k, achieved=float(v), log2_k=None if k == 0 else math.log2(k), note=f"theta = pi*{r}; exact rational success {v}")
        return dict(status="UNREACHABLE_PROVEN", k=None, achieved=None, log2_k=None, sup_success=float(max(vals)), note=f"theta = pi*{r}; exact success set {sorted(set(str(v) for v in vals))}, all < threshold (exact rational comparison)")
    th, a = math.asin(math.sqrt(p)), math.asin(math.sqrt(s))
    k0 = max(1, math.ceil((a / th - 1) / 2))
    if k0 > 1 and not ((2 * k0 - 1) * th + err((2 * k0 - 1) * th) < a - err(a)): return dict(status="NUMERICALLY_INCONCLUSIVE", k=None, achieved=None, log2_k=None, note="analytic lower bound k0 not certified within error margin")
    for k in range(k0, k0 + bound + 1):
        phi = (2 * k + 1) * th; v, e = math.sin(phi) ** 2, err(phi)
        if v >= s + e: return dict(status="EXACT_NUMERICAL_CERTIFIED", k=k, achieved=v, error_bound=e, log2_k=math.log2(k), note="achieved - error_bound >= success; all smaller k certified below threshold (assumption A-LIBM)")
        if v > s - e: return dict(status="NUMERICALLY_INCONCLUSIVE", k=k, achieved=v, error_bound=e, log2_k=None, note="|achieved - success| within float error bound; no qualification")
    return dict(status="NOT_FOUND_WITHIN_BOUNDS", k=None, achieved=None, log2_k=None, searched=[k0, k0 + bound])
def grover_iterations(l, success):
    l, s = num(l, "log2_inv_p"), prob(success, "success"); in_range(l, 0.0, 2.0 ** 20, "log2_inv_p")
    if l <= 60: return grover(2.0 ** -l, s)
    return dict(status="ASYMPTOTIC_UNVERIFIED", k=None, achieved=None, log2_k=math.log2(math.asin(math.sqrt(s)) / 2) + l / 2, note="p < 2^-60; relative error O(sqrt p)")
def q_threshold_log2(n, alpha, c=1.0, success=0.5, U=1):
    n = in_range(num(n, "n"), 2.0 ** -20, 2.0 ** 16, "n"); alpha = in_range(num(alpha, "alpha"), 2.0 ** -20, 2.0 ** 20, "alpha")
    c = in_range(num(c, "c"), 2.0 ** -1000, 2.0 ** 1000, "c"); s = prob(success, "success")
    if isinstance(U, bool) or not isinstance(U, int) or not 1 <= U <= 2 ** 1000: raise InvalidInput("U: integer in [1, 2^1000] required")
    return finite_out((n + math.log2(s) - math.log2(c) - math.log2(U)) / alpha, "q_threshold")
def compose(terms, budget_log2, budget_unit, required=REQUIRED):
    try:
        num(budget_log2, "budget_log2")
        for t in terms:
            if isinstance(t, Term) and t.kind == "advantage": num(t.budget_log2, f"{t.name}.budget_log2"); num(t.log2_adv, f"{t.name}.log2_adv", allow_neg_inf=True)
    except InvalidInput as e: return dict(status="ERROR", reason=f"INVALID_INPUT: {e}", log2_adv_total=None)
    return V3.compose(terms, budget_log2, budget_unit, required)
# ---------------- FORS conditional-history bound
def log2_bin_tail(q, g, h, J=120):
    """log2 P(Binomial(q, 2^-h) >= g); explicit geometric bound on the omitted remainder (upper bound)."""
    if g > q: return NEG
    lpr = -h - math.log1p(-2.0 ** -h) / LN2; cur = V2.lbin(q, g, h); terms = [cur]; j = g
    while j < q and len(terms) < J: cur += math.log2(q - j) - math.log2(j + 1) + lpr; j += 1; terms.append(cur)
    tot = l2sum(terms)
    if j < q:
        lr = math.log2(q - j) - math.log2(j + 1) + lpr
        if lr >= 0: return 0.0
        tot = l2add(tot, cur + lr - math.log2(1 - 2.0 ** lr))
    return min(0.0, tot)
def chernoff_m(mu_log2, target_log2):
    """Smallest integer m >= 1 with P(X >= m) <= 2^target for X a sum of negatively associated indicators with mean mu (Chernoff: P(X>=m) <= e^-mu (e mu/m)^m)."""
    lnmu, mu = mu_log2 * LN2, 2.0 ** mu_log2 if mu_log2 < 1000 else math.inf
    f = lambda m: (-mu + m * (1 + lnmu - math.log(m))) / LN2
    m = max(1, math.floor(mu) + 1)
    if mu < 1e6:
        while f(m) > target_log2: m += 1
        return m
    e = 1.0
    while f(mu + e) > target_log2: e *= 2
    lo, hi = e / 2, e
    for _ in range(200):
        mid = (lo + hi) / 2
        if f(mu + mid) > target_log2: lo = mid
        else: hi = mid
    return int(math.ceil(mu + hi)) + 1
def fors_conditional(q, h=64, a=14, k=22, fail_log2=-128):
    """Upper bound B such that, for all but a 2^fail_log2 fraction of signing histories (q signatures, idealized uniform instance/index selection),
    the probability that one fresh H_msg output is fully covered by revealed FORS leaves is <= B.
    Per instance with gamma signatures each tree has <= gamma revealed leaves: cover <= (gamma/2^a)^k; P = 2^-h sum_I cover_I.
    sum_I gamma_I^k = sum_g N_{>=g} (g^k - (g-1)^k); N_{>=g} <= min(floor(q/g), Chernoff m_g) w.h.p.; max occupancy < G by union bound."""
    G = 1
    while True:
        T = log2_bin_tail(q, G, h)
        if T == NEG or h + T <= fail_log2 - 1: break
        G += 1
    assert G < 2 ** a
    tgt = fail_log2 - 1 - math.log2(max(G, 2)); S = 0; contrib = []
    for g in range(1, G):
        mu_l = h + log2_bin_tail(q, g, h); m = min(q // g, chernoff_m(mu_l, tgt)); d = g ** k - (g - 1) ** k; S += m * d; contrib.append((g, m, mu_l, math.log2(m * d) if m else None))
    lb = -h - k * a + math.log2(S)
    dom = max((c for c in contrib if c[3] is not None), key=lambda c: c[3])
    return dict(q_log2=math.log2(q), max_occupancy_bound_G=G, failure_prob_log2=fail_log2, log2_success_bound=lb,
                grover_log2_iterations_from_bound=math.log2(math.pi / 8) - lb / 2, dominant_gamma=dom[0], dominant_gamma_count_bound=dom[1],
                log2_p_mean_v2=V2.fors(q)["log2_p_mean"], transcript_bytes_log2=math.log2(q * 29_792), revealed_leaf_records_log2=math.log2(q * k), revealed_leaf_bytes_log2=math.log2(q * k * 32),
                status="CONDITIONAL (random-oracle uniform selection; negative association A-NA; covering attack only; not a security guarantee)")
def main(outj, outm, evdir, mdir):
    R = {"version": "cp8d-a-r1-v4", "checks": []}; C = R["checks"]
    def ck(n, ok, d=""): C.append(dict(name=n, ok=bool(ok), detail=str(d)[:300]))
    def raises(f, exc=InvalidInput):
        try: f(); return False
        except exc: return True
    s1 = 0.5000000000000001
    g3 = V3.grover_exact(0.5, s1); g4 = grover(0.5, s1)
    ck("F-105 v3 defect reproduced (p=1/2, s=0.5000000000000001 -> EXACT_VERIFIED k=2)", g3["status"] == "EXACT_VERIFIED" and g3["k"] == 2, g3)
    ck("F-105 v4: same input -> UNREACHABLE_PROVEN (exact rational success set {1/2})", g4["status"] == "UNREACHABLE_PROVEN", g4)
    ck("F-105 p=1, s=1/2 -> k=0 EXACT_ANALYTIC", grover(1.0, 0.5)["k"] == 0)
    ck("F-105 p=1/4, s=0.9 -> k=1 EXACT_ANALYTIC (success exactly 1)", grover(0.25, 0.9)["status"] == "EXACT_ANALYTIC" and grover(0.25, 0.9)["k"] == 1)
    ck("F-105 p=3/4, s=0.8 -> UNREACHABLE_PROVEN (success set {3/4, 0})", grover(0.75, 0.8)["status"] == "UNREACHABLE_PROVEN")
    ck("F-105 p=1/2, s=0.99 -> UNREACHABLE_PROVEN", grover(0.5, 0.99)["status"] == "UNREACHABLE_PROVEN")
    gk = grover(0.01, 0.9); gb = grover(0.01, gk["achieved"])
    ck("F-105 threshold equal to a computed value -> NUMERICALLY_INCONCLUSIVE, never EXACT", gk["status"] == "EXACT_NUMERICAL_CERTIFIED" and gb["status"] == "NUMERICALLY_INCONCLUSIVE", (gk["k"], gb["status"]))
    bad, cnt = [], 0
    for i in range(3, 31):
        for s in (0.1, 0.5, 0.9, 0.99):
            g = grover(2.0 ** -i, s); cnt += 1
            if not ((g["status"] == "EXACT_ANALYTIC" and g["k"] == 0 and 2.0 ** -i >= s) or (g["status"] == "EXACT_NUMERICAL_CERTIFIED" and g["achieved"] - g["error_bound"] >= s)): bad.append((i, s, g["status"]))
    ck(f"F-105 sweep p=2^-3..2^-30 x 4 thresholds: all {cnt} certified (achieved - error >= s) or exact k=0 (p >= s)", not bad, bad[:4])
    ck("F-105 bounded search preserved: p=0.3, s=0.99, bound=1 -> NOT_FOUND_WITHIN_BOUNDS", grover(0.3, 0.99, bound=1)["status"] == "NOT_FOUND_WITHIN_BOUNDS")
    ck("F-105 p=0.3, s=0.99 agrees with v3 k and is certified", grover(0.3, 0.99)["k"] == V3.grover_exact(0.3, 0.99)["k"] and grover(0.3, 0.99)["status"] == "EXACT_NUMERICAL_CERTIFIED", grover(0.3, 0.99))
    Ts = [0, 10, 20, 30, 40]; h320 = [grover_iterations(320 - t, 0.5)["log2_k"] for t in Ts]
    ck("H320 success-1/2 bit-identical to v3/v2 (158.6515 ... 138.6515)", h320 == [V3.search_units(320 - t)["grover"]["log2_k"] for t in Ts] and abs(h320[0] - 158.6515) < 1e-4, [round(x, 4) for x in h320])
    R["h320_success_half_log2_iterations"] = dict(zip([f"T=2^{t}" for t in Ts], h320))
    # F-106
    ck("F-106 v3 defect reproduced: q_threshold(256, alpha=1e-320) = inf", V3.q_threshold_log2(256, 1e-320) == math.inf)
    ck("F-106 v3 defect reproduced: num(10**400) raises OverflowError", raises(lambda: V3.num(10 ** 400, "x"), OverflowError))
    ck("F-106 v4 rejects alpha=1e-320 (subnormal) and alpha=1e-300 (domain)", raises(lambda: q_threshold_log2(256, 1e-320)) and raises(lambda: q_threshold_log2(256, 1e-300)))
    ck("F-106 v4 num(10**400) -> InvalidInput (deterministic)", raises(lambda: num(10 ** 400, "x")))
    ck("F-106 v4 rejects U=10**400, n=1e308, c=1e-320, success=5e-324", raises(lambda: q_threshold_log2(256, 1, 1.0, 0.5, 10 ** 400)) and raises(lambda: q_threshold_log2(1e308, 1)) and raises(lambda: q_threshold_log2(256, 1, 1e-320)) and raises(lambda: q_threshold_log2(256, 1, 1.0, 5e-324)))
    ck("F-106 compose: v3 raises OverflowError on 10**400; v4 returns ERROR", raises(lambda: V3.compose([Term("SIGNATURE", "advantage", 10 ** 400, 64.0, "q")], 64.0, "q"), OverflowError) and compose([Term("SIGNATURE", "advantage", 10 ** 400, 64.0, "q")], 64.0, "q")["status"] == "ERROR")
    ck("F-106 compose: subnormal budget rejected; NaN still rejected; valid still COMPLETE", compose([Term(x, "advantage", -50.0, 64.0, "q") for x in REQUIRED], 5e-324, "q")["status"] == "ERROR" and compose([Term(x, "advantage", float("nan") if x == "OTHER" else -50.0, 64.0, "q") for x in REQUIRED], 64.0, "q")["status"] == "ERROR" and compose([Term(x, "advantage", -50.0, 64.0, "q") for x in REQUIRED], 64.0, "q")["status"] == "COMPLETE")
    ck("F-106 valid multi-user inputs reproduce v3", all(q_threshold_log2(256, al, 1.0, 0.5, 1 << u) == V3.q_threshold_log2(256, al, 1.0, 0.5, 1 << u) for al in (1, 2) for u in (0, 10, 20, 30, 40)))
    # FORS conditional history
    R["fors_conditional"] = {}
    for lbl, q in (("1", 1), ("2^16", 1 << 16), ("2^24", 1 << 24), ("2^32", 1 << 32), ("2^48", 1 << 48), ("2^56", 1 << 56), ("2^60", 1 << 60), ("2^64", 1 << 64)): R["fors_conditional"][lbl] = fors_conditional(q)
    fc = R["fors_conditional"]
    ck("FORS q=1: bound equals exact value 2^-372", abs(fc["1"]["log2_success_bound"] + 372) < 1e-12)
    ck("FORS bound monotone non-decreasing in q", all(fc[a]["log2_success_bound"] <= fc[b]["log2_success_bound"] + 1e-9 for a, b in zip(list(fc)[:-1], list(fc)[1:])))
    ck("FORS bound >= mean estimate at every q (high-probability bound is the conservative side)", all(v["log2_success_bound"] >= v["log2_p_mean_v2"] - 1e-9 for v in fc.values()), [(k_, round(v["log2_success_bound"], 2), round(v["log2_p_mean_v2"], 2)) for k_, v in fc.items()])
    ck("Chernoff helper sanity: mu=2^40, tail 2^-130 needs m > mu", chernoff_m(40.0, -130.0) > 2 ** 40)
    # reduction-term instantiation (CONDITIONAL; HK22 Lemma 3 as partially extracted)
    U = [0, 10, 20, 30, 40]
    R["reduction_sm_ud_thresholds_CONDITIONAL"] = {lab: {f"U=2^{u}": q_threshold_log2(128, 1, c, 0.5, 1 << u) for u in U} for lab, c in (("single term c=12", 12.0), ("x w=16 (HK22 Thm 3) c=192", 192.0), ("x (w-2)=14 (EasyCrypt) c=168", 168.0))}
    R["multi_user_illustrative_quadratic_HYPOTHETICAL"] = {f"U=2^{u}": q_threshold_log2(256, 2, 1.0, 0.5, 1 << u) for u in U}
    rs = R["reduction_sm_ud_thresholds_CONDITIONAL"]
    ck("SM-UD term (12q/2^128) at success 1/2: 2^123.415 queries (< 2^128) for U=1", abs(rs["single term c=12"]["U=2^0"] - (127 - math.log2(12))) < 1e-12, rs["single term c=12"]["U=2^0"])
    S1 = [Term("SIGNATURE", "unknown"), Term("COMMITMENT", "unknown"), Term("BINDING", "unknown"), Term("OTHER", "unknown")]
    R["composition_S1"] = compose(S1, 128.0, "quantum_queries"); ck("composition INCOMPLETE (all four terms unbounded at a common budget)", R["composition_S1"]["status"] == "INCOMPLETE")
    d = tempfile.mkdtemp(); r3 = subprocess.run([sys.executable, "-I", os.path.join(HERE, "bqs_qsec_models_v3.py"), os.path.join(d, "v3.json"), os.path.join(d, "v3.md"), os.path.join(evdir, "CP8D-B-MATHEMATICAL-RESULTS.json"), os.path.join(mdir, "MODEL-OUTPUT-V2.md")], capture_output=True, text=True)
    ck("historical v3 rerun 38/38, byte-identical JSON+markdown (v2, v1 re-verified inside)", r3.returncode == 0 and open(os.path.join(d, "v3.json"), "rb").read() == open(os.path.join(evdir, "CP8D-B-R1-MATHEMATICAL-RESULTS.json"), "rb").read() and open(os.path.join(d, "v3.md"), "rb").read() == open(os.path.join(mdir, "MODEL-OUTPUT-V3.md"), "rb").read(), r3.stdout.strip())
    R["summary"] = dict(passed=sum(c["ok"] for c in C), total=len(C))
    out = json.dumps(V3.jsafe(R), indent=1, allow_nan=False); json.loads(out); open(outj, "w").write(out)
    with open(outm, "w") as f:
        f.write("# CP8D-A-R1 model output v4 (generated; do not edit)\n\n## FORS conditional-history bound (all but 2^-128 of histories; idealized)\n\n| q | G (max occupancy bound) | log2 success bound | log2 mean (v2) | Grover log2 iterations from bound | dominant gamma | transcript bytes log2 | revealed-leaf bytes log2 |\n|---|---|---|---|---|---|---|---|\n")
        for l, v in fc.items(): f.write(f"| {l} | {v['max_occupancy_bound_G']} | {v['log2_success_bound']:.3f} | {v['log2_p_mean_v2']:.3f} | {v['grover_log2_iterations_from_bound']:.3f} | {v['dominant_gamma']} | {v['transcript_bytes_log2']:.2f} | {v['revealed_leaf_bytes_log2']:.2f} |\n")
        f.write("\n## Reduction SM-UD term instantiated (CONDITIONAL): log2 q at which the bound reaches 1/2\n\n| model | " + " | ".join(f"U=2^{u}" for u in U) + " |\n|---|---|---|---|---|---|\n")
        for lab, row in rs.items(): f.write(f"| {lab} | " + " | ".join(f"{row[f'U=2^{u}']:.3f}" for u in U) + " |\n")
        f.write("| illustrative alpha=2, n=256 (HYPOTHETICAL) | " + " | ".join(f"{R['multi_user_illustrative_quadratic_HYPOTHETICAL'][f'U=2^{u}']:.3f}" for u in U) + " |\n")
        f.write("\n## Checks\n\n" + "\n".join(f"- {'PASS' if c['ok'] else 'FAIL'} {c['name']}" for c in C) + "\n")
    print(json.dumps(R["summary"])); [print("FAIL", c["name"], c["detail"]) for c in C if not c["ok"]]
    for l, v in fc.items(): print(f"FORS q={l:5} G={v['max_occupancy_bound_G']:3} bound={v['log2_success_bound']:9.3f} mean={v['log2_p_mean_v2']:9.3f} iters={v['grover_log2_iterations_from_bound']:8.3f} dom_g={v['dominant_gamma']} m={v['dominant_gamma_count_bound']}")
    for lab, row in rs.items(): print("SM-UD", lab, [round(x, 3) for x in row.values()])
    return 0 if R["summary"]["passed"] == R["summary"]["total"] else 1
if __name__ == "__main__": sys.exit(main(*sys.argv[1:5]))
