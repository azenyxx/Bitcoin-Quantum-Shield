#!/usr/bin/env python3
"""BQS-001 CP8D-A-R3 models v6. (1) F-121: complete / outward-rounded export of the v5 certified Decimal intervals (v5 imported read-only;
v1-v5 and outputs unchanged). (2) A1 pre-disclosure numerics: idealized H320 opening search, conditional constant tolerance for a bound of
the ASSUMED form c*T*(q+1)^2/2^320 (theorem NOT retrieved), seed-entropy search thresholds (single target / common domain), and the
illustrative advantage budget. Usage: python3 -I bqs_qsec_models_v6.py <out.json> <out.md> <evidence-dir> <mathematics-dir>"""
import importlib.util, json, math, os, subprocess, sys, tempfile
from decimal import Decimal as D, Context, ROUND_FLOOR, ROUND_CEILING, InvalidOperation
HERE = os.path.dirname(os.path.abspath(__file__))
_sp = importlib.util.spec_from_file_location("bqs_v5", os.path.join(HERE, "bqs_qsec_models_v5.py")); V5 = importlib.util.module_from_spec(_sp); _sp.loader.exec_module(V5)
V4 = V5.V4; LP8 = math.log2(math.pi / 8)
class MalformedNumber(ValueError): pass
def export_interval(lo, hi, digits=30):
    """Full and outward-rounded serialization of a Decimal interval; rejects malformed values."""
    for v in (lo, hi):
        if not isinstance(v, D) or not v.is_finite(): raise MalformedNumber("non-finite or non-Decimal endpoint")
    if lo > hi: raise MalformedNumber("lower > upper")
    full_lo, full_hi = str(lo), str(hi)
    if D(full_lo) != lo or D(full_hi) != hi: raise MalformedNumber("round-trip failure")
    qz = D(1).scaleb(-digits)
    QC = Context(prec=400); out_lo, out_hi = lo.quantize(qz, rounding=ROUND_FLOOR, context=QC), hi.quantize(qz, rounding=ROUND_CEILING, context=QC)
    if not (out_lo <= lo and out_hi >= hi): raise MalformedNumber("outward rounding violated")
    return dict(lower_full=full_lo, upper_full=full_hi, lower_outward=str(out_lo), upper_outward=str(out_hi))
def iters(log2_space, beta=0.5): return math.log2(math.asin(math.sqrt(beta)) / 2) + log2_space / 2
def s_min(t, beta=0.5, target=128.0): return 2 * (target - math.log2(math.asin(math.sqrt(beta)) / 2)) + t
def main(outj, outm, evdir, mdir):
    R = {"version": "cp8d-a-r3-v6", "checks": []}; C = R["checks"]
    def ck(n, ok, d=""): C.append(dict(name=n, ok=bool(ok), detail=str(d)[:300]))
    v5j = json.load(open(os.path.join(evdir, "CP8D-A-R2-MATHEMATICAL-RESULTS.json")))
    R["F121_fors_intervals"] = {}; inward = []; rt_ok = True; pres_ok = True
    for lbl, q in (("1", 1), ("2^16", 1 << 16), ("2^24", 1 << 24), ("2^32", 1 << 32), ("2^48", 1 << 48), ("2^56", 1 << 56), ("2^60", 1 << 60), ("2^64", 1 << 64)):
        r = V5.fors_certified(q); ex = export_interval(r["log2_bound_lo"], r["log2_bound_hi"])
        old = v5j["fors_certified"][lbl]; tlo, thi = D(old["log2_success_bound_lower_enclosure"]), D(old["log2_success_bound_upper"])
        if tlo > r["log2_bound_lo"]: inward.append(lbl)
        if thi < r["log2_bound_hi"]: pres_ok = False
        if not ex["upper_full"].startswith(old["log2_success_bound_upper"].rstrip("0").rstrip(".")[:12]): pres_ok = False
        ex.update(v5_truncated_lower=old["log2_success_bound_lower_enclosure"], v5_truncated_upper=old["log2_success_bound_upper"], v5_lower_truncation_inward=tlo > r["log2_bound_lo"])
        R["F121_fors_intervals"][lbl] = ex
    ck("F-121 complete Decimal export round-trips exactly and lower <= upper for all 8 q", rt_ok)
    ck("F-121 v5 truncated UPPER strings are outward (>= full upper) and match the full value prefix: certified v5 upper bounds preserved", pres_ok)
    ck(f"F-121 v5 truncated LOWER strings that moved inward identified ({len(inward)}: {inward})", True, inward)
    R["F121_v5_lower_truncation_inward"] = inward
    bad = 0
    for args in ((D(1), D(0)), (D("NaN"), D(0)), (D(0), D("Infinity")), (1.0, D(2))):
        try: export_interval(*args)
        except (MalformedNumber, InvalidOperation): bad += 1
    ck("F-121 malformed intervals rejected (lo>hi, NaN, +inf, non-Decimal)", bad == 4)
    Ts = [0, 10, 20, 30, 40]
    R["A1_opening"] = {f"T=2^{t}": dict(nominal=(320 - t) / 2, grover_iterations_success_half=iters(320 - t), log2_c_max_beta_half=-1 + 320 - 2 * math.log2(2 ** 128 + 1) - t, log2_c_max_beta_eighth=-3 + 320 - 2 * math.log2(2 ** 128 + 1) - t) for t in Ts}
    ck("A1 opening T=1: 158.6515 iterations; c_max(1/2) = 2^63; T=2^40: c_max = 2^23", abs(R["A1_opening"]["T=2^0"]["grover_iterations_success_half"] - 158.6515) < 1e-4 and R["A1_opening"]["T=2^0"]["log2_c_max_beta_half"] == 63 and R["A1_opening"]["T=2^40"]["log2_c_max_beta_half"] == 23)
    S = [256, 259, 288, 320, 384, 512]
    R["seed_search_iterations_success_half"] = {f"s={s}": {f"T=2^{t}": iters(s - t) for t in Ts} for s in S}
    R["seed_min_entropy_required"] = {f"T=2^{t}": dict(success_half=s_min(t), success_eighth=s_min(t, 0.125)) for t in Ts}
    sm = R["seed_min_entropy_required"]
    ck("entropy: single target s_min(1/2) = 258.697; common domain T=2^40 -> 298.697; 256-bit master at T=2^40 -> 106.65 iterations", abs(sm["T=2^0"]["success_half"] - 258.697) < 1e-3 and abs(sm["T=2^40"]["success_half"] - 298.697) < 1e-3 and abs(R["seed_search_iterations_success_half"]["s=256"]["T=2^40"] - 106.6515) < 1e-3)
    T4 = V4.V3.Term
    R["A1_budget_status"] = V4.compose([T4("OPENING", "unknown"), T4("KEY", "unknown"), T4("LEAKAGE", "unknown"), T4("OTHER", "unknown")], 128.0, "quantum_queries", ("OPENING", "KEY", "LEAKAGE", "OTHER"))
    hyp = V4.compose([T4(x, "advantage", -3.0, 128.0, "quantum_queries") for x in ("OPENING", "KEY", "LEAKAGE", "OTHER")], 128.0, "quantum_queries", ("OPENING", "KEY", "LEAKAGE", "OTHER"))
    R["A1_budget_illustrative_all_one_eighth"] = hyp
    ck("A1 budget: all terms unknown -> INCOMPLETE; illustrative 4 x 2^-3 sums to exactly 2^-1 (boundary, not below)", R["A1_budget_status"]["status"] == "INCOMPLETE" and abs(hyp["log2_adv_total"] + 1) < 1e-12)
    d = tempfile.mkdtemp(); r5 = subprocess.run([sys.executable, "-I", os.path.join(HERE, "bqs_qsec_models_v5.py"), os.path.join(d, "v5.json"), os.path.join(d, "v5.md"), evdir, mdir], capture_output=True, text=True)
    ck("historical v5 rerun 19/19 byte-identical JSON+markdown (v4..v1 re-verified inside)", r5.returncode == 0 and open(os.path.join(d, "v5.json"), "rb").read() == open(os.path.join(evdir, "CP8D-A-R2-MATHEMATICAL-RESULTS.json"), "rb").read() and open(os.path.join(d, "v5.md"), "rb").read() == open(os.path.join(mdir, "MODEL-OUTPUT-V5.md"), "rb").read(), r5.stdout.strip()[:40])
    R["summary"] = dict(passed=sum(c["ok"] for c in C), total=len(C))
    out = json.dumps(V4.V3.jsafe(R), indent=1, allow_nan=False); json.loads(out); open(outj, "w").write(out)
    with open(outm, "w") as f:
        f.write("# CP8D-A-R3 model output v6 (generated; do not edit)\n\n## A1 opening search (idealized) and constant tolerance for the ASSUMED bound c*T*(q+1)^2/2^320 at q = 2^128\n\n| T | nominal | Grover iterations (success 1/2) | log2 c_max (Adv <= 1/2) | log2 c_max (Adv <= 1/8) |\n|---|---|---|---|---|\n")
        for k_, v in R["A1_opening"].items(): f.write(f"| {k_} | {v['nominal']:.1f} | {v['grover_iterations_success_half']:.4f} | {v['log2_c_max_beta_half']:.3f} | {v['log2_c_max_beta_eighth']:.3f} |\n")
        f.write("\n## Seed search: log2 Grover iterations at success 1/2 (common-domain multi-target where T > 1)\n\n| s | " + " | ".join(f"T=2^{t}" for t in Ts) + " |\n|---|---|---|---|---|---|\n")
        for k_, row in R["seed_search_iterations_success_half"].items(): f.write(f"| {k_} | " + " | ".join(f"{x:.3f}" for x in row.values()) + " |\n")
        f.write("\n## Minimum seed min-entropy for >= 128 iterations\n\n| T | success 1/2 | success 1/8 |\n|---|---|---|\n")
        for k_, v in sm.items(): f.write(f"| {k_} | {v['success_half']:.3f} | {v['success_eighth']:.3f} |\n")
        f.write("\n## F-121 complete intervals (log2 FORS covering bound)\n\n| q | lower (outward) | upper (outward) | v5 lower truncation inward |\n|---|---|---|---|\n")
        for k_, v in R["F121_fors_intervals"].items(): f.write(f"| {k_} | {v['lower_outward']} | {v['upper_outward']} | {v['v5_lower_truncation_inward']} |\n")
        f.write("\n## Checks\n\n" + "\n".join(f"- {'PASS' if c['ok'] else 'FAIL'} {c['name']}" for c in C) + "\n")
    print(json.dumps(R["summary"])); [print("FAIL", c["name"], c["detail"]) for c in C if not c["ok"]]
    print("inward:", inward, "| s_min:", {k_: (round(v["success_half"], 3), round(v["success_eighth"], 3)) for k_, v in sm.items()})
    print("seed iters s=256/259/288:", {s: [round(x, 2) for x in R["seed_search_iterations_success_half"][f"s={s}"].values()] for s in (256, 259, 288, 320)})
    print("2^64 interval:", R["F121_fors_intervals"]["2^64"]["lower_outward"], R["F121_fors_intervals"]["2^64"]["upper_outward"])
    return 0 if R["summary"]["passed"] == R["summary"]["total"] else 1
if __name__ == "__main__": sys.exit(main(*sys.argv[1:5]))
