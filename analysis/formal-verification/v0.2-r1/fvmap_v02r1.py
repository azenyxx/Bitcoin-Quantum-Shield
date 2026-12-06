#!/usr/bin/env python3
"""BQS Formal Verification validator v0.2-r1 (FV-001-R1). Standard library only; deterministic; run with `python3 -B`.

Adds to v0.2 (which stays byte-identical in ../v0.2/):
- strict JSON: duplicate keys at any depth, and NaN or Infinity, are rejected;
- all three historical registries are pinned by SHA-256, and every semantic change to a historical record is detected;
- a Proof Context Digest (PCD, bqs-fv-proof-context/v1) binds reviews, promotions and machine-check authorizations;
- legacy exemptions apply only to evidence that equals the pinned historical record;
- the operator trust policy must be outside the repository, after symlink resolution, and pinned by SHA-256;
- synthetic-scope authorizations can never authorize a real BQS obligation; real-BQS authorizations are disabled.
It never runs commands taken from evidence. Trust boundary: integrity and governance only, not mathematical truth.

Usage:
  fvmap_v02r1.py validate --root R [--mode legacy|strict] [--trust FILE --trust-sha256 HEX] [--allow-machine-checked]
  fvmap_v02r1.py generate-preview --root R --out DIR [--mode legacy] [--overlay REL ...]
Exit codes: 0 valid, 1 validation failure, 2 internal error."""
import argparse, hashlib, json, os, re, sys

VERSION = "fvmap-v0.2-r1"
DEFAULT_FV = "research/formal-verification"
CANONICAL = {"obligations": ("research/formal-verification/PROOF-OBLIGATIONS-V0.1.json", "f4669cc41cf941f844c33074df6799cf594ddf5ac764c23e4ca7d48e2b8a1c22"),
             "assumptions": ("research/formal-verification/ASSUMPTION-REGISTRY-V0.1.json", "9cb154ec8a7507f5ded120352f19307c8996b71965e6432c079e5ca608738830"),
             "tcb": ("research/formal-verification/TCB-MAP-V0.1.json", "250e873072964bad1d9305817ee62c81815054392f466c01e8dc0060791966cc")}
REG_FILES = {"obligations": ("PROOF-OBLIGATIONS-V0.1.json", "bqs-fv-proof-obligations/v0.1", "obligations"),
             "assumptions": ("ASSUMPTION-REGISTRY-V0.1.json", "bqs-fv-assumptions/v0.1", "assumptions"),
             "tcb": ("TCB-MAP-V0.1.json", "bqs-fv-tcb/v0.1", "components")}
RECORD_KIND = {"obligations": "obligation", "assumptions": "assumption", "tcb": "tcb"}
STATUSES = ("OPEN", "BLOCKED", "SPECIFIED", "CANDIDATE", "EMPIRICAL", "CITED-THEOREM", "CONDITIONAL-PAPER", "CERTIFIED-NUMERIC", "MACHINE-CHECKED")
CLOSURE_SUPPORT = {"CITED-THEOREM", "CONDITIONAL-PAPER", "CERTIFIED-NUMERIC", "MACHINE-CHECKED"}
EVIDENCE_TYPES = ("document", "literature", "test", "model-run", "numeric-certificate", "review-record", "checker-run")
SELF_CLAIM_KEYS = {"authorized", "approved", "verified", "success", "exit_code", "passed", "result", "status"}
CHECKER_FIELDS = {"artifact_ref", "artifact_sha256", "checker", "checker_version", "provenance", "theorem_id", "invocation", "log_ref", "log_sha256"}
EV_FIELDS = {
    "document": ({"ref", "sha256"}, {"ref", "sha256", "note"}),
    "test": ({"ref", "sha256"}, {"ref", "sha256", "note"}),
    "model-run": ({"ref", "sha256"}, {"ref", "sha256", "output_ref", "output_sha256", "note"}),
    "numeric-certificate": ({"ref", "sha256", "output_ref", "output_sha256"}, {"ref", "sha256", "output_ref", "output_sha256", "note"}),
    "literature": ({"ref", "locator"}, {"ref", "locator", "note", "artifact_ref", "artifact_sha256"}),
    "review-record": ({"ref", "sha256"}, {"ref", "sha256", "note"}),
    "checker-run": (CHECKER_FIELDS, CHECKER_FIELDS | {"note"}),
}
PATH_EV = {"document", "test", "model-run", "numeric-certificate", "review-record"}
ID_RE = {"obligations": re.compile(r"^PO-[A-Z0-9]+(?:-[A-Z0-9]+)*$"), "assumptions": re.compile(r"^A-[A-Z0-9]+(?:-[A-Z0-9]+)*$"),
         "tcb": re.compile(r"^T-[A-Z0-9]+(?:-[A-Z0-9]+)*$")}
SYNTHETIC_ID = re.compile(r"^(?:PO|A|T)-SYN(?:-[A-Z0-9]+)*$")
PO_ID_IN = re.compile(r"(PO-[A-Z0-9]+(?:-[A-Z0-9]+)*)")
HEX64 = re.compile(r"^[0-9a-f]{64}$")
SPEC = {"obligations": ({"id": str, "title": str, "statement": str, "experiment": str, "depends_on": list, "assumptions": list, "evidence": list,
                         "bound_direction": str, "status": str, "remaining_gaps": list, "acceptance_criteria": list}, {"tcb": list}),
        "assumptions": ({"id": str, "statement": str, "type": str}, {"note": str}),
        "tcb": ({"id": str, "component": str, "category": str, "trust_status": str}, {"evidence": str})}
LIST_STR = {"obligations": ("depends_on", "assumptions", "remaining_gaps", "acceptance_criteria", "tcb"), "assumptions": (), "tcb": ()}
SET_REFS = ("depends_on", "assumptions", "tcb")
SEMANTIC_FIELDS = {"title": "SCOPE_CHANGED", "statement": "SCOPE_CHANGED", "experiment": "SCOPE_CHANGED", "bound_direction": "SCOPE_CHANGED",
                   "depends_on": "DEPENDENCY_CHANGED", "assumptions": "ASSUMPTION_SET_CHANGED", "acceptance_criteria": "ACCEPTANCE_CHANGED",
                   "remaining_gaps": "GAPS_CHANGED", "tcb": "TCB_REF_CHANGED"}
REVIEW_SCHEMA = "bqs-fv-review/v0.3"
REVIEW_SPEC = {"schema": str, "po_id": str, "context_digest": str, "artifact_ref": str, "artifact_sha256": str, "reviewer": str, "decision": str, "limitations": list}
REVIEW_DECISIONS = ("ACCEPT", "ACCEPT-WITH-LIMITATIONS", "REJECT")
TRUST_SCHEMA = "bqs-fv-trust/v0.3"
TRUST_SPEC = {"schema": str, "authorized_reviewers": list, "supported_checkers": list, "authorizations": list}
AUTH_SPEC = {"review-authorization": ("po_id", "context_digest", "review_sha256", "reviewer"),
             "promotion-authorization": ("po_id", "from", "to", "context_digest"),
             "machine-check-authorization": ("po_id", "context_digest", "checker_context_digest"),
             "historical-amendment": ("kind", "record_id", "old_digest", "new_digest")}
SCOPES = ("synthetic", "bqs")
BQS_AUTHORIZATION_ENABLED = False   # FV-001-R1: no real BQS review, promotion, amendment or machine-check authorization
PCD_SCHEMA = "bqs-fv-proof-context/v1"; CCD_SCHEMA = "bqs-fv-checker-context/v1"; RD_SCHEMA = "bqs-fv-record/v1"

class StrictJSONError(ValueError):
    def __init__(s, code, detail): super().__init__(detail); s.code = code; s.detail = detail
def _pairs(pairs):
    d = {}
    for k, v in pairs:
        if k in d: raise StrictJSONError("DUPLICATE_JSON_KEY", k)
        d[k] = v
    return d
def _const(name): raise StrictJSONError("NONSTANDARD_JSON", name)
def strict_loads(data): return json.loads(data.decode("utf-8"), object_pairs_hook=_pairs, parse_constant=_const)
def canon(o): return json.dumps(o, sort_keys=True, separators=(",", ":"), ensure_ascii=False, allow_nan=False).encode("utf-8")
def digest(prefix, o): return prefix + hashlib.sha256(canon(o)).hexdigest()
def record_digest(kind, rec): return digest("rd1:", {"schema": RD_SCHEMA, "kind": kind, "record": rec})
def semantic_view(p): return {k: p.get(k, []) if k in ("tcb",) else p.get(k) for k in SEMANTIC_FIELDS}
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
        c.errors = set(); c.gaps = set(); c.labels = {}; c.review_status = {}; c.review_limits = {}; c.mc_status = {}
        c.po = {}; c.A = {}; c.T = {}; c.trust = None; c.base = None; c.pcd = {}; c.ccd = {}; c.cyclic = set()
    def err(c, code, where, detail=""): c.errors.add((code, where, str(detail)))
    def gap(c, code, where, detail=""): c.gaps.add((code, where, str(detail)))
    def resolve(c, ref, where, kind="file", quiet=False):
        def bad(code, d):
            if not quiet: c.err(code, where, d)
            return None
        if not isinstance(ref, str): return bad("SCHEMA_TYPE", "path must be a string")
        if ref == "" or ref != ref.strip() or "\\" in ref or any(ord(ch) < 32 for ch in ref): return bad("PATH_MALFORMED", repr(ref))
        if ref.startswith("/") or ref.startswith("~") or re.match(r"^[A-Za-z]:", ref): return bad("PATH_ABSOLUTE", ref)
        body = ref[:-1] if (kind != "file" and ref.endswith("/")) else ref
        parts = body.split("/")
        if any(p == ".." for p in parts): return bad("PATH_TRAVERSAL", ref)
        if any(p in ("", ".") for p in parts): return bad("PATH_MALFORMED", ref)
        real = os.path.realpath(os.path.join(c.root, *parts))
        if not _within(c.root, real): return bad("PATH_ESCAPE", ref)
        if not {"file": os.path.isfile, "dir": os.path.isdir, "any": os.path.exists}[kind](real): return bad("EVIDENCE_MISSING", ref)
        return real
    def quiet_sha(c, ref):
        real = c.resolve(ref, "", quiet=True)
        return sha256_file(real) if real else None
    def verify_hash(c, real, sha, where):
        if not isinstance(sha, str) or not HEX64.match(sha): c.err("SCHEMA_TYPE", where, "sha256 must be 64 lowercase hex"); return False
        if sha256_file(real) != sha: c.err("HASH_MISMATCH", where, ""); return False
        return True
    def load_json(c, path, where):
        try:
            with open(path, "rb") as f: data = f.read()
            return True, strict_loads(data)
        except StrictJSONError as e: c.err(e.code, where, e.detail)
        except FileNotFoundError: c.err("MISSING_FILE", where, os.path.basename(path))
        except (UnicodeDecodeError, ValueError, RecursionError) as e: c.err("MALFORMED_JSON", where, type(e).__name__)
        except OSError as e: c.err("IO_ERROR", where, type(e).__name__)
        return False, None
    def check_fields(c, rec, req, opt, where):
        if not isinstance(rec, dict): c.err("SCHEMA_TYPE", where, "record must be an object"); return False
        ok = True
        for k, t in sorted(req.items()):
            if k not in rec: c.err("SCHEMA_MISSING_FIELD", where, k); ok = False
            elif not isinstance(rec[k], t) or isinstance(rec[k], bool) or (t is str and rec[k].strip() == ""): c.err("SCHEMA_TYPE", where, f"{k}: non-empty {t.__name__}"); ok = False
        for k, t in sorted(opt.items()):
            if k in rec and not isinstance(rec[k], t): c.err("SCHEMA_TYPE", where, f"{k}: {t.__name__}"); ok = False
        for k in sorted(set(rec) - set(req) - set(opt)): c.err("SCHEMA_UNKNOWN_FIELD", where, k); ok = False
        return ok

    # ---------- baseline (all three historical registries pinned) ----------
    def load_baseline(c, baseline):
        base = {}
        for kind, (path, pin) in sorted(baseline.items()):
            real = c.resolve(path, f"baseline.{kind}") if not os.path.isabs(path) else os.path.realpath(path)
            if real is None: return
            if not os.path.isfile(real): c.err("BASELINE_MISSING", f"baseline.{kind}", ""); return
            if sha256_file(real) != pin: c.err("BASELINE_PIN_MISMATCH", f"baseline.{kind}", "historical registry differs from its pinned SHA-256"); return
            ok, d = c.load_json(real, f"baseline.{kind}")
            if not ok: return
            try: base[kind] = {x["id"]: x for x in d[REG_FILES[kind][2]]}
            except (TypeError, KeyError): c.err("SCHEMA_TYPE", f"baseline.{kind}", ""); return
        c.base = base

    # ---------- operator trust policy (external, pinned) ----------
    def load_trust(c, path, pin):
        if path is None:
            if pin is not None: c.err("USAGE", "trust", "--trust-sha256 without --trust")
            return
        if pin is None: c.err("TRUST_PIN_REQUIRED", "trust", "the operator must pin the trust policy SHA-256"); return
        real = os.path.realpath(path)
        if _within(c.root, real): c.err("TRUST_IN_REPOSITORY", "trust", "trust policy must be outside the repository (symlinks resolved)"); return
        if not os.path.isfile(real): c.err("MISSING_FILE", "trust", ""); return
        if sha256_file(real) != pin: c.err("TRUST_PIN_MISMATCH", "trust", ""); return
        ok, t = c.load_json(real, "trust")
        if not ok: return
        n0 = len(c.errors)
        if isinstance(t, dict) and SELF_CLAIM_KEYS & set(t): c.err("SELF_REPORTED_RESULT", "trust", ",".join(sorted(SELF_CLAIM_KEYS & set(t))))
        if not c.check_fields(t, TRUST_SPEC, {}, "trust"): return
        if t["schema"] != TRUST_SCHEMA: c.err("SCHEMA_VERSION", "trust", t["schema"])
        if not all(isinstance(x, str) and x.strip() for x in t["authorized_reviewers"]): c.err("SCHEMA_TYPE", "trust", "authorized_reviewers")
        for i, x in enumerate(t["supported_checkers"]): c.check_fields(x, {"checker": str, "version": str, "provenance": str}, {}, f"trust.supported_checkers[{i}]")
        seen = set()
        for i, a in enumerate(t["authorizations"]):
            w = f"trust.authorizations[{i}]"
            if not isinstance(a, dict): c.err("SCHEMA_TYPE", w, "object"); continue
            typ = a.get("type")
            if typ not in AUTH_SPEC: c.err("AUTH_TYPE_UNKNOWN", w, repr(typ)); continue
            if not c.check_fields(a, {k: str for k in ("auth_id", "type", "scope") + AUTH_SPEC[typ]}, {}, w): continue
            if a["auth_id"] in seen: c.err("AUTH_DUPLICATE_ID", w, a["auth_id"])
            seen.add(a["auth_id"])
            if a["scope"] not in SCOPES: c.err("SCHEMA_TYPE", w, "scope"); continue
            subject = a.get("po_id", a.get("record_id"))
            if a["scope"] == "bqs" and not BQS_AUTHORIZATION_ENABLED: c.err("BQS_AUTHORIZATION_DISABLED", w, "real BQS authorizations are not permitted in FV-001-R1")
            if a["scope"] == "synthetic" and not SYNTHETIC_ID.match(subject): c.err("SYNTHETIC_SCOPE_VIOLATION", w, f"synthetic authorization cannot apply to {subject}")
            if typ == "historical-amendment" and a["kind"] not in RECORD_KIND.values(): c.err("SCHEMA_TYPE", w, "kind")
        if len(c.errors) == n0: c.trust = t      # fail closed: any defect disables the whole policy
    def auth(c, typ, **kv):
        return bool(c.trust) and any(a["type"] == typ and all(a.get(k) == v for k, v in kv.items()) for a in c.trust["authorizations"])

    # ---------- proof context digest ----------
    def compute_pcd(c, pid):
        if pid in c.pcd: return c.pcd[pid]
        p = c.po[pid]
        deps = [({"id": d, "status": c.po[d]["status"], "context_digest": c.compute_pcd(d)} if d in c.po else {"id": d, "status": None, "context_digest": None})
                for d in sorted(set(p["depends_on"]))]
        ev = []
        for e in p["evidence"]:
            if isinstance(e, dict) and e.get("type") not in ("review-record", "checker-run"):
                item = {"record": e}
                for rk in ("ref", "output_ref", "artifact_ref"):
                    if isinstance(e.get(rk), str): item[rk + "_resolved_sha256"] = c.quiet_sha(e[rk])
                ev.append(item)
        body = {"schema": PCD_SCHEMA, "digest_version": 1,
                "obligation": {"id": pid, "title": p["title"], "statement": p["statement"], "experiment": p["experiment"], "target_status": p["status"],
                               "bound_direction": p["bound_direction"], "acceptance_criteria_seq": p["acceptance_criteria"], "remaining_gaps_seq": p["remaining_gaps"]},
                "assumptions_set": [{"id": a, "record": c.A.get(a)} for a in sorted(set(p["assumptions"]))],
                "tcb_set": [{"id": t, "record": c.T.get(t)} for t in sorted(set(p.get("tcb", [])))],
                "dependencies_set": deps, "evidence_set": sorted(ev, key=canon)}
        c.pcd[pid] = digest("pcd1:", body); return c.pcd[pid]

    # ---------- evidence ----------
    def historical_evidence(c, pid):
        if c.base is None or pid not in c.base["obligations"]: return []
        return [canon(e) for e in c.base["obligations"][pid].get("evidence", [])]
    def check_evidence(c, p):
        pid = p["id"]; types = set(); info = dict(docs={}, review_found=False, review_ok=False, review_artifacts=[], mc_ok=False)
        c.labels[pid] = []; hist = c.historical_evidence(pid)
        for i, e in enumerate(p["evidence"]):
            w = f"{pid}.evidence[{i}]"
            if not isinstance(e, dict): c.err("SCHEMA_TYPE", w, "evidence must be an object"); continue
            t = e.get("type")
            if not isinstance(t, str) or t not in EVIDENCE_TYPES: c.err("EVIDENCE_TYPE_UNKNOWN", w, repr(t)); continue
            exempt = c.mode == "legacy" and t not in ("numeric-certificate", "review-record", "checker-run") and canon(e) in hist
            bad = False
            claims = sorted(SELF_CLAIM_KEYS & set(e))
            if claims: c.err("SELF_REPORTED_RESULT", w, ",".join(claims)); bad = True
            req, allowed = EV_FIELDS[t]
            for k in sorted(set(e) - allowed - {"type"} - SELF_CLAIM_KEYS): c.err("SCHEMA_UNKNOWN_FIELD", w, k); bad = True
            need = ({"ref"} & req) if exempt else req
            missing = sorted(need - set(e))
            for k in missing: c.err("CHECKER_RUN_INCOMPLETE" if t == "checker-run" else "SCHEMA_MISSING_FIELD", w, k); bad = True
            if missing and c.mode == "legacy" and not exempt: c.err("LEGACY_EXEMPTION_DENIED", w, "legacy exemptions apply only to the pinned historical record")
            for k in sorted(set(e) & allowed):
                if not isinstance(e[k], str) or (k != "note" and e[k].strip() == ""): c.err("SCHEMA_TYPE", w, f"{k}: non-empty str" if k != "note" else "note: str"); bad = True
            if exempt and t == "literature" and "locator" not in e: c.gap("LITERATURE_LOCATOR_MISSING", w, "")
            if bad:
                if t in PATH_EV and isinstance(e.get("ref"), str) and not exempt: c.resolve(e["ref"], w)
                continue
            if getattr(c, "_ev_" + t.replace("-", "_"))(p, e, w, info, exempt): types.add(t)
        return types, info
    def _path(c, p, e, w, info, exempt, t):
        ref = e["ref"]
        if exempt and "sha256" not in e:
            tok = ref.split(";")[0].split(" ")[0]
            if "/" not in tok:
                c.labels[p["id"]].append((t, ref, "LEGACY-DESCRIPTIVE (historical, authenticated by pinned baseline)")); c.gap("LEGACY_DESCRIPTIVE_REF", w, ref); return True
            if c.resolve(tok, w, kind="any") is None: return False
            c.labels[p["id"]].append((t, tok, "LEGACY-UNHASHED (historical, authenticated by pinned baseline)")); c.gap("LEGACY_UNHASHED", w, tok)
        else:
            real = c.resolve(ref, w)
            if real is None or not c.verify_hash(real, e["sha256"], w): return False
            c.labels[p["id"]].append((t, ref, "HASH-VERIFIED"))
            if t == "document": info["docs"][ref] = real
        if ("output_ref" in e) != ("output_sha256" in e): c.err("SCHEMA_MISSING_FIELD", w, "output_ref/output_sha256 together"); return False
        if "output_ref" in e:
            o = c.resolve(e["output_ref"], w + ".output_ref")
            if o is None or not c.verify_hash(o, e["output_sha256"], w + ".output_ref"): return False
        return True
    def _ev_document(c, p, e, w, info, x): return c._path(p, e, w, info, x, "document")
    def _ev_test(c, p, e, w, info, x): return c._path(p, e, w, info, x, "test")
    def _ev_model_run(c, p, e, w, info, x): return c._path(p, e, w, info, x, "model-run")
    def _ev_numeric_certificate(c, p, e, w, info, x): return c._path(p, e, w, info, x, "numeric-certificate")
    def _ev_literature(c, p, e, w, info, x):
        if ("artifact_ref" in e) != ("artifact_sha256" in e): c.err("SCHEMA_MISSING_FIELD", w, "artifact_ref/artifact_sha256 together"); return False
        if "artifact_ref" in e:
            a = c.resolve(e["artifact_ref"], w + ".artifact_ref")
            if a is None or not c.verify_hash(a, e["artifact_sha256"], w + ".artifact_ref"): return False
        c.labels[p["id"]].append(("literature", e["ref"], "LITERATURE-CITED" + ("-PINNED" if "artifact_ref" in e else "") + (" (historical)" if x else "")))
        return True
    def _ev_review_record(c, p, e, w, info, x):
        pid = p["id"]; real = c.resolve(e["ref"], w)
        if real is None or not c.verify_hash(real, e["sha256"], w): return False
        ok, r = c.load_json(real, w)
        if not ok: return False
        if isinstance(r, dict) and SELF_CLAIM_KEYS & set(r): c.err("SELF_REPORTED_RESULT", w, ",".join(sorted(SELF_CLAIM_KEYS & set(r))))
        if not c.check_fields(r, REVIEW_SPEC, {}, w + ":review"): return False
        info["review_found"] = True; good = True
        if r["schema"] != REVIEW_SCHEMA: c.err("SCHEMA_VERSION", w, r["schema"]); good = False
        if r["po_id"] != pid: c.err("REVIEW_WRONG_OBLIGATION", w, r["po_id"]); good = False
        pcd = c.pcd.get(pid)
        if pcd is None: c.err("CONTEXT_UNAVAILABLE", w, "no proof context digest (cycle or invalid record)"); good = False
        elif r["context_digest"] != pcd: c.err("REVIEW_CONTEXT_STALE", w, "review is bound to a different proof context"); good = False
        if r["decision"] not in REVIEW_DECISIONS: c.err("SCHEMA_TYPE", w, "decision"); good = False
        elif r["decision"] == "REJECT": c.err("REVIEW_REJECTED", w, ""); good = False
        if not r["limitations"] or not all(isinstance(s, str) and s.strip() for s in r["limitations"]): c.err("SCHEMA_TYPE", w, "limitations: non-empty list of non-empty strings"); good = False
        else:
            for s in r["limitations"]:
                if s not in p["remaining_gaps"]: c.err("REVIEWED_LIMITATION_REMOVED", w, s); good = False
            c.review_limits[pid] = sorted(set(c.review_limits.get(pid, [])) | set(r["limitations"]))
        art = c.resolve(r["artifact_ref"], w + ":artifact_ref")
        if art is None: good = False
        elif not HEX64.match(r["artifact_sha256"]) or sha256_file(art) != r["artifact_sha256"]: c.err("REVIEW_STALE_ARTIFACT", w, r["artifact_ref"]); good = False
        info["review_artifacts"].append(r["artifact_ref"])
        authorized = bool(c.trust) and r["reviewer"] in c.trust["authorized_reviewers"] and c.auth("review-authorization", po_id=pid, context_digest=pcd, review_sha256=e["sha256"], reviewer=r["reviewer"])
        if not authorized and c.auth("review-authorization", po_id=pid, review_sha256=e["sha256"]): c.err("AUTH_CONTEXT_STALE", w, "review authorization bound to a different context")
        c.review_status[pid] = "AUTHORIZED-RECORD" if (good and authorized) else ("RECORDED-UNAUTHORIZED" if good else "INVALID")
        if good and authorized: info["review_ok"] = True
        c.labels[pid].append(("review-record", e["ref"], c.review_status[pid]))
        return good
    def _ev_checker_run(c, p, e, w, info, x):
        pid = p["id"]; good = True
        for rk, hk in (("artifact_ref", "artifact_sha256"), ("log_ref", "log_sha256")):
            real = c.resolve(e[rk], f"{w}.{rk}")
            if real is None or not c.verify_hash(real, e[hk], f"{w}.{rk}"): good = False
        if not (c.trust and {"checker": e["checker"], "version": e["checker_version"], "provenance": e["provenance"]} in c.trust["supported_checkers"]):
            c.err("CHECKER_UNSUPPORTED", w, f"{e['checker']} {e['checker_version']} (provenance bound)"); good = False
        pcd = c.pcd.get(pid)
        if pcd is None: c.err("CONTEXT_UNAVAILABLE", w, ""); good = False; ccd = None
        else:
            ccd = digest("ccd1:", {"schema": CCD_SCHEMA, "digest_version": 1, "po_id": pid, "context_digest": pcd,
                                   **{k: e[k] for k in sorted(CHECKER_FIELDS)}})
            c.ccd[pid] = ccd
        if ccd and not c.auth("machine-check-authorization", po_id=pid, context_digest=pcd, checker_context_digest=ccd):
            c.err("MACHINE_CHECK_AUTH_STALE" if c.auth("machine-check-authorization", po_id=pid) else "CHECKER_RUN_UNVERIFIED", w,
                  "no machine-check authorization bound to this proof and checker context"); good = False
        c.mc_status[pid] = "VERIFIED-RECORD" if good else "UNVERIFIED"
        c.labels[pid].append(("checker-run", e["artifact_ref"], c.mc_status[pid] + " (invocation not executed)"))
        if good: info["mc_ok"] = True
        return good

    def status_rules(c, p, types, info):
        s = p["status"]; pid = p["id"]
        if s != "OPEN" and not types: c.err("STATUS_EVIDENCE_MISSING", pid, f"{s} needs valid evidence")
        if s not in ("OPEN", "BLOCKED", "EMPIRICAL") and types and not (types - {"test"}): c.err("TEST_ONLY_PROMOTION", pid, f"tests cannot support {s}")
        if s == "EMPIRICAL" and "test" not in types: c.err("STATUS_EVIDENCE_MISSING", pid, "EMPIRICAL needs tests")
        if s == "CITED-THEOREM" and "literature" not in types: c.err("STATUS_EVIDENCE_MISSING", pid, "CITED-THEOREM needs literature")
        if s == "CERTIFIED-NUMERIC" and not ({"model-run", "numeric-certificate"} & types): c.err("STATUS_EVIDENCE_MISSING", pid, "CERTIFIED-NUMERIC needs a model run or certificate")
        if s == "CONDITIONAL-PAPER":
            if "document" not in types: c.err("STATUS_EVIDENCE_MISSING", pid, "hashed proof document required")
            if not p["assumptions"]: c.err("CONDITIONAL_WITHOUT_ASSUMPTIONS", pid, "")
            if not info["review_found"]: c.err("REVIEW_MISSING", pid, "independent review record required")
            elif not info["review_ok"]: c.err("REVIEW_NOT_AUTHORIZED", pid, "")
            for a in info["review_artifacts"]:
                if a not in info["docs"]: c.err("REVIEW_ARTIFACT_NOT_EVIDENCE", pid, a)
        if s == "MACHINE-CHECKED":
            if not info["mc_ok"]: c.err("MACHINE_CHECK_UNVERIFIED", pid, "")
            if not (c.allow_mc and SYNTHETIC_ID.match(pid)): c.err("MACHINE_CHECK_FROZEN", pid, "MACHINE-CHECKED is not authorized for BQS obligations")
        if s in CLOSURE_SUPPORT:
            for d in p["depends_on"]:
                if d in c.po and c.po[d]["status"] not in CLOSURE_SUPPORT: c.err("UNSUPPORTED_CLOSURE", pid, f"depends on {d} ({c.po[d]['status']})")
        if s != "MACHINE-CHECKED" and not p["remaining_gaps"]: c.err("MISSING_GAPS", pid, "")

    def governance(c, valid):
        if c.base is None: return
        for pid in sorted(c.po):
            p = c.po[pid]; bp = c.base["obligations"].get(pid); pcd = c.pcd.get(pid)
            if bp is None:
                if p["status"] != "OPEN":
                    if c.mode == "legacy": c.err("LEGACY_STATUS_CHANGED", pid, f"new obligation with status {p['status']}")
                    elif not (pcd and c.auth("promotion-authorization", po_id=pid, **{"from": "NEW", "to": p["status"]}, context_digest=pcd)): c.err("UNAUTHORIZED_PROMOTION", pid, f"NEW -> {p['status']}")
                continue
            new, old = semantic_view(p), semantic_view(bp)
            if new != old:
                amended = c.mode == "strict" and c.auth("historical-amendment", kind="obligation", record_id=pid, old_digest=record_digest("obligation", old), new_digest=record_digest("obligation", new))
                if not amended:
                    for k, code in SEMANTIC_FIELDS.items():
                        if new[k] != old[k]: c.err(code, pid, f"historical field '{k}' changed without authorization")
                    if c.mode == "legacy": c.err("LEGACY_RECORD_MODIFIED", pid, "historical records are immutable in legacy mode")
            cur = [canon(e) if isinstance(e, (dict, list, str)) else repr(e) for e in p["evidence"]]
            for h in c.historical_evidence(pid):
                if h in cur: cur.remove(h)
                else: c.err("HISTORICAL_EVIDENCE_REMOVED", pid, "a pinned historical evidence item is missing or modified")
            if cur and c.mode == "legacy": c.err("LEGACY_RECORD_MODIFIED", pid, "evidence added to a historical record in legacy mode")
            if p["status"] != bp.get("status"):
                if c.mode == "legacy": c.err("LEGACY_STATUS_CHANGED", pid, f"{bp.get('status')} -> {p['status']}")
                elif not (pcd and c.auth("promotion-authorization", po_id=pid, **{"from": bp.get("status"), "to": p["status"]}, context_digest=pcd)):
                    stale = c.auth("promotion-authorization", po_id=pid, **{"from": bp.get("status"), "to": p["status"]})
                    c.err("UNAUTHORIZED_PROMOTION", pid, f"{bp.get('status')} -> {p['status']}" + (" (authorization bound to a stale context)" if stale else ""))
                    if stale: c.err("AUTH_CONTEXT_STALE", pid, "promotion authorization bound to a different context")
        for pid in sorted(set(c.base["obligations"]) - set(c.po)): c.err("OBLIGATION_REMOVED", pid, "")
        for kind, code in (("assumptions", "ASSUMPTION_MODIFIED"), ("tcb", "TCB_MODIFIED")):
            cur = {}
            for r in valid[kind]: cur.setdefault(r["id"], r)
            rk = RECORD_KIND[kind]
            for i, old in sorted(c.base[kind].items()):
                if i not in cur: c.err(code.replace("MODIFIED", "REMOVED"), i, "historical record removed"); continue
                if cur[i] != old and not (c.mode == "strict" and c.auth("historical-amendment", kind=rk, record_id=i, old_digest=record_digest(rk, old), new_digest=record_digest(rk, cur[i]))):
                    c.err(code, i, "historical record content changed without authorization")

def validate(root, mode="strict", fv_rel=DEFAULT_FV, trust=None, trust_sha256=None, baseline=None, allow_mc=False, docs=None):
    c = Ctx(root, mode, allow_mc)
    fv_real = c.resolve(fv_rel, "fv_dir", kind="dir")
    if fv_real is None: return c
    c.load_baseline(baseline or CANONICAL)
    c.load_trust(trust, trust_sha256)
    if docs is None:
        docs = {}
        for kind, (fn, _, _) in REG_FILES.items():
            real = c.resolve(f"{fv_rel.rstrip('/')}/{fn}", fn)
            if real is None: continue
            ok, d = c.load_json(real, fn)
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
                    if k in r and not all(isinstance(x, str) and x.strip() for x in r[k]): c.err("SCHEMA_TYPE", where, f"{k}: list of non-empty strings"); ok = False
                for k in SET_REFS:
                    if ok and kind == "obligations" and k in r and len(set(r[k])) != len(r[k]): c.err("DUPLICATE_REFERENCE", where, k); ok = False
            if rid is not None:
                ids.append(rid)
                if not ID_RE[kind].match(rid): c.err("INVALID_ID", where, rid); ok = False
            if ok: valid[kind].append(r)
    for i in sorted({x for x in ids if ids.count(x) > 1}): c.err("DUPLICATE_ID", i, "")
    for p in valid["obligations"]: c.po.setdefault(p["id"], p)
    for a in valid["assumptions"]: c.A.setdefault(a["id"], a)
    for t in valid["tcb"]: c.T.setdefault(t["id"], t)
    for pid in sorted(c.po):
        p = c.po[pid]
        for d in p["depends_on"]:
            if d not in c.po: c.err("UNKNOWN_DEPENDENCY", pid, d)
        for a in p["assumptions"]:
            if a not in c.A: c.err("UNKNOWN_ASSUMPTION", pid, a)
        for t in p.get("tcb", []):
            if t not in c.T: c.err("UNKNOWN_TCB", pid, t)
    state, in_cycle = {}, set()
    for start in sorted(c.po):
        if state.get(start): continue
        stack = [(start, iter(sorted(c.po[start]["depends_on"])))]; path = [start]; state[start] = 1
        while stack:
            n, it = stack[-1]; nxt = next(it, None)
            if nxt is None: state[n] = 2; stack.pop(); path.pop(); continue
            if nxt not in c.po or state.get(nxt) == 2: continue
            if state.get(nxt) == 1:
                cyc = path[path.index(nxt):]; in_cycle |= set(cyc); c.err("DEPENDENCY_CYCLE", nxt, " -> ".join(cyc + [nxt])); continue
            state[nxt] = 1; stack.append((nxt, iter(sorted(c.po[nxt]["depends_on"])))); path.append(nxt)
    c.cyclic = set(in_cycle); changed = True
    while changed:
        changed = False
        for pid in c.po:
            if pid not in c.cyclic and any(d in c.cyclic for d in c.po[pid]["depends_on"]): c.cyclic.add(pid); changed = True
    for pid in sorted(c.po):
        if pid not in c.cyclic: c.compute_pcd(pid)
    for pid in sorted(c.po):
        p = c.po[pid]
        if p["status"] not in STATUSES: c.err("INVALID_STATUS", pid, p["status"]); continue
        types, info = c.check_evidence(p)
        c.status_rules(p, types, info)
    c.governance(valid)
    return c

def report(c):
    return {"tool": VERSION, "mode": c.mode, "valid": not c.errors,
            "errors": [dict(code=a, where=b, detail=d) for a, b, d in sorted(c.errors)],
            "qualification_gaps": [dict(code=a, where=b, detail=d) for a, b, d in sorted(c.gaps)]}

HEADLINE = ["Restricted A1-R: conditional analytical qualification.", "Full BQS: QSEC128-NOT-ESTABLISHED."]
LIMITATIONS = [
    "This preview is not a machine-verified cryptographic proof. Validator acceptance checks evidence integrity, semantic integrity and authorization binding only.",
    "Canonical statuses are those of the pinned V0.1 registries (obligations, assumptions, TCB); none were changed.",
    "Proof Context Digests identify the exact qualification context; a digest does not establish mathematical correctness.",
    "Legacy evidence is accepted only where it equals the pinned historical record, and is labelled LEGACY-UNHASHED or LEGACY-DESCRIPTIVE, not verified.",
    "CITED-THEOREM does not discharge a BQS-specific obligation; CERTIFIED-NUMERIC does not establish its underlying theorem; EMPIRICAL is not proof.",
    "Proposed CP2F and CP3A dispositions are shown as proposals only and are not merged.",
]
def build_preview(c, strict, overlays):
    by_po = {}
    for code, where, _ in strict.errors | strict.gaps:
        m = PO_ID_IN.match(where)
        if m: by_po.setdefault(m.group(1), set()).add(code)
    nodes = []
    for pid in sorted(c.po):
        p = c.po[pid]
        impl = [f"{t}: {c.T[t]['trust_status']}" for t in p.get("tcb", []) if t in c.T] or ["not assessed"]
        if p["status"] == "EMPIRICAL": impl = ["EMPIRICAL (tests only; not proof)"] + impl
        nodes.append(dict(id=pid, title=p["title"], canonical_status=p["status"], proof_context_digest=c.pcd.get(pid, "unavailable"),
                          statement_sha256=sha256_text(p["statement"]), experiment=p["experiment"], assumptions=sorted(p["assumptions"]),
                          depends_on=sorted(p["depends_on"]), tcb=sorted(p.get("tcb", [])),
                          evidence=[dict(type=a, ref=b, qualification=q) for a, b, q in sorted(c.labels.get(pid, []))],
                          review_status=c.review_status.get(pid, "NONE"), review_limitations=c.review_limits.get(pid, []),
                          machine_check_status=c.mc_status.get(pid, "NONE"), remaining_gaps=p["remaining_gaps"], implementation_assurance=impl,
                          unresolved=p["status"] not in CLOSURE_SUPPORT, strict_mode_findings=sorted(by_po.get(pid, set()))))
    from collections import Counter
    return dict(schema="bqs-fv-verification-map-preview/v0.2-r1", generator=VERSION, validation_mode=c.mode, context_digest_scheme=PCD_SCHEMA,
                baseline={k: dict(ref=v[0], sha256=v[1]) for k, v in sorted(CANONICAL.items())}, headline=HEADLINE,
                machine_checked_bqs_proof_count=sum(1 for p in c.po.values() if p["status"] == "MACHINE-CHECKED"),
                status_summary=dict(sorted(Counter(p["status"] for p in c.po.values()).items())), nodes=nodes,
                unresolved_obligations=[n["id"] for n in nodes if n["unresolved"]],
                edges=[dict(src=p, dst=d) for p in sorted(c.po) for d in sorted(c.po[p]["depends_on"])],
                assumptions=[dict(id=a["id"], type=a["type"], statement=a["statement"], record_digest=record_digest("assumption", a),
                                  used_by=sorted(p for p in c.po if a["id"] in c.po[p]["assumptions"])) for a in sorted(c.A.values(), key=lambda a: a["id"])],
                tcb=[dict(id=t["id"], component=t["component"], category=t["category"], trust_status=t["trust_status"], evidence=t.get("evidence", ""),
                          evidence_qualification="LEGACY-DESCRIPTIVE", record_digest=record_digest("tcb", t)) for t in sorted(c.T.values(), key=lambda t: t["id"])],
                proposed_overlays=overlays, limitations=LIMITATIONS)
def render_md(m):
    esc = lambda s: str(s).replace("|", "\\|").replace("\n", " ")
    L = ["# BQS Verification Map V0.2-R1 — PREVIEW (generated by fvmap_v02r1.py; do not edit)", "", "**" + m["headline"][0] + "**", "", "**" + m["headline"][1] + "**", "",
         f"Machine-checked BQS proof count: **{m['machine_checked_bqs_proof_count']}**. This preview is **not** a machine-verified cryptographic proof.", "",
         f"Validation mode: {m['validation_mode']}. Context digest scheme: `{m['context_digest_scheme']}`.", "", "Pinned historical registries:", ""]
    L += [f"- `{v['ref']}` — `{v['sha256']}`" for k, v in m["baseline"].items()]
    L += ["", "## Limitations", ""] + [f"- {x}" for x in m["limitations"]]
    L += ["", "Status summary (canonical, unchanged): " + ", ".join(f"{k} {v}" for k, v in m["status_summary"].items()), "",
          "Unresolved obligations: " + ", ".join(m["unresolved_obligations"]), "", "## Obligations", "",
          "| ID | Canonical status | Proof context digest | Assumptions | Depends on | Evidence (qualification) | Review / limitations | Machine check | Implementation assurance | Strict-mode findings | Remaining gaps |",
          "|---|---|---|---|---|---|---|---|---|---|---|"]
    for n in m["nodes"]:
        ev = "; ".join(f"{e['type']}: {e['ref']} [{e['qualification']}]" for e in n["evidence"]) or "—"
        rv = n["review_status"] + (" — " + "; ".join(n["review_limitations"]) if n["review_limitations"] else "")
        L.append("| " + " | ".join(esc(x) for x in [n["id"], n["canonical_status"], "`" + n["proof_context_digest"] + "`", ", ".join(n["assumptions"]) or "—",
                 ", ".join(n["depends_on"]) or "—", ev, rv, n["machine_check_status"], "; ".join(n["implementation_assurance"]), ", ".join(n["strict_mode_findings"]) or "—",
                 "; ".join(n["remaining_gaps"])]) + " |")
    L += ["", "## Dependencies", "", "```mermaid", "flowchart BT"] + [f"    {e['src'].replace('-', '_')} --> {e['dst'].replace('-', '_')}" for e in m["edges"]] + ["```", "",
          "## Assumptions", "", "| ID | Type | Statement | Record digest | Used by |", "|---|---|---|---|---|"]
    L += [f"| {a['id']} | {esc(a['type'])} | {esc(a['statement'])} | `{a['record_digest']}` | {', '.join(a['used_by']) or '—'} |" for a in m["assumptions"]]
    L += ["", "## Trusted computing base", "", "| ID | Component | Category | Trust status | Evidence (qualification) | Record digest |", "|---|---|---|---|---|---|"]
    L += [f"| {t['id']} | {esc(t['component'])} | {esc(t['category'])} | {esc(t['trust_status'])} | {esc(t['evidence'])} [{t['evidence_qualification']}] | `{t['record_digest']}` |" for t in m["tcb"]]
    L += ["", "## Proposed disposition overlays (PROPOSED — NOT MERGED)", "", "| Overlay | SHA-256 | State |", "|---|---|---|"]
    L += [f"| `{o['ref']}` | `{o['sha256']}` | {o['state']} |" for o in m["proposed_overlays"]]
    return "\n".join(L) + "\n"

def main(argv):
    ap = argparse.ArgumentParser(prog="fvmap_v02r1.py")
    ap.add_argument("command", choices=["validate", "generate-preview"])
    ap.add_argument("--root", required=True); ap.add_argument("--mode", choices=["legacy", "strict"], default="strict")
    ap.add_argument("--fv-dir", default=DEFAULT_FV); ap.add_argument("--trust"); ap.add_argument("--trust-sha256")
    ap.add_argument("--allow-machine-checked", action="store_true"); ap.add_argument("--out"); ap.add_argument("--overlay", action="append", default=[])
    a = ap.parse_args(argv)
    c = validate(a.root, a.mode, a.fv_dir, a.trust, a.trust_sha256, None, a.allow_machine_checked)
    if a.command == "validate" or c.errors:
        print(json.dumps(report(c), indent=1, sort_keys=True, ensure_ascii=False)); return 0 if not c.errors else 1
    if not a.out: print(json.dumps({"tool": VERSION, "valid": False, "errors": [{"code": "USAGE", "where": "out", "detail": "--out required"}]})); return 1
    strict = validate(a.root, "strict", a.fv_dir, a.trust, a.trust_sha256, None, a.allow_machine_checked)
    overlays = []
    for ref in sorted(a.overlay):
        real = c.resolve(ref, "overlay")
        if real is not None: overlays.append(dict(ref=ref, sha256=sha256_file(real), state="PROPOSED-NOT-MERGED"))
    if c.errors: print(json.dumps(report(c), indent=1, sort_keys=True, ensure_ascii=False)); return 1
    m = build_preview(c, strict, overlays)
    js = json.dumps(m, indent=1, sort_keys=True, ensure_ascii=False) + "\n"; md = render_md(m)
    os.makedirs(a.out, exist_ok=True)
    with open(os.path.join(a.out, "VERIFICATION-MAP-V0.2-R1-PREVIEW.json"), "w", encoding="utf-8") as f: f.write(js)
    with open(os.path.join(a.out, "VERIFICATION-MAP-V0.2-R1-PREVIEW.md"), "w", encoding="utf-8") as f: f.write(md)
    print(json.dumps({"tool": VERSION, "generated": True, "machine_checked_bqs_proof_count": m["machine_checked_bqs_proof_count"], "status_summary": m["status_summary"]}, sort_keys=True))
    return 0

if __name__ == "__main__":
    try: sys.exit(main(sys.argv[1:]))
    except SystemExit: raise
    except Exception as e:
        print(json.dumps({"tool": VERSION, "valid": False, "errors": [{"code": "INTERNAL_ERROR", "where": "", "detail": type(e).__name__}]})); sys.exit(2)
