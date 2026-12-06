#!/usr/bin/env python3
"""BQS formal-verification map: deterministic validator and generator (standard library only).
Usage: python3 -I fvmap.py validate <fv-dir> | generate <fv-dir> | selftest <fv-dir>"""
import copy, json, os, sys
ROOT = None
CLOSED = {"CITED-THEOREM", "CONDITIONAL-PAPER", "CERTIFIED-NUMERIC", "MACHINE-CHECKED"}
STATUSES = CLOSED | {"OPEN", "BLOCKED", "SPECIFIED", "CANDIDATE", "EMPIRICAL"}
REQ = ["id", "title", "statement", "experiment", "depends_on", "assumptions", "evidence", "bound_direction", "status", "remaining_gaps", "acceptance_criteria"]
def load(d):
    j = lambda n: json.load(open(os.path.join(d, n), encoding="utf-8"))
    return j("PROOF-OBLIGATIONS-V0.1.json")["obligations"], j("ASSUMPTION-REGISTRY-V0.1.json")["assumptions"], j("TCB-MAP-V0.1.json")["components"]
def validate(P, A, T):
    err = []; ids = [x["id"] for x in P + A + T]
    for i in sorted({i for i in ids if ids.count(i) > 1}): err.append(f"DUPLICATE_ID {i}")
    po = {p["id"]: p for p in P}; aid = {a["id"] for a in A}; tid = {t["id"] for t in T}
    for p in P:
        for k in REQ:
            if k not in p or p[k] in (None, "") : err.append(f"MISSING_FIELD {p.get('id')}.{k}")
        if p.get("status") not in STATUSES: err.append(f"INVALID_STATUS {p['id']} {p.get('status')}")
        for d in p.get("depends_on", []):
            if d not in po: err.append(f"INVALID_DEPENDENCY {p['id']} -> {d}")
        for a in p.get("assumptions", []):
            if a not in aid: err.append(f"UNKNOWN_ASSUMPTION {p['id']} -> {a}")
        for t in p.get("tcb", []):
            if t not in tid: err.append(f"UNKNOWN_TCB {p['id']} -> {t}")
        ev = p.get("evidence", []); types = {e.get("type") for e in ev}
        if p.get("status") != "OPEN" and not ev: err.append(f"MISSING_EVIDENCE {p['id']}")
        for e in ev:
            r = e.get("ref", "").split(";")[0].split(" ")[0]
            if e.get("type") in ("document", "test", "model-run") and "/" in r and ROOT and not os.path.exists(os.path.join(ROOT, r.rstrip("/"))): err.append(f"MISSING_EVIDENCE_FILE {p['id']} -> {r}")
        if p.get("status") in CLOSED | {"CANDIDATE", "SPECIFIED"} and not (types - {"test"}): err.append(f"EMPIRICAL_PROMOTION {p['id']}: test evidence alone cannot support {p['status']}")
        if p.get("status") == "EMPIRICAL" and "test" not in types: err.append(f"MISSING_EVIDENCE {p['id']}: EMPIRICAL needs test evidence")
        if p.get("status") == "MACHINE-CHECKED" and not any(e.get("type") == "checker-run" and e.get("command") and e.get("artifact") and e.get("checker") for e in ev):
            err.append(f"UNJUSTIFIED_PROMOTION {p['id']}: MACHINE-CHECKED needs a reproducible checker-run (command, artifact, checker)")
        if p.get("status") in CLOSED:
            for d in p.get("depends_on", []):
                if d in po and po[d]["status"] not in CLOSED: err.append(f"UNSUPPORTED_CLOSURE {p['id']} ({p['status']}) depends on {d} ({po[d]['status']})")
        if p.get("status") != "MACHINE-CHECKED" and not p.get("remaining_gaps"): err.append(f"MISSING_GAPS {p['id']}")
    state = {}
    def dfs(n, stack):
        if state.get(n) == 1: err.append("DEPENDENCY_CYCLE " + " -> ".join(stack + [n])); return
        if state.get(n) == 2 or n not in po: return
        state[n] = 1
        for d in po[n]["depends_on"]: dfs(d, stack + [n])
        state[n] = 2
    for n in sorted(po): dfs(n, [])
    return sorted(set(err))
def generate(d):
    P, A, T = load(d); err = validate(P, A, T)
    if err: print("\n".join(err)); return 1
    P = sorted(P, key=lambda p: p["id"]); used = {a["id"]: sorted(p["id"] for p in P if a["id"] in p["assumptions"]) for a in A}
    from collections import Counter
    m = dict(schema="bqs-fv-verification-map/v0.1", generated_by="research/formal-verification/tools/fvmap.py", nodes=[dict(id=p["id"], title=p["title"], status=p["status"], conditional_on=p["assumptions"]) for p in P],
             edges=[dict(src=p["id"], dst=x) for p in P for x in p["depends_on"]], assumption_usage=used, status_summary=dict(sorted(Counter(p["status"] for p in P).items())))
    open(os.path.join(d, "VERIFICATION-MAP-V0.1.json"), "w").write(json.dumps(m, indent=1, sort_keys=True, ensure_ascii=False) + "\n")
    L = ["# BQS Verification Map v0.1 (generated from the JSON registries; do not edit)", "", "Canonical data: PROOF-OBLIGATIONS-V0.1.json, ASSUMPTION-REGISTRY-V0.1.json, TCB-MAP-V0.1.json. Machine-readable map: [VERIFICATION-MAP-V0.1.json](VERIFICATION-MAP-V0.1.json).", "",
         "Closed-class statuses: " + ", ".join(sorted(CLOSED)) + ". Empirical tests never imply proof. Conditional assumptions are listed for every node, including closed ones.", "", "Status summary: " + ", ".join(f"{k} {v}" for k, v in m["status_summary"].items()), "",
         "| ID | Title | Status | Depends on | Conditional on | Bound direction | Remaining gaps |", "|---|---|---|---|---|---|---|"]
    for p in P: L.append(f"| {p['id']} | {p['title']} | **{p['status']}** | {', '.join(p['depends_on']) or '—'} | {', '.join(p['assumptions']) or '—'} | {p['bound_direction']} | {'; '.join(p['remaining_gaps'])} |")
    L += ["", "## Dependency graph", "", "```mermaid", "flowchart BT"] + [f"    {e['src'].replace('-', '_')} --> {e['dst'].replace('-', '_')}" for e in m["edges"]] + ["```", "", "## Assumptions", "", "| ID | Type | Statement | Used by |", "|---|---|---|---|"]
    for a in sorted(A, key=lambda a: a["id"]): L.append(f"| {a['id']} | {a['type']} | {a['statement']} | {', '.join(used[a['id']]) or '—'} |")
    L += ["", "## Trusted computing base", "", "| ID | Component | Category | Trust status |", "|---|---|---|---|"] + [f"| {t['id']} | {t['component']} | {t['category']} | {t['trust_status']} |" for t in sorted(T, key=lambda t: t["id"])]
    open(os.path.join(d, "VERIFICATION-MAP-V0.1.md"), "w").write("\n".join(L) + "\n"); print("generated; status:", m["status_summary"]); return 0
def selftest(d):
    P, A, T = load(d); base = validate(P, A, T); ok = not base; res = []
    def case(name, mut, expect):
        nonlocal ok; P2, A2, T2 = copy.deepcopy(P), copy.deepcopy(A), copy.deepcopy(T); mut(P2, A2, T2); e = validate(P2, A2, T2); hit = any(x.startswith(expect) for x in e); ok &= hit; res.append(f"{'PASS' if hit else 'FAIL'} {name} -> {expect}")
    g = lambda P2, i: next(p for p in P2 if p["id"] == i)
    case("duplicate id", lambda P2, A2, T2: P2.append(copy.deepcopy(P2[0])), "DUPLICATE_ID")
    case("missing dependency target", lambda P2, A2, T2: g(P2, "PO-A1-002")["depends_on"].append("PO-NOPE-999"), "INVALID_DEPENDENCY")
    case("unknown assumption", lambda P2, A2, T2: g(P2, "PO-H320-003")["assumptions"].append("A-NOPE"), "UNKNOWN_ASSUMPTION")
    case("machine-checked without checker run", lambda P2, A2, T2: g(P2, "PO-SIG-005").update(status="MACHINE-CHECKED"), "UNJUSTIFIED_PROMOTION")
    case("tests promote to proof", lambda P2, A2, T2: g(P2, "PO-IMPL-001").update(status="CONDITIONAL-PAPER"), "EMPIRICAL_PROMOTION")
    case("closure over open dependency", lambda P2, A2, T2: g(P2, "PO-H320-004").update(status="CONDITIONAL-PAPER"), "UNSUPPORTED_CLOSURE")
    case("missing evidence", lambda P2, A2, T2: g(P2, "PO-FORS-001").update(evidence=[]), "MISSING_EVIDENCE")
    case("dependency cycle", lambda P2, A2, T2: g(P2, "PO-H320-001")["depends_on"].append("PO-H320-005"), "DEPENDENCY_CYCLE")
    case("unknown TCB ref", lambda P2, A2, T2: g(P2, "PO-SER" if False else "PO-BIND-001")["tcb"].append("T-NOPE"), "UNKNOWN_TCB")
    case("evidence file missing", lambda P2, A2, T2: g(P2, "PO-IMPL-001")["evidence"].append(dict(type="test", ref="tests/does-not-exist.txt")), "MISSING_EVIDENCE_FILE")
    print(f"baseline errors: {len(base)}"); print("\n".join(res)); return 0 if ok else 1
if __name__ == "__main__":
    cmd, d = sys.argv[1], sys.argv[2]; ROOT = os.path.normpath(os.path.join(d, "..", ".."))
    if cmd == "validate": e = validate(*load(d)); print("\n".join(e) or "VALID"); sys.exit(1 if e else 0)
    sys.exit(generate(d) if cmd == "generate" else selftest(d))
