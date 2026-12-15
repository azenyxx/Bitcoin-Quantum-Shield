#!/usr/bin/env python3
"""BQS-001 CP8D-B mathematical models v2 (typed units). Historical v1 (bqs_qsec_models.py) and its outputs are NOT modified.
F-89 oracle units; F-90 FORS refinement; F-91/F-92 illustrative multi-user model (HYPOTHETICAL); F-93/F-94 typed composition.
Usage: python3 -I bqs_qsec_models_v2.py <out.json> <out.md> <cp8d-a-results.json>"""
import hashlib, json, math, os, subprocess, sys, tempfile
from dataclasses import dataclass
from typing import Optional
L2E = 1 / math.log(2); NEG = -math.inf
def l2add(a, b):
    if a == NEG: return b
    if b == NEG: return a
    m = max(a, b); return m + math.log2(1 + 2.0 ** (min(a, b) - m))
def l2sum(xs):
    acc = NEG
    for x in xs: acc = l2add(acc, x)
    return acc
# ---------------- F-89 oracle units
def grover_iterations_log2(log2_inv_p: float, success: float) -> float:
    """log2 of Grover iterations k reaching success probability >= `success` for a search with per-candidate probability p.
    Exact (k = ceil((asin(sqrt(s))/theta - 1)/2), theta = asin(sqrt(p))) when p >= 2^-60; otherwise the asymptotic form
    log2(asin(sqrt(s))/2) + log2(1/p)/2 (relative error O(p))."""
    if log2_inv_p <= 60:
        th = math.asin(math.sqrt(2.0 ** -log2_inv_p)); k = max(1, math.ceil((math.asin(math.sqrt(success)) / th - 1) / 2)); return math.log2(k)
    return math.log2(math.asin(math.sqrt(success)) / 2) + log2_inv_p / 2
def search_units(log2_inv_p: float, success: float = 0.5) -> dict:
    it = grover_iterations_log2(log2_inv_p, success)
    return dict(nominal_exponent=log2_inv_p / 2, grover_iterations=it, phase_oracle_invocations=it,
                forward_evaluations_compute_uncompute=it + 1.0, note="forward evaluations assume a phase oracle = compute f, compare, uncompute f; gates/depth/memory NOT ESTABLISHED")
# ---------------- F-90 FORS refinement
def lbin(q, g, h):  # log2 Binomial(q, 2^-h)[g] (exact falling factorial in log2)
    return sum(math.log2(q - i) for i in range(g)) - math.lgamma(g + 1) * L2E - g * h + (q - g) * math.log1p(-2.0 ** -h) * L2E
def cov(g, a, k): return k * math.log2(-math.expm1(g * math.log1p(-2.0 ** -a)))
def fors(q, h=64, a=14, k=22, gmax=400):
    mean_terms, typ_terms, tail_terms = [], [], []
    for g in range(1, min(q, gmax) + 1):
        lb = lbin(q, g, h); t = lb + cov(g, a, k); en = h + lb  # log2 E[#instances with g signatures]
        mean_terms.append(t); (typ_terms if en >= 0 else tail_terms).append(t)
    mean, typ, tail = l2sum(mean_terms), l2sum(typ_terms), l2sum(tail_terms)
    return dict(log2_p_mean=mean, log2_p_typical_history=typ, tail_fraction_log2=(tail - mean) if tail != NEG else None,
                units_mean=search_units(-mean), units_typical=search_units(-typ) if typ != NEG else None,
                transcript_signatures_log2=math.log2(q), revealed_leaf_records_log2=math.log2(q * k), qram_required="membership over ~q*k revealed FORS leaves (quantum-accessible), cost NOT ESTABLISHED",
                classification="IDEALIZED ESTIMATE - NOT A QUALIFIED BQS ATTACK")
# ---------------- F-91/F-92 illustrative multi-user (HYPOTHETICAL)
def q_threshold_log2(n, alpha, log2_c=0.0, success=0.5, log2_u=0.0):
    """Illustrative Adv(q) <= c * U * q^alpha / 2^n; queries needed for Adv >= success: log2 q = (n + log2 success - log2 c - log2 U)/alpha."""
    return (n + math.log2(success) - log2_c - log2_u) / alpha
# ---------------- F-93/F-94 typed composition
@dataclass(frozen=True)
class Term:
    name: str; kind: str            # 'advantage' | 'attack_cost' | 'unknown'
    log2_adv: Optional[float] = None; budget_log2: Optional[float] = None; budget_unit: Optional[str] = None
REQUIRED = ("SIGNATURE", "COMMITMENT", "BINDING", "OTHER")
def compose(terms, budget_log2: float, budget_unit: str, required=REQUIRED):
    names = [t.name for t in terms]
    for t in terms:
        if t.kind == "attack_cost": return dict(status="ERROR", reason=f"INCOMPATIBLE_METRIC: {t.name} is an attack-cost exponent, not an advantage")
        if t.kind not in ("advantage", "unknown"): return dict(status="ERROR", reason=f"UNKNOWN_KIND: {t.name}")
        if t.kind == "advantage":
            if t.budget_unit != budget_unit: return dict(status="ERROR", reason=f"INCOMPATIBLE_UNIT: {t.name} ({t.budget_unit} vs {budget_unit})")
            if t.budget_log2 is None or abs(t.budget_log2 - budget_log2) > 1e-12: return dict(status="ERROR", reason=f"INCONSISTENT_BUDGET: {t.name}")
            if t.log2_adv is None or t.log2_adv > 0: return dict(status="ERROR", reason=f"INVALID_PROBABILITY: {t.name}")
    missing = [r for r in required if r not in names]; unknown = [t.name for t in terms if t.kind == "unknown"]
    if missing or unknown: return dict(status="INCOMPLETE", missing=missing, unknown=unknown, log2_adv_total=None)
    tot = min(0.0, l2sum([t.log2_adv for t in terms]))
    return dict(status="COMPLETE", log2_adv_total=tot, budget_log2=budget_log2, budget_unit=budget_unit, meaning=f"Adv <= 2^{tot:.4f} at 2^{budget_log2} {budget_unit} (union bound)")
def main(outj, outm, hist_json):
    R = {"version": "cp8d-b-v2", "checks": []}; C = R["checks"]
    def ck(n, ok, d=""): C.append(dict(name=n, ok=bool(ok), detail=str(d)))
    ns, Ts = [256, 288, 320, 384, 512], [0, 10, 20, 30, 40]
    R["commitment_units"] = {str(n): {f"T=2^{t}": search_units(n - t) for t in Ts} for n in ns}
    R["sha512_second_preimage"] = search_units(512); R["n256_preimage"] = search_units(256)
    R["fors"] = {lbl: fors(q) for lbl, q in [("2^16", 1 << 16), ("2^32", 1 << 32), ("2^60", 1 << 60), ("2^64", 1 << 64)]}
    R["multi_user_illustrative_HYPOTHETICAL"] = {f"alpha={al}": {f"U=2^{u}": q_threshold_log2(256, al, 0.0, 0.5, u) for u in [0, 10, 20, 30, 40]} for al in (1, 2)}
    S1 = [Term("SIGNATURE", "unknown"), Term("COMMITMENT", "advantage", -100.0, 128.0, "quantum_queries"), Term("BINDING", "advantage", -200.0, 128.0, "quantum_queries"), Term("OTHER", "unknown")]
    R["composition_S1"] = compose(S1, 128.0, "quantum_queries")
    lp8 = math.log2(math.pi / 8)
    ck("F-89 log2(pi/8) = -1.3485038705", abs(lp8 + 1.3485038705) < 1e-10, lp8)
    h320 = [R["commitment_units"]["320"][f"T=2^{t}"]["grover_iterations"] for t in Ts]
    ck("H320 success-1/2 iterations 158.6515/153.6515/148.6515/143.6515/138.6515", all(abs(x - e) < 1e-4 for x, e in zip(h320, [158.6515, 153.6515, 148.6515, 143.6515, 138.6515])), [round(x, 4) for x in h320])
    ck("historical nominal H320 table retained (160..140)", [R["commitment_units"]["320"][f"T=2^{t}"]["nominal_exponent"] for t in Ts] == [160, 155, 150, 145, 140])
    ck("units distinct: forward evaluations = iterations + 1 (compute+uncompute)", R["n256_preimage"]["forward_evaluations_compute_uncompute"] - R["n256_preimage"]["grover_iterations"] == 1.0)
    ck("exact vs asymptotic Grover agree at the switch (2^-60)", abs(grover_iterations_log2(60, 0.5) - (lp8 + 30)) < 1e-6, grover_iterations_log2(60, 0.5))
    f64 = R["fors"]["2^64"]; ck("FORS mean reproduces CP8D-A v1 (log2 p = -256.01)", abs(f64["log2_p_mean"] + 256.01) < 0.01, f64["log2_p_mean"])
    ck("FORS typical-history estimate <= mean", f64["log2_p_typical_history"] <= f64["log2_p_mean"] + 1e-12, f64["log2_p_typical_history"])
    ck("FORS classified as idealized estimate, not a qualified attack", f64["classification"].startswith("IDEALIZED"))
    a1, a2 = R["multi_user_illustrative_HYPOTHETICAL"]["alpha=1"], R["multi_user_illustrative_HYPOTHETICAL"]["alpha=2"]
    ck("F-91: exponent loss = log2U/alpha (alpha=2 loses 20 bits at U=2^40, not 40)", abs((a2["U=2^0"] - a2["U=2^40"]) - 20) < 1e-12 and abs((a1["U=2^0"] - a1["U=2^40"]) - 40) < 1e-12)
    ck("F-93 compatible advantages aggregate (2^-10 + 2^-10 = 2^-9)", abs(compose([Term(x, "advantage", -10.0 if x in ("SIGNATURE", "COMMITMENT") else -200.0, 64.0, "q") for x in REQUIRED], 64.0, "q")["log2_adv_total"] + 9) < 1e-9)
    ck("F-93 incompatible metric (attack-cost exponent) rejected", compose([Term("SIGNATURE", "attack_cost", 128.0)] + [Term(x, "advantage", -50.0, 64.0, "q") for x in REQUIRED[1:]], 64.0, "q")["status"] == "ERROR")
    ck("F-93 missing SIGNATURE -> INCOMPLETE", compose([Term(x, "advantage", -50.0, 64.0, "q") for x in REQUIRED[1:]], 64.0, "q")["status"] == "INCOMPLETE")
    ck("F-94 missing OTHER -> INCOMPLETE", compose([Term(x, "advantage", -50.0, 64.0, "q") for x in REQUIRED[:3]], 64.0, "q")["status"] == "INCOMPLETE")
    ck("F-93 inconsistent budgets rejected", compose([Term(x, "advantage", -50.0, 64.0 if x != "OTHER" else 65.0, "q") for x in REQUIRED], 64.0, "q")["reason"].startswith("INCONSISTENT_BUDGET"))
    ck("F-93 incompatible units rejected", compose([Term(x, "advantage", -50.0, 64.0, "q" if x != "BINDING" else "classical_ops") for x in REQUIRED], 64.0, "q")["reason"].startswith("INCOMPATIBLE_UNIT"))
    ck("F-93 probability boundary: log2 adv > 0 rejected; total capped at 1", compose([Term(x, "advantage", 0.5 if x == "OTHER" else -1.0, 64.0, "q") for x in REQUIRED], 64.0, "q")["status"] == "ERROR" and compose([Term(x, "advantage", 0.0, 64.0, "q") for x in REQUIRED], 64.0, "q")["log2_adv_total"] == 0.0)
    ck("log-domain stability: 1000 terms of 2^-300 = 2^-290.034", abs(l2sum([-300.0] * 1000) - (-300 + math.log2(1000))) < 1e-9)
    ck("S1 composition INCOMPLETE with no numeric guarantee", R["composition_S1"]["status"] == "INCOMPLETE" and R["composition_S1"]["log2_adv_total"] is None)
    hist = open(hist_json, "rb").read(); d = tempfile.mkdtemp(); v1 = os.path.join(os.path.dirname(os.path.abspath(__file__)), "bqs_qsec_models.py")
    subprocess.run([sys.executable, "-I", v1, os.path.join(d, "v1.json"), os.path.join(d, "v1.md")], capture_output=True)
    ck("historical CP8D-A v1 outputs reproduce byte-identically (unchanged)", open(os.path.join(d, "v1.json"), "rb").read() == hist, hashlib.sha256(hist).hexdigest()[:16])
    R["summary"] = dict(passed=sum(c["ok"] for c in C), total=len(C))
    json.dump(R, open(outj, "w"), indent=1, default=lambda o: None)
    with open(outm, "w") as f:
        f.write("# CP8D-B model output v2 (generated; do not edit)\n\n## Commitment search units (success 1/2; idealized)\n\n| n | T | nominal | Grover iterations | forward evals |\n|---|---|---|---|---|\n")
        for n in ns:
            for t in Ts: u = R["commitment_units"][str(n)][f"T=2^{t}"]; f.write(f"| {n} | 2^{t} | {u['nominal_exponent']:.4f} | {u['grover_iterations']:.4f} | {u['forward_evaluations_compute_uncompute']:.4f} |\n")
        f.write("\n## FORS (idealized; NOT a qualified attack)\n\n| q | log2 p (mean) | log2 p (typical history) | iterations (mean) | iterations (typical) | transcript log2 q | revealed leaves log2 |\n|---|---|---|---|---|---|---|\n")
        for l, r in R["fors"].items(): f.write(f"| {l} | {r['log2_p_mean']:.3f} | {r['log2_p_typical_history']:.3f} | {r['units_mean']['grover_iterations']:.3f} | {r['units_typical']['grover_iterations'] if r['units_typical'] else float('nan'):.3f} | {r['transcript_signatures_log2']:.1f} | {r['revealed_leaf_records_log2']:.2f} |\n")
        f.write("\n## Illustrative multi-user thresholds (HYPOTHETICAL; n = 256, c = 1, success 1/2; log2 q)\n\n| alpha | U=1 | 2^10 | 2^20 | 2^30 | 2^40 |\n|---|---|---|---|---|---|\n")
        for al in (1, 2): f.write(f"| {al} | " + " | ".join(f"{R['multi_user_illustrative_HYPOTHETICAL'][f'alpha={al}'][f'U=2^{u}']:.1f}" for u in [0, 10, 20, 30, 40]) + " |\n")
        f.write("\n## Checks\n\n" + "\n".join(f"- {'PASS' if c['ok'] else 'FAIL'} {c['name']}" for c in C) + "\n")
    print(json.dumps(R["summary"])); return 0 if R["summary"]["passed"] == R["summary"]["total"] else 1
if __name__ == "__main__": sys.exit(main(*sys.argv[1:4]))
