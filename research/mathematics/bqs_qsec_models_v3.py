#!/usr/bin/env python3
"""BQS-001 CP8D-B-R1 mathematical models v3. Historical v1/v2 and their generated outputs are NOT modified (v2 is imported read-only).
F-100/F-101 input validation; F-102 Grover boundary semantics; F-103 FORS classification; strict JSON (no NaN/Infinity).
Usage: python3 -I bqs_qsec_models_v3.py <out.json> <out.md> <cp8d-b-results.json> <MODEL-OUTPUT-V2.md>"""
import importlib.util, json, math, os, subprocess, sys, tempfile
from fractions import Fraction
HERE = os.path.dirname(os.path.abspath(__file__))
_sp = importlib.util.spec_from_file_location("bqs_v2", os.path.join(HERE, "bqs_qsec_models_v2.py")); V2 = importlib.util.module_from_spec(_sp); _sp.loader.exec_module(V2)
Term, REQUIRED, l2sum, NEG = V2.Term, V2.REQUIRED, V2.l2sum, -math.inf
class InvalidInput(ValueError): pass
def num(x, name, allow_neg_inf=False):
    if isinstance(x, bool) or not isinstance(x, (int, float)): raise InvalidInput(f"{name}: not a real number")
    x = float(x)
    if math.isnan(x): raise InvalidInput(f"{name}: NaN")
    if x == math.inf: raise InvalidInput(f"{name}: +inf")
    if x == NEG and not allow_neg_inf: raise InvalidInput(f"{name}: -inf not supported here")
    return x
def prob(x, name):
    x = num(x, name)
    if not 0.0 < x <= 1.0: raise InvalidInput(f"{name}: outside (0, 1]")
    return x
# ---------------- F-102 Grover with explicit semantics
ASYMPTOTIC_ABOVE_LOG2_INV_P = 60; K_SEARCH_BOUND = 1 << 20
PERIODIC = {1.0: Fraction(1, 2), 0.75: Fraction(1, 3), 0.5: Fraction(1, 4), 0.25: Fraction(1, 6)}  # p -> theta/pi, exact (sin^2(pi r) = p)
def grover_exact(p, success, bound=K_SEARCH_BOUND):
    """Standard Grover (no modified amplitude amplification), success after k iterations = sin^2((2k+1)theta), theta = asin(sqrt p).
    Domain p, success in (0, 1]. Returns EXACT_VERIFIED (smallest k, achieved probability re-evaluated, float64), UNREACHABLE_PROVEN
    (theta/pi rational with known period: sup over all k < success), or NOT_FOUND_WITHIN_BOUNDS (bounded search inconclusive)."""
    p, s = prob(p, "p"), prob(success, "success")
    if isinstance(bound, bool) or not isinstance(bound, int) or bound < 0: raise InvalidInput("bound: non-negative integer required")
    ach = lambda k: math.sin((2 * k + 1) * th) ** 2
    if p >= s: return dict(status="EXACT_VERIFIED", k=0, achieved=p, log2_k=None, note="initial success already meets threshold; zero iterations")
    th, a = math.asin(math.sqrt(p)), math.asin(math.sqrt(s))
    if p in PERIODIC:
        per = PERIODIC[p].denominator; sup = max(ach(k) for k in range(per))
        if sup < s - 1e-12: return dict(status="UNREACHABLE_PROVEN", k=None, achieved=None, log2_k=None, sup_success=sup, note=f"theta = pi*{PERIODIC[p]}: success values periodic in k (period {per}); sup < threshold")
    k0 = max(1, math.ceil((a / th - 1) / 2))  # every k < k0 has (2k+1)theta < asin(sqrt s) <= pi/2, hence success < s
    for k in range(k0, k0 + bound + 1):
        v = ach(k)
        if v >= s: return dict(status="EXACT_VERIFIED", k=k, achieved=v, log2_k=math.log2(k), note="smallest k: k < k0 excluded analytically, k0..k-1 evaluated below threshold")
    return dict(status="NOT_FOUND_WITHIN_BOUNDS", k=None, achieved=None, log2_k=None, searched=[k0, k0 + bound], note="inconclusive; no claim of unreachability")
def grover_iterations(log2_inv_p, success):
    l, s = num(log2_inv_p, "log2_inv_p"), prob(success, "success")
    if l < 0: raise InvalidInput("log2_inv_p: negative (p > 1)")
    if l <= ASYMPTOTIC_ABOVE_LOG2_INV_P: return grover_exact(2.0 ** -l, s)
    return dict(status="ASYMPTOTIC_UNVERIFIED", k=None, achieved=None, log2_k=math.log2(math.asin(math.sqrt(s)) / 2) + l / 2,
                note="p < 2^-60: k ~ asin(sqrt s)/(2 theta), relative error O(sqrt p); achieved probability not evaluated")
def search_units(l, success=0.5):
    g = grover_iterations(l, success); lk = g["log2_k"]
    return dict(nominal_exponent=l / 2, grover=g, phase_oracle_invocations_log2=lk, forward_evaluations_log2=None if lk is None else lk + 1.0)
# ---------------- multi-user (illustrative, HYPOTHETICAL)
def q_threshold_log2(n, alpha, c=1.0, success=0.5, U=1):
    n, alpha, c, s = num(n, "n"), num(alpha, "alpha"), num(c, "c"), prob(success, "success")
    if n <= 0: raise InvalidInput("n: must be > 0")
    if alpha <= 0: raise InvalidInput("alpha: must be > 0")
    if c <= 0: raise InvalidInput("c: must be > 0")
    if isinstance(U, bool) or not isinstance(U, int) or U < 1: raise InvalidInput("U: positive integer required")
    return (n + math.log2(s) - math.log2(c) - math.log2(U)) / alpha
# ---------------- typed composition with validation
def compose(terms, budget_log2, budget_unit, required=REQUIRED):
    E = lambda r: dict(status="ERROR", reason=r, log2_adv_total=None)
    try: b = num(budget_log2, "budget_log2")
    except InvalidInput as e: return E(f"INVALID_BUDGET: {e}")
    if not isinstance(budget_unit, str) or not budget_unit.strip(): return E("INVALID_UNIT")
    names, vals = set(), []
    for t in terms:
        if not isinstance(t, Term) or not isinstance(t.name, str) or not t.name.strip(): return E("INVALID_TERM_NAME")
        if t.name in names: return E(f"DUPLICATE_TERM: {t.name}")
        names.add(t.name)
        if t.kind == "attack_cost": return E(f"INCOMPATIBLE_METRIC: {t.name}")
        if t.kind == "unknown":
            if t.log2_adv is not None or t.budget_log2 is not None: return E(f"AMBIGUOUS_TERM: unknown term {t.name} carries a value")
            continue
        if t.kind != "advantage": return E(f"UNKNOWN_KIND: {t.name}")
        if t.budget_unit != budget_unit: return E(f"INCOMPATIBLE_UNIT: {t.name}")
        try: tb = num(t.budget_log2, f"{t.name}.budget_log2")
        except InvalidInput as e: return E(f"INVALID_BUDGET: {e}")
        if tb != b: return E(f"INCONSISTENT_BUDGET: {t.name}")
        try: la = num(t.log2_adv, f"{t.name}.log2_adv", allow_neg_inf=True)
        except InvalidInput as e: return E(f"INVALID_PROBABILITY: {e}")
        if la > 0: return E(f"INVALID_PROBABILITY: {t.name} log2_adv > 0")
        vals.append(la)
    missing = [r for r in required if r not in names]; unknown = sorted(t.name for t in terms if t.kind == "unknown")
    if missing or unknown: return dict(status="INCOMPLETE", missing=missing, unknown=unknown, log2_adv_total=None)
    tot = min(0.0, l2sum(vals))
    if tot == NEG: return dict(status="COMPLETE", log2_adv_total=None, zero_probability=True, budget_log2=b, budget_unit=budget_unit)
    return dict(status="COMPLETE", log2_adv_total=tot, zero_probability=False, budget_log2=b, budget_unit=budget_unit)
def jsafe(o):
    if isinstance(o, float):
        if math.isnan(o) or o == math.inf: raise ValueError("non-finite value in output")
        return None if o == NEG else o
    if isinstance(o, dict): return {k: jsafe(v) for k, v in o.items()}
    if isinstance(o, (list, tuple)): return [jsafe(v) for v in o]
    return o
FORS_CLASS = "IDEALIZED HEURISTIC ESTIMATE - NOT A QUALIFIED ATTACK, NOT A SECURITY GUARANTEE"
FORS_TYPICAL = ("EXPECTED-OCCUPANCY HEURISTIC: sums gamma-classes whose EXPECTED instance count is >= 1. This is an expectation statement, "
                "NOT a concentration bound on the success probability conditioned on a fixed signing history (formal bound: CP8D-A-R1)")
FORS_TRUNC = ["gamma (signatures landing in one FORS instance) truncated at 400; omitted terms are not bounded in this model",
              "instance and FORS-index selection modelled as independent uniform (random-oracle idealization)",
              "transcript acquisition (q honest signatures under one key) and quantum-accessible membership over ~q*k revealed leaves are NOT costed"]
def main(outj, outm, v2json, v2md):
    R = {"version": "cp8d-b-r1-v3", "checks": []}; C = R["checks"]
    def ck(n, ok, d=""): C.append(dict(name=n, ok=bool(ok), detail=str(d)))
    def raises(f):
        try: f(); return False
        except InvalidInput: return True
    T = lambda n, la=-50.0, b=64.0, u="q", k="advantage": Term(n, k, la, b, u)
    full = lambda **o: [T(x, **o.get(x, {})) for x in REQUIRED]
    nan, inf = float("nan"), math.inf
    # F-100 / F-101
    ck("F-100 NaN log2_adv rejected (was COMPLETE in v2)", compose([T("SIGNATURE", nan)] + full()[1:], 64.0, "q")["reason"].startswith("INVALID_PROBABILITY") and V2.compose([T("SIGNATURE", nan)] + full()[1:], 64.0, "q")["status"] == "COMPLETE")
    ck("F-101 NaN term budget rejected (was COMPLETE in v2)", compose([T("SIGNATURE", b=nan)] + full()[1:], 64.0, "q")["reason"].startswith("INVALID_BUDGET"))
    ck("F-101 NaN global budget rejected", compose(full(), nan, "q")["status"] == "ERROR")
    ck("+inf log2_adv rejected", compose([T("SIGNATURE", inf)] + full()[1:], 64.0, "q")["status"] == "ERROR")
    ck("+inf / -inf budgets rejected", all(compose(full(), x, "q")["status"] == "ERROR" for x in (inf, -inf)) and compose([T("OTHER", b=inf)] + full()[:3], 64.0, "q")["status"] == "ERROR")
    ck("non-numeric and boolean values rejected", compose([T("SIGNATURE", "x")] + full()[1:], 64.0, "q")["status"] == "ERROR" and compose([T("SIGNATURE", True)] + full()[1:], 64.0, "q")["status"] == "ERROR")
    r = compose([T("SIGNATURE", -inf)] + full()[1:], 64.0, "q")
    ck("-inf accepted as exact zero probability (other terms still summed)", r["status"] == "COMPLETE" and abs(r["log2_adv_total"] - (-50 + math.log2(3))) < 1e-12, r)
    r = compose([T(x, -inf) for x in REQUIRED], 64.0, "q"); ck("all-zero composition: COMPLETE, zero_probability, total null", r["status"] == "COMPLETE" and r["zero_probability"] and r["log2_adv_total"] is None)
    ck("duplicate term name rejected", compose(full() + [T("SIGNATURE")], 64.0, "q")["reason"].startswith("DUPLICATE_TERM"))
    ck("empty term name rejected", compose(full() + [T(" ")], 64.0, "q")["reason"] == "INVALID_TERM_NAME")
    ck("unknown term carrying a value rejected (ambiguous)", compose([Term("SIGNATURE", "unknown", -3.0)] + full()[1:], 64.0, "q")["reason"].startswith("AMBIGUOUS"))
    ck("v2 behaviour kept: 2^-10 + 2^-10 = 2^-9", abs(compose(full(SIGNATURE={"la": -10.0}, COMMITMENT={"la": -10.0}, BINDING={"la": -200.0}, OTHER={"la": -200.0}), 64.0, "q")["log2_adv_total"] + 9) < 1e-9)
    ck("v2 behaviour kept: missing SIGNATURE / OTHER -> INCOMPLETE", compose(full()[1:], 64.0, "q")["status"] == "INCOMPLETE" and compose(full()[:3], 64.0, "q")["status"] == "INCOMPLETE")
    ck("v2 behaviour kept: unit / metric / budget / >0 errors", compose([T("BINDING", u="ops")] + full()[:2] + full()[3:], 64.0, "q")["reason"].startswith("INCOMPATIBLE_UNIT") and compose([Term("SIGNATURE", "attack_cost", 128.0)] + full()[1:], 64.0, "q")["status"] == "ERROR"
       and compose([T("OTHER", b=65.0)] + full()[:3], 64.0, "q")["reason"].startswith("INCONSISTENT_BUDGET") and compose([T("OTHER", 0.5)] + full()[:3], 64.0, "q")["status"] == "ERROR")
    S1 = [Term("SIGNATURE", "unknown"), Term("COMMITMENT", "advantage", -100.0, 128.0, "quantum_queries"), Term("BINDING", "advantage", -200.0, 128.0, "quantum_queries"), Term("OTHER", "unknown")]
    R["composition_S1"] = compose(S1, 128.0, "quantum_queries"); ck("S1 INCOMPLETE, no numeric guarantee", R["composition_S1"]["status"] == "INCOMPLETE" and R["composition_S1"]["log2_adv_total"] is None)
    # F-102
    g = grover_exact(1.0, 0.5); ck("F-102 p=1, success 1/2 -> k=0 (EXACT_VERIFIED)", g["status"] == "EXACT_VERIFIED" and g["k"] == 0, g)
    g = grover_exact(0.5, 0.99); ck("F-102 p=1/2, success 0.99 -> UNREACHABLE_PROVEN (sup 1/2)", g["status"] == "UNREACHABLE_PROVEN" and abs(g["sup_success"] - 0.5) < 1e-12, g)
    ck("F-102 p=1/2, success 1/2 -> k=0", grover_exact(0.5, 0.5)["k"] == 0)
    g = grover_exact(0.25, 0.9); ck("F-102 p=1/4, success 0.9 -> k=1, achieved 1", g["k"] == 1 and g["achieved"] >= 0.9, g)
    g = grover_exact(0.3, 0.99, bound=1); ck("F-102 bounded search inconclusive -> NOT_FOUND_WITHIN_BOUNDS", g["status"] == "NOT_FOUND_WITHIN_BOUNDS", g)
    g = grover_exact(0.3, 0.99); R["grover_example_p0.3_s0.99"] = g; ck("F-102 p=0.3, success 0.99 resolved by bounded search with verified probability", g["status"] == "EXACT_VERIFIED" and g["achieved"] >= 0.99, g)
    bad = []
    for i in range(1, 31):
        for s in (0.1, 0.5, 0.9, 0.99):
            g = grover_exact(2.0 ** -i, s); th = math.asin(math.sqrt(2.0 ** -i))
            if g["status"] == "EXACT_VERIFIED" and not (g["achieved"] >= s and (g["k"] == 0 or math.sin((2 * g["k"] - 1) * th) ** 2 < s)): bad.append((i, s))
            if g["status"] != "EXACT_VERIFIED" and not (g["status"] == "UNREACHABLE_PROVEN" and 2.0 ** -i in PERIODIC and g["sup_success"] < s): bad.append((i, s, g["status"]))
    ck("F-102 sweep p=2^-1..2^-30 x success {0.1,0.5,0.9,0.99}: every result EXACT_VERIFIED (achieved >= s, k minimal) or UNREACHABLE_PROVEN with sup < s (p=1/2 only)", not bad, bad[:5])
    ck("F-102 invalid p rejected (0, -0.1, 1.5, NaN, inf, bool)", all(raises(lambda x=x: grover_exact(x, 0.5)) for x in (0, -0.1, 1.5, nan, inf, True)))
    ck("F-102 invalid success rejected (0, 1.5, NaN, -inf)", all(raises(lambda x=x: grover_exact(0.1, x)) for x in (0, 1.5, nan, -inf)))
    ck("F-102 negative / NaN log2_inv_p rejected", raises(lambda: grover_iterations(-1, 0.5)) and raises(lambda: grover_iterations(nan, 0.5)))
    g = grover_iterations(40, 0.5); ck("F-102 p=2^-40 exact and verified, close to asymptotic", g["status"] == "EXACT_VERIFIED" and abs(g["log2_k"] - (math.log2(math.pi / 8) + 20)) < 1e-3, g["log2_k"])
    ck("F-102 p<2^-60 labelled ASYMPTOTIC_UNVERIFIED", grover_iterations(61, 0.5)["status"] == "ASYMPTOTIC_UNVERIFIED")
    Ts = [0, 10, 20, 30, 40]; h = [search_units(320 - t)["grover"]["log2_k"] for t in Ts]
    R["h320_success_half_log2_iterations"] = {f"T=2^{t}": v for t, v in zip(Ts, h)}
    ck("H320 success-1/2 = 158.6515/153.6515/148.6515/143.6515/138.6515", all(abs(x - e) < 1e-4 for x, e in zip(h, [158.6515, 153.6515, 148.6515, 143.6515, 138.6515])), [round(x, 4) for x in h])
    ck("H320 values bit-identical to v2", h == [V2.search_units(320 - t)["grover_iterations"] for t in Ts])
    R["commitment_units"] = {str(n): {f"T=2^{t}": search_units(n - t) for t in Ts} for n in (256, 288, 320, 384, 512)}
    # multi-user
    mu = {f"alpha={al}": {f"U=2^{u}": q_threshold_log2(256, al, 1.0, 0.5, 1 << u) for u in (0, 10, 20, 30, 40)} for al in (1, 2)}
    R["multi_user_illustrative_HYPOTHETICAL"] = mu
    ck("multi-user valid inputs reproduce v2 table", all(mu[f"alpha={al}"][f"U=2^{u}"] == V2.q_threshold_log2(256, al, 0.0, 0.5, u) for al in (1, 2) for u in (0, 10, 20, 30, 40)))
    ck("invalid U rejected (0, -1, 1.5, True, 2.0)", all(raises(lambda x=x: q_threshold_log2(256, 1, 1.0, 0.5, x)) for x in (0, -1, 1.5, True, 2.0)))
    ck("invalid alpha rejected (0, -1, NaN, inf)", all(raises(lambda x=x: q_threshold_log2(256, x)) for x in (0, -1, nan, inf)))
    ck("invalid c rejected (0, -1, NaN, inf)", all(raises(lambda x=x: q_threshold_log2(256, 1, x)) for x in (0, -1, nan, inf)))
    ck("invalid success / n rejected", all(raises(lambda x=x: q_threshold_log2(256, 1, 1.0, x)) for x in (0, 1.5, nan)) and all(raises(lambda x=x: q_threshold_log2(x, 1)) for x in (0, -5, nan)))
    # F-103
    R["fors"] = {}
    for lbl, q in (("2^16", 1 << 16), ("2^32", 1 << 32), ("2^60", 1 << 60), ("2^64", 1 << 64)):
        f = V2.fors(q); f.update(classification=FORS_CLASS, typical_history_method=FORS_TYPICAL, model_assumptions=FORS_TRUNC); R["fors"][lbl] = f
    ck("F-103 FORS reclassified: heuristic, not concentration, not a qualified attack", "NOT a concentration bound" in R["fors"]["2^64"]["typical_history_method"] and "NOT A QUALIFIED ATTACK" in R["fors"]["2^64"]["classification"])
    ck("F-103 FORS numbers unchanged from v2 (2^64 mean -256.008)", abs(R["fors"]["2^64"]["log2_p_mean"] + 256.008) < 1e-3)
    # JSON + historical preservation
    try: json.dumps(jsafe({"x": nan})); nj = False
    except ValueError: nj = True
    ck("strict JSON: NaN/+inf refused by serializer guard", nj)
    d = tempfile.mkdtemp(); v2r = subprocess.run([sys.executable, "-I", os.path.join(HERE, "bqs_qsec_models_v2.py"), os.path.join(d, "v2.json"), os.path.join(d, "v2.md"), os.path.join(os.path.dirname(v2json), "CP8D-A-MATHEMATICAL-RESULTS.json")], capture_output=True, text=True)
    ck("historical v2 rerun: 19/19 and byte-identical JSON and markdown (v1 also re-verified inside v2)", v2r.returncode == 0 and open(os.path.join(d, "v2.json"), "rb").read() == open(v2json, "rb").read() and open(os.path.join(d, "v2.md"), "rb").read() == open(v2md, "rb").read(), v2r.stdout.strip())
    R["summary"] = dict(passed=sum(c["ok"] for c in C), total=len(C))
    out = json.dumps(jsafe(R), indent=1, allow_nan=False); json.loads(out); open(outj, "w").write(out)
    with open(outm, "w") as f:
        f.write("# CP8D-B-R1 model output v3 (generated; do not edit)\n\n## H320 Grover iterations, success 1/2 (ASYMPTOTIC_UNVERIFIED regime, p < 2^-60)\n\n| T | log2 iterations |\n|---|---|\n")
        for t in Ts: f.write(f"| 2^{t} | {R['h320_success_half_log2_iterations'][f'T=2^{t}']:.4f} |\n")
        f.write("\n## Grover boundary semantics (F-102)\n\nStatuses: EXACT_VERIFIED (smallest k, achieved probability re-evaluated in float64), UNREACHABLE_PROVEN (theta/pi rational, periodic), NOT_FOUND_WITHIN_BOUNDS (bounded search, inconclusive), ASYMPTOTIC_UNVERIFIED (p < 2^-60).\n\n")
        f.write(f"- p=1, s=1/2: k=0. p=1/2, s=0.99: UNREACHABLE_PROVEN. p=1/4, s=0.9: k=1. p=0.3, s=0.99: {R['grover_example_p0.3_s0.99']['status']} k={R['grover_example_p0.3_s0.99']['k']}.\n")
        f.write("\n## FORS (F-103)\n\n" + FORS_CLASS + ".\n\n" + FORS_TYPICAL + ".\n\nAssumptions:\n" + "".join(f"- {a}\n" for a in FORS_TRUNC))
        f.write("\n## Checks\n\n" + "\n".join(f"- {'PASS' if c['ok'] else 'FAIL'} {c['name']}" for c in C) + "\n")
    print(json.dumps(R["summary"])); [print("FAIL", c["name"], c["detail"][:200]) for c in C if not c["ok"]]
    return 0 if R["summary"]["passed"] == R["summary"]["total"] else 1
if __name__ == "__main__": sys.exit(main(*sys.argv[1:5]))
