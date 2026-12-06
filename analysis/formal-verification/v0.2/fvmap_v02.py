#!/usr/bin/env python3
"""BQS Formal Verification validator v0.2 (FV-001). Standard library only; deterministic.

Read-only by default. It writes files only for `generate-preview --out DIR`, and only after mandatory validation passes.
It never runs commands taken from registry data: a checker-run 'invocation' is stored text only.

Trust boundary: this tool checks the structure, integrity (SHA-256), path confinement and status governance of evidence
records. It does not decide whether any mathematical statement is true. Acceptance by this tool is not proof.

Usage:
  fvmap_v02.py validate --root R [--mode legacy|strict] [--fv-dir REL] [--trust FILE]
                        [--baseline FILE --baseline-sha256 HEX] [--allow-machine-checked]
  fvmap_v02.py generate-preview --root R --out DIR [--mode legacy] [--overlay REL ...] (same options)
Exit codes: 0 valid, 1 validation failure (controlled diagnostics), 2 internal error."""
import argparse, hashlib, json, os, re, sys

VERSION = "fvmap-v0.2"
DEFAULT_FV = "research/formal-verification"
CANONICAL_BASELINE = "research/formal-verification/PROOF-OBLIGATIONS-V0.1.json"
CANONICAL_BASELINE_SHA256 = "f4669cc41cf941f844c33074df6799cf594ddf5ac764c23e4ca7d48e2b8a1c22"
REG_FILES = {"obligations": ("PROOF-OBLIGATIONS-V0.1.json", "bqs-fv-proof-obligations/v0.1", "obligations"),
             "assumptions": ("ASSUMPTION-REGISTRY-V0.1.json", "bqs-fv-assumptions/v0.1", "assumptions"),
             "tcb": ("TCB-MAP-V0.1.json", "bqs-fv-tcb/v0.1", "components")}
STATUSES = ("OPEN", "BLOCKED", "SPECIFIED", "CANDIDATE", "EMPIRICAL", "CITED-THEOREM", "CONDITIONAL-PAPER", "CERTIFIED-NUMERIC", "MACHINE-CHECKED")
CLOSURE_SUPPORT = {"CITED-THEOREM", "CONDITIONAL-PAPER", "CERTIFIED-NUMERIC", "MACHINE-CHECKED"}
EVIDENCE_TYPES = ("document", "literature", "test", "model-run", "numeric-certificate", "review-record", "checker-run")
SELF_CLAIM_KEYS = {"authorized", "approved", "verified", "success", "exit_code", "passed", "result", "status"}
CHECKER_FIELDS = {"artifact_ref", "artifact_sha256", "checker", "checker_version", "provenance", "theorem_id", "invocation", "log_ref", "log_sha256", "verification_record_id"}
EV_FIELDS = {  # type: (required in strict mode, allowed)
    "document": ({"ref", "sha256"}, {"ref", "sha256", "note"}),
    "test": ({"ref", "sha256"}, {"ref", "sha256", "note"}),
    "model-run": ({"ref", "sha256"}, {"ref", "sha256", "output_ref", "output_sha256", "note"}),
    "numeric-certificate": ({"ref", "sha256", "output_ref", "output_sha256"}, {"ref", "sha256", "output_ref", "output_sha256", "note"}),
    "literature": ({"ref", "locator"}, {"ref", "locator", "note", "artifact_ref", "artifact_sha256"}),
    "review-record": ({"ref", "sha256"}, {"ref", "sha256", "note"}),
    "checker-run": (CHECKER_FIELDS, CHECKER_FIELDS | {"note"}),
}
MODERN_TYPES = {"numeric-certificate", "review-record", "checker-run"}  # always strict, also in legacy mode
ID_RE = {"obligations": re.compile(r"^PO-[A-Z0-9]+(?:-[A-Z0-9]+)*$"), "assumptions": re.compile(r"^A-[A-Z0-9]+(?:-[A-Z0-9]+)*$"),
         "tcb": re.compile(r"^T-[A-Z0-9]+(?:-[A-Z0-9]+)*$")}
PO_ID_IN = re.compile(r"(PO-[A-Z0-9]+(?:-[A-Z0-9]+)*)")
HEX64 = re.compile(r"^[0-9a-f]{64}$")
SPEC = {"obligations": ({"id": str, "title": str, "statement": str, "experiment": str, "depends_on": list, "assumptions": list, "evidence": list,
                         "bound_direction": str, "status": str, "remaining_gaps": list, "acceptance_criteria": list}, {"tcb": list}),
        "assumptions": ({"id": str, "statement": str, "type": str}, {"note": str}),
        "tcb": ({"id": str, "component": str, "category": str, "trust_status": str}, {"evidence": str})}
LIST_STR = {"obligations": ("depends_on", "assumptions", "remaining_gaps", "acceptance_criteria", "tcb"), "assumptions": (), "tcb": ()}
REVIEW_SPEC = {"schema": str, "po_id": str, "statement_sha256": str, "experiment": str, "assumptions": list, "artifact_ref": str,
               "artifact_sha256": str, "reviewer": str, "decision": str, "limitations": list}
REVIEW_DECISIONS = ("ACCEPT", "ACCEPT-WITH-LIMITATIONS", "REJECT")
TRUST_SPEC = {"schema": str, "authorized_reviewers": list, "authorized_reviews": list, "supported_checkers": list,
              "verification_records": list, "authorized_promotions": list}

def sha256_file(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for b in iter(lambda: f.read(65536), b""): h.update(b)
    return h.hexdigest()
def sha256_text(s): return hashlib.sha256(s.encode("utf-8")).hexdigest()
def _within(root, real):
    try: return os.path.commonpath([real, root]) == root
    except ValueError: return False

class Ctx:
    def __init__(c, root, mode, allow_mc):
        if mode not in ("legacy", "strict"): raise ValueError("mode")
        c.root = os.path.realpath(root); c.mode = mode; c.allow_mc = allow_mc
        c.errors = set(); c.gaps = set(); c.labels = {}; c.review_status = {}; c.mc_status = {}
        c.po = {}; c.assumptions = []; c.tcb = []; c.trust = None
    def err(c, code, where, detail=""): c.errors.add((code, where, str(detail)))
    def gap(c, code, where, detail=""): c.gaps.add((code, where, str(detail)))
    def strict_req(c, code, where, detail=""): (c.err if c.mode == "strict" else c.gap)(code, where, detail)
    def resolve(c, ref, where, kind="file"):
        """Repository-confined resolution. kind: file | dir | any. Returns the real path or None (after an error)."""
        if not isinstance(ref, str): c.err("SCHEMA_TYPE", where, "path must be a string"); return None
        if ref == "" or ref != ref.strip() or "\\" in ref or any(ord(ch) < 32 for ch in ref):
            c.err("PATH_MALFORMED", where, repr(ref)); return None
        if ref.startswith("/") or ref.startswith("~") or re.match(r"^[A-Za-z]:", ref): c.err("PATH_ABSOLUTE", where, ref); return None
        body = ref[:-1] if (kind != "file" and ref.endswith("/")) else ref
        parts = body.split("/")
        if any(p == ".." for p in parts): c.err("PATH_TRAVERSAL", where, ref); return None
        if any(p in ("", ".") for p in parts): c.err("PATH_MALFORMED", where, ref); return None
        real = os.path.realpath(os.path.join(c.root, *parts))
        if not _within(c.root, real): c.err("PATH_ESCAPE", where, ref); return None
        ok = {"file": os.path.isfile, "dir": os.path.isdir, "any": os.path.exists}[kind](real)
        if not ok: c.err("EVIDENCE_MISSING", where, ref); return None
        return real
    def verify_hash(c, real, sha, where):
        if not isinstance(sha, str) or not HEX64.match(sha): c.err("SCHEMA_TYPE", where, "sha256 must be 64 lowercase hex"); return False
        if not os.path.isfile(real): c.err("EVIDENCE_MISSING", where, "not a regular file"); return False
        if sha256_file(real) != sha: c.err("HASH_MISMATCH", where, ""); return False
        return True
    def load_json(c, path, where):
        try:
            with open(path, "rb") as f: data = f.read()
            return True, json.loads(data.decode("utf-8"))
        except FileNotFoundError: c.err("MISSING_FILE", where, os.path.basename(path))
        except (UnicodeDecodeError, ValueError, RecursionError) as e: c.err("MALFORMED_JSON", where, type(e).__name__)
        except OSError as e: c.err("IO_ERROR", where, type(e).__name__)
        return False, None
    def check_fields(c, rec, req, opt, where):
        if not isinstance(rec, dict): c.err("SCHEMA_TYPE", where, "record must be an object"); return False
        ok = True
        for k, t in sorted(req.items()):
            if k not in rec: c.err("SCHEMA_MISSING_FIELD", where, k); ok = False
            elif not isinstance(rec[k], t) or isinstance(rec[k], bool) or (t is str and rec[k] == ""): c.err("SCHEMA_TYPE", where, f"{k}: {t.__name__}"); ok = False
        for k, t in sorted(opt.items()):
            if k in rec and not isinstance(rec[k], t): c.err("SCHEMA_TYPE", where, f"{k}: {t.__name__}"); ok = False
        for k in sorted(set(rec) - set(req) - set(opt)): c.err("SCHEMA_UNKNOWN_FIELD", where, k); ok = False
        return ok

    # ---------------- trust policy (operator-supplied; never read from the registry) ----------------
    def load_trust(c, path, fv_real):
        if path is None: return
        real = os.path.realpath(path)
        if _within(fv_real, real): c.err("TRUST_IN_REGISTRY", "trust", "a trust policy inside the registry cannot authorize the registry"); return
        ok, t = c.load_json(real, "trust")
        if not ok: return
        claims = sorted(SELF_CLAIM_KEYS & set(t)) if isinstance(t, dict) else []
        if not c.check_fields(t, TRUST_SPEC, {}, "trust"): return
        if t["schema"] != "bqs-fv-trust/v0.2": c.err("SCHEMA_VERSION", "trust", t["schema"]); return
        good = all(isinstance(x, str) and x for x in t["authorized_reviewers"])
        for k in ("authorized_reviews", "supported_checkers", "verification_records", "authorized_promotions"):
            good &= all(isinstance(x, dict) and all(isinstance(v, str) for v in x.values()) for x in t[k])
        if not good or claims: c.err("SCHEMA_TYPE", "trust", "malformed trust entries"); return
        c.trust = t

    # ---------------- evidence ----------------
    def check_evidence(c, p):
        pid = p["id"]; types = set(); info = dict(docs={}, review_found=False, review_ok=False, review_artifacts=[], mc_ok=False)
        c.labels[pid] = []
        for i, e in enumerate(p["evidence"]):
            w = f"{pid}.evidence[{i}]"
            if not isinstance(e, dict): c.err("SCHEMA_TYPE", w, "evidence must be an object"); continue
            t = e.get("type")
            if not isinstance(t, str) or t not in EVIDENCE_TYPES: c.err("EVIDENCE_TYPE_UNKNOWN", w, repr(t)); continue
            bad = False
            claims = sorted(SELF_CLAIM_KEYS & set(e))
            if claims: c.err("SELF_REPORTED_RESULT", w, ",".join(claims)); bad = True
            req, allowed = EV_FIELDS[t]
            for k in sorted(set(e) - allowed - {"type"} - SELF_CLAIM_KEYS): c.err("SCHEMA_UNKNOWN_FIELD", w, k); bad = True
            need = req if (c.mode == "strict" or t in MODERN_TYPES) else ({"ref"} & req)
            for k in sorted(need - set(e)): c.err("CHECKER_RUN_INCOMPLETE" if t == "checker-run" else "SCHEMA_MISSING_FIELD", w, k); bad = True
            for k in sorted(set(e) & allowed):
                if not isinstance(e[k], str): c.err("SCHEMA_TYPE", w, f"{k}: str"); bad = True
            if c.mode == "legacy" and t == "literature" and "locator" not in e: c.gap("LITERATURE_LOCATOR_MISSING", w, "")
            if bad:
                if t in ("document", "test", "model-run", "numeric-certificate", "review-record") and isinstance(e.get("ref"), str):
                    c.resolve(e["ref"], w)  # diagnostics only: path problems are reported even when other fields are invalid
                continue
            ok = getattr(c, "_ev_" + t.replace("-", "_"))(p, e, w, info)
            if ok: types.add(t)
        return types, info
    def _ev_path(c, p, e, w, info, t):
        ref = e["ref"]
        if c.mode == "legacy" and "sha256" not in e:
            tok = ref.split(";")[0].split(" ")[0]
            if "/" not in tok:
                c.labels[p["id"]].append((t, ref, "LEGACY-DESCRIPTIVE")); c.gap("LEGACY_DESCRIPTIVE_REF", w, ref); return True
            real = c.resolve(tok, w, kind="any")
            if real is None: return False
            c.labels[p["id"]].append((t, tok, "LEGACY-UNHASHED")); c.gap("LEGACY_UNHASHED", w, tok)
        else:
            real = c.resolve(ref, w)
            if real is None or not c.verify_hash(real, e["sha256"], w): return False
            c.labels[p["id"]].append((t, ref, "HASH-VERIFIED"))
            if t == "document": info["docs"][ref] = real
        if ("output_ref" in e) != ("output_sha256" in e): c.err("SCHEMA_MISSING_FIELD", w, "output_ref/output_sha256 must be given together"); return False
        if "output_ref" in e:
            o = c.resolve(e["output_ref"], w + ".output_ref")
            if o is None or not c.verify_hash(o, e["output_sha256"], w + ".output_ref"): return False
        return True
    def _ev_document(c, p, e, w, info): return c._ev_path(p, e, w, info, "document")
    def _ev_test(c, p, e, w, info): return c._ev_path(p, e, w, info, "test")
    def _ev_model_run(c, p, e, w, info): return c._ev_path(p, e, w, info, "model-run")
    def _ev_numeric_certificate(c, p, e, w, info): return c._ev_path(p, e, w, info, "numeric-certificate")
    def _ev_literature(c, p, e, w, info):
        if ("artifact_ref" in e) != ("artifact_sha256" in e): c.err("SCHEMA_MISSING_FIELD", w, "artifact_ref/artifact_sha256 must be given together"); return False
        if "artifact_ref" in e:
            a = c.resolve(e["artifact_ref"], w + ".artifact_ref")
            if a is None or not c.verify_hash(a, e["artifact_sha256"], w + ".artifact_ref"): return False
        c.labels[p["id"]].append(("literature", e["ref"], "LITERATURE-CITED" + ("-PINNED" if "artifact_ref" in e else "")))
        return True
    def _ev_review_record(c, p, e, w, info):
        pid = p["id"]; real = c.resolve(e["ref"], w)
        if real is None or not c.verify_hash(real, e["sha256"], w): return False
        ok, r = c.load_json(real, w)
        if not ok: return False
        if isinstance(r, dict) and SELF_CLAIM_KEYS & set(r): c.err("SELF_REPORTED_RESULT", w, ",".join(sorted(SELF_CLAIM_KEYS & set(r))))
        if not c.check_fields(r, REVIEW_SPEC, {}, w + ":review"): return False
        info["review_found"] = True; good = True
        if r["schema"] != "bqs-fv-review/v0.2": c.err("SCHEMA_VERSION", w, r["schema"]); good = False
        if r["po_id"] != pid: c.err("REVIEW_WRONG_OBLIGATION", w, r["po_id"]); good = False
        if r["statement_sha256"] != sha256_text(p["statement"]): c.err("REVIEW_STATEMENT_MISMATCH", w, ""); good = False
        if r["experiment"] != p["experiment"] or sorted(map(str, r["assumptions"])) != sorted(p["assumptions"]): c.err("REVIEW_SCOPE_MISMATCH", w, ""); good = False
        if r["decision"] not in REVIEW_DECISIONS: c.err("SCHEMA_TYPE", w, "decision"); good = False
        elif r["decision"] == "REJECT": c.err("REVIEW_REJECTED", w, ""); good = False
        if not all(isinstance(x, str) for x in r["limitations"]): c.err("SCHEMA_TYPE", w, "limitations"); good = False
        art = c.resolve(r["artifact_ref"], w + ":artifact_ref")
        if art is None: good = False
        elif not isinstance(r["artifact_sha256"], str) or sha256_file(art) != r["artifact_sha256"]: c.err("REVIEW_STALE_ARTIFACT", w, r["artifact_ref"]); good = False
        info["review_artifacts"].append(r["artifact_ref"])
        t = c.trust; authorized = bool(t) and r["reviewer"] in t["authorized_reviewers"] and any(
            a.get("po_id") == pid and a.get("review_sha256") == e["sha256"] and a.get("reviewer") == r["reviewer"] for a in t["authorized_reviews"])
        c.review_status[pid] = "AUTHORIZED-RECORD" if (good and authorized) else ("RECORDED-UNAUTHORIZED" if good else "INVALID")
        if good and authorized: info["review_ok"] = True
        c.labels[pid].append(("review-record", e["ref"], c.review_status[pid]))
        return good
    def _ev_checker_run(c, p, e, w, info):
        pid = p["id"]; good = True
        for rk, hk in (("artifact_ref", "artifact_sha256"), ("log_ref", "log_sha256")):
            real = c.resolve(e[rk], f"{w}.{rk}")
            if real is None or not c.verify_hash(real, e[hk], f"{w}.{rk}"): good = False
        t = c.trust
        if not (t and any(x.get("checker") == e["checker"] and x.get("version") == e["checker_version"] for x in t["supported_checkers"])):
            c.err("CHECKER_UNSUPPORTED", w, f"{e['checker']} {e['checker_version']}"); good = False
        keys = ("theorem_id", "artifact_sha256", "log_sha256", "checker", "checker_version")
        if not (t and any(v.get("id") == e["verification_record_id"] and v.get("po_id") == pid and all(v.get(k) == e[k] for k in keys) for v in t["verification_records"])):
            c.err("CHECKER_RUN_UNVERIFIED", w, "no matching authorized verification record"); good = False
        c.mc_status[pid] = "VERIFIED-RECORD" if good else "UNVERIFIED"
        c.labels[pid].append(("checker-run", e["artifact_ref"], c.mc_status[pid] + " (invocation not executed)"))
        if good: info["mc_ok"] = True
        return good

    # ---------------- status rules ----------------
    def status_rules(c, p, types, info):
        s = p["status"]; pid = p["id"]
        if s != "OPEN" and not types: c.err("STATUS_EVIDENCE_MISSING", pid, f"{s} needs valid evidence")
        if s not in ("OPEN", "BLOCKED", "EMPIRICAL") and types and not (types - {"test"}): c.err("TEST_ONLY_PROMOTION", pid, f"tests cannot support {s}")
        if s == "EMPIRICAL" and "test" not in types: c.err("STATUS_EVIDENCE_MISSING", pid, "EMPIRICAL needs test evidence")
        if s == "CITED-THEOREM" and "literature" not in types: c.err("STATUS_EVIDENCE_MISSING", pid, "CITED-THEOREM needs literature")
        if s == "CERTIFIED-NUMERIC" and not ({"model-run", "numeric-certificate"} & types): c.err("STATUS_EVIDENCE_MISSING", pid, "CERTIFIED-NUMERIC needs a model run or numeric certificate")
        if s == "CONDITIONAL-PAPER":
            if "document" not in types: c.err("STATUS_EVIDENCE_MISSING", pid, "CONDITIONAL-PAPER needs a hashed proof document")
            if not p["assumptions"]: c.err("CONDITIONAL_WITHOUT_ASSUMPTIONS", pid, "")
            if not info["review_found"]: c.err("REVIEW_MISSING", pid, "independent review record required")
            elif not info["review_ok"]: c.err("REVIEW_NOT_AUTHORIZED", pid, "review not authorized by the operator trust policy")
            for a in info["review_artifacts"]:
                if a not in info["docs"]: c.err("REVIEW_ARTIFACT_NOT_EVIDENCE", pid, a)
        if s == "MACHINE-CHECKED":
            if not info["mc_ok"]: c.err("MACHINE_CHECK_UNVERIFIED", pid, "requires a verified checker-run record")
            if not c.allow_mc: c.err("MACHINE_CHECK_FROZEN", pid, "MACHINE-CHECKED is not authorized in FV-001")
        if s in CLOSURE_SUPPORT:
            for d in p["depends_on"]:
                if d in c.po and c.po[d]["status"] not in CLOSURE_SUPPORT: c.err("UNSUPPORTED_CLOSURE", pid, f"depends on {d} ({c.po[d]['status']})")
        if s != "MACHINE-CHECKED" and not p["remaining_gaps"]: c.err("MISSING_GAPS", pid, "")

    def governance(c, baseline, baseline_sha256):
        real = os.path.realpath(baseline)
        if not os.path.isfile(real): c.err("BASELINE_MISSING", "baseline", ""); return
        if sha256_file(real) != baseline_sha256: c.err("BASELINE_PIN_MISMATCH", "baseline", "baseline registry differs from its pinned SHA-256"); return
        ok, b = c.load_json(real, "baseline")
        if not ok: return
        try: base = {x["id"]: x for x in b["obligations"]}
        except (TypeError, KeyError): c.err("SCHEMA_TYPE", "baseline", ""); return
        t = c.trust
        def authorized(pid, frm, to, stmt):
            return bool(t) and any(a.get("po_id") == pid and a.get("from") == frm and a.get("to") == to and a.get("statement_sha256") == sha256_text(stmt) for a in t["authorized_promotions"])
        for pid in sorted(c.po):
            p = c.po[pid]; bp = base.get(pid)
            if bp is None:
                if p["status"] != "OPEN":
                    if c.mode == "legacy": c.err("LEGACY_STATUS_CHANGED", pid, f"new obligation with status {p['status']}")
                    elif not authorized(pid, "NEW", p["status"], p["statement"]): c.err("UNAUTHORIZED_PROMOTION", pid, f"NEW -> {p['status']}")
                continue
            if p["statement"] != bp.get("statement") or p["experiment"] != bp.get("experiment"): c.err("SCOPE_CHANGED", pid, "statement or experiment differs from baseline")
            missing_a = sorted(set(bp.get("assumptions", [])) - set(p["assumptions"]))
            if missing_a: c.err("ASSUMPTION_REMOVED", pid, ",".join(missing_a))
            if p["status"] != bp.get("status"):
                if c.mode == "legacy": c.err("LEGACY_STATUS_CHANGED", pid, f"{bp.get('status')} -> {p['status']}")
                elif not authorized(pid, bp.get("status"), p["status"], p["statement"]): c.err("UNAUTHORIZED_PROMOTION", pid, f"{bp.get('status')} -> {p['status']}")
        for pid in sorted(set(base) - set(c.po)): c.err("OBLIGATION_REMOVED", pid, "")

def validate(root, mode="strict", fv_rel=DEFAULT_FV, trust=None, baseline=None, baseline_sha256=None, allow_mc=False, docs=None):
    c = Ctx(root, mode, allow_mc)
    fv_real = c.resolve(fv_rel, "fv_dir", kind="dir")
    if fv_real is None: return c
    c.load_trust(trust, fv_real)
    if docs is None:
        docs = {}
        for kind, (fn, _, _) in REG_FILES.items():
            ok, d = c.load_json(os.path.join(fv_real, fn), fn)
            if ok: docs[kind] = d
    recs = {}
    for kind, (fn, schema, key) in REG_FILES.items():
        d = docs.get(kind); recs[kind] = []
        if d is None: continue
        if not isinstance(d, dict): c.err("SCHEMA_TYPE", fn, "top level must be an object"); continue
        for k in sorted(set(d) - {"schema", key}): c.err("SCHEMA_UNKNOWN_FIELD", fn, k)
        if d.get("schema") != schema: c.err("SCHEMA_VERSION", fn, repr(d.get("schema")))
        if not isinstance(d.get(key), list): c.err("SCHEMA_TYPE", fn, f"{key} must be a list"); continue
        recs[kind] = d[key]
    valid = {k: [] for k in REG_FILES}; ids = []
    for kind, lst in recs.items():
        for i, r in enumerate(lst):
            rid = r.get("id") if isinstance(r, dict) and isinstance(r.get("id"), str) else None
            where = rid or f"{kind}[{i}]"
            ok = c.check_fields(r, *SPEC[kind], where)
            if ok:
                for k in LIST_STR[kind]:
                    if k in r and not all(isinstance(x, str) and x for x in r[k]): c.err("SCHEMA_TYPE", where, f"{k}: list of non-empty strings"); ok = False
            if rid is not None:
                ids.append(rid)
                if not ID_RE[kind].match(rid): c.err("INVALID_ID", where, rid); ok = False
            if ok: valid[kind].append(r)
    for i in sorted({x for x in ids if ids.count(x) > 1}): c.err("DUPLICATE_ID", i, "")
    for p in valid["obligations"]: c.po.setdefault(p["id"], p)
    c.assumptions = valid["assumptions"]; c.tcb = valid["tcb"]
    aid = {a["id"] for a in c.assumptions}; tid = {t["id"] for t in c.tcb}
    for pid in sorted(c.po):
        p = c.po[pid]
        for d in p["depends_on"]:
            if d not in c.po: c.err("UNKNOWN_DEPENDENCY", pid, d)
        for a in p["assumptions"]:
            if a not in aid: c.err("UNKNOWN_ASSUMPTION", pid, a)
        for t in p.get("tcb", []):
            if t not in tid: c.err("UNKNOWN_TCB", pid, t)
        if p["status"] not in STATUSES: c.err("INVALID_STATUS", pid, p["status"]); continue
        types, info = c.check_evidence(p)
        c.status_rules(p, types, info)
    state = {}
    for start in sorted(c.po):
        stack = [(start, iter(sorted(c.po[start]["depends_on"])))]; path = [start]
        if state.get(start): continue
        state[start] = 1
        while stack:
            n, it = stack[-1]; nxt = next(it, None)
            if nxt is None: state[n] = 2; stack.pop(); path.pop(); continue
            if nxt not in c.po: continue
            if state.get(nxt) == 1: c.err("DEPENDENCY_CYCLE", nxt, " -> ".join(path[path.index(nxt):] + [nxt])); continue
            if state.get(nxt) == 2: continue
            state[nxt] = 1; stack.append((nxt, iter(sorted(c.po[nxt]["depends_on"])))); path.append(nxt)
    if baseline is None: baseline, baseline_sha256 = os.path.join(c.root, CANONICAL_BASELINE), CANONICAL_BASELINE_SHA256
    c.governance(baseline, baseline_sha256)
    return c

def report(c):
    return {"tool": VERSION, "mode": c.mode, "valid": not c.errors,
            "errors": [dict(code=a, where=b, detail=d) for a, b, d in sorted(c.errors)],
            "qualification_gaps": [dict(code=a, where=b, detail=d) for a, b, d in sorted(c.gaps)]}

HEADLINE = ["Restricted A1-R: conditional analytical qualification.", "Full BQS: QSEC128-NOT-ESTABLISHED."]
LIMITATIONS = [
    "Validator acceptance checks evidence integrity and status governance only; it is not mathematical proof.",
    "Canonical statuses are those of the pinned V0.1 registry; none were changed.",
    "Legacy evidence is labelled LEGACY-UNHASHED or LEGACY-DESCRIPTIVE and is not newly verified.",
    "CITED-THEOREM does not discharge a BQS-specific obligation; CERTIFIED-NUMERIC does not establish its underlying theorem; EMPIRICAL is not proof.",
    "Conditional results keep every listed assumption.",
    "Proposed CP2F and CP3A dispositions are shown as proposals only and are not merged into the canonical registry.",
]
def build_preview(c, strict, overlays):
    by_po = {}
    for code, where, _ in strict.errors | strict.gaps:
        m = PO_ID_IN.match(where)
        if m: by_po.setdefault(m.group(1), set()).add(code)
    tcb = {t["id"]: t for t in c.tcb}
    nodes = []
    for pid in sorted(c.po):
        p = c.po[pid]
        impl = [f"{t}: {tcb[t]['trust_status']}" for t in p.get("tcb", []) if t in tcb] or ["not assessed"]
        if p["status"] == "EMPIRICAL": impl = ["EMPIRICAL (tests only; not proof)"] + impl
        nodes.append(dict(id=pid, title=p["title"], canonical_status=p["status"], statement_sha256=sha256_text(p["statement"]), experiment=p["experiment"],
                          assumptions=sorted(p["assumptions"]), depends_on=sorted(p["depends_on"]), tcb=sorted(p.get("tcb", [])),
                          evidence=[dict(type=a, ref=b, qualification=q) for a, b, q in sorted(c.labels.get(pid, []))],
                          review_status=c.review_status.get(pid, "NONE"), machine_check_status=c.mc_status.get(pid, "NONE"),
                          remaining_gaps=p["remaining_gaps"], implementation_assurance=impl, strict_mode_findings=sorted(by_po.get(pid, set()))))
    from collections import Counter
    used = {a["id"]: sorted(p for p in c.po if a["id"] in c.po[p]["assumptions"]) for a in c.assumptions}
    return dict(schema="bqs-fv-verification-map-preview/v0.2", generator=VERSION, validation_mode=c.mode,
                baseline=dict(ref=CANONICAL_BASELINE, sha256=CANONICAL_BASELINE_SHA256), headline=HEADLINE,
                machine_checked_bqs_proof_count=sum(1 for p in c.po.values() if p["status"] == "MACHINE-CHECKED"),
                status_summary=dict(sorted(Counter(p["status"] for p in c.po.values()).items())), nodes=nodes,
                edges=[dict(src=p, dst=d) for p in sorted(c.po) for d in sorted(c.po[p]["depends_on"])],
                assumptions=[dict(id=a["id"], type=a["type"], statement=a["statement"], used_by=used[a["id"]]) for a in sorted(c.assumptions, key=lambda a: a["id"])],
                tcb=[dict(id=t["id"], component=t["component"], category=t["category"], trust_status=t["trust_status"], evidence=t.get("evidence", ""),
                          evidence_qualification="LEGACY-DESCRIPTIVE") for t in sorted(c.tcb, key=lambda t: t["id"])],
                proposed_overlays=overlays, limitations=LIMITATIONS)
def render_md(m):
    esc = lambda s: str(s).replace("|", "\\|").replace("\n", " ")
    L = ["# BQS Verification Map V0.2 — PREVIEW (generated by fvmap_v02.py; do not edit)", "", *[f"**{h}**" for h in m["headline"]], "",
         f"Machine-checked BQS proof count: **{m['machine_checked_bqs_proof_count']}**. Validation mode: {m['validation_mode']}. "
         f"Baseline: `{m['baseline']['ref']}` (SHA-256 `{m['baseline']['sha256']}`).", "", "## Limitations", ""] + [f"- {x}" for x in m["limitations"]]
    L += ["", "Status summary (canonical, unchanged): " + ", ".join(f"{k} {v}" for k, v in m["status_summary"].items()), "",
          "## Obligations (separate dimensions)", "", "| ID | Canonical status | Experiment | Assumptions | Depends on | Evidence (qualification) | Review | Machine check | Implementation assurance | Strict-mode findings | Remaining gaps |",
          "|---|---|---|---|---|---|---|---|---|---|---|"]
    for n in m["nodes"]:
        ev = "; ".join(f"{e['type']}: {e['ref']} [{e['qualification']}]" for e in n["evidence"]) or "—"
        L.append("| " + " | ".join(esc(x) for x in [n["id"], n["canonical_status"], n["experiment"], ", ".join(n["assumptions"]) or "—", ", ".join(n["depends_on"]) or "—", ev,
                 n["review_status"], n["machine_check_status"], "; ".join(n["implementation_assurance"]), ", ".join(n["strict_mode_findings"]) or "—", "; ".join(n["remaining_gaps"])]) + " |")
    L += ["", "## Dependencies", "", "```mermaid", "flowchart BT"] + [f"    {e['src'].replace('-', '_')} --> {e['dst'].replace('-', '_')}" for e in m["edges"]] + ["```", "",
          "## Assumptions", "", "| ID | Type | Statement | Used by |", "|---|---|---|---|"]
    L += [f"| {a['id']} | {esc(a['type'])} | {esc(a['statement'])} | {', '.join(a['used_by']) or '—'} |" for a in m["assumptions"]]
    L += ["", "## Trusted computing base", "", "| ID | Component | Category | Trust status | Evidence (qualification) |", "|---|---|---|---|---|"]
    L += [f"| {t['id']} | {esc(t['component'])} | {esc(t['category'])} | {esc(t['trust_status'])} | {esc(t['evidence'])} [{t['evidence_qualification']}] |" for t in m["tcb"]]
    L += ["", "## Proposed disposition overlays (PROPOSED — NOT MERGED)", "", "| Overlay | SHA-256 | State |", "|---|---|---|"]
    L += [f"| `{o['ref']}` | `{o['sha256']}` | {o['state']} |" for o in m["proposed_overlays"]]
    return "\n".join(L) + "\n"

def main(argv):
    ap = argparse.ArgumentParser(prog="fvmap_v02.py")
    ap.add_argument("command", choices=["validate", "generate-preview"])
    ap.add_argument("--root", required=True); ap.add_argument("--mode", choices=["legacy", "strict"], default="strict")
    ap.add_argument("--fv-dir", default=DEFAULT_FV); ap.add_argument("--trust"); ap.add_argument("--baseline"); ap.add_argument("--baseline-sha256")
    ap.add_argument("--allow-machine-checked", action="store_true"); ap.add_argument("--out"); ap.add_argument("--overlay", action="append", default=[])
    a = ap.parse_args(argv)
    if (a.baseline is None) != (a.baseline_sha256 is None): print(json.dumps({"tool": VERSION, "valid": False, "errors": [{"code": "USAGE", "where": "baseline", "detail": "--baseline and --baseline-sha256 go together"}]})); return 1
    c = validate(a.root, a.mode, a.fv_dir, a.trust, a.baseline, a.baseline_sha256, a.allow_machine_checked)
    if a.command == "validate" or c.errors:
        print(json.dumps(report(c), indent=1, sort_keys=True, ensure_ascii=False)); return 0 if not c.errors else 1
    if not a.out: print(json.dumps({"tool": VERSION, "valid": False, "errors": [{"code": "USAGE", "where": "out", "detail": "--out required"}]})); return 1
    strict = validate(a.root, "strict", a.fv_dir, a.trust, a.baseline, a.baseline_sha256, a.allow_machine_checked)
    overlays = []
    for ref in sorted(a.overlay):
        real = c.resolve(ref, "overlay")
        if real is not None: overlays.append(dict(ref=ref, sha256=sha256_file(real), state="PROPOSED-NOT-MERGED"))
    if c.errors: print(json.dumps(report(c), indent=1, sort_keys=True, ensure_ascii=False)); return 1
    m = build_preview(c, strict, overlays)
    js = json.dumps(m, indent=1, sort_keys=True, ensure_ascii=False) + "\n"; md = render_md(m)
    os.makedirs(a.out, exist_ok=True)
    with open(os.path.join(a.out, "VERIFICATION-MAP-V0.2-PREVIEW.json"), "w", encoding="utf-8") as f: f.write(js)
    with open(os.path.join(a.out, "VERIFICATION-MAP-V0.2-PREVIEW.md"), "w", encoding="utf-8") as f: f.write(md)
    print(json.dumps({"tool": VERSION, "generated": True, "machine_checked_bqs_proof_count": m["machine_checked_bqs_proof_count"], "status_summary": m["status_summary"]}, sort_keys=True))
    return 0

if __name__ == "__main__":
    try: sys.exit(main(sys.argv[1:]))
    except SystemExit: raise
    except Exception as e:
        print(json.dumps({"tool": VERSION, "valid": False, "errors": [{"code": "INTERNAL_ERROR", "where": "", "detail": type(e).__name__}]})); sys.exit(2)
