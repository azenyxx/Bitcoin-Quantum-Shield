#!/usr/bin/env python3
"""FV-001 regression suite (standard library only). Every result is computed; any failure gives exit code 1.
Usage: python3 -I test_fvmap_v02.py <repo_root>
Part A: the original ten selftests of the historical validator (run unchanged).
Part B: reproduction of supervisor defects FV-F01..F04 on the historical validator, then remediation in v0.2.
Part C: the original ten cases ported to v0.2.   Part D: new negative tests.   Part E: positive controls.
Part F: canonical registry, governance, determinism and safety checks.
Negative fixtures are synthetic temporary files; no system file is read."""
import copy, hashlib, importlib.util, json, os, subprocess, sys, tempfile
R = os.path.realpath(sys.argv[1]); HERE = os.path.dirname(os.path.realpath(__file__))
OLD = os.path.join(R, "research/formal-verification/tools/fvmap.py"); NEW = os.path.join(HERE, "fvmap_v02.py"); FVD = os.path.join(R, "research/formal-verification")
def load(name, path):
    s = importlib.util.spec_from_file_location(name, path); m = importlib.util.module_from_spec(s); s.loader.exec_module(m); return m
old = load("fvmap_old", OLD); M = load("fvmap_v02", NEW); old.ROOT = R
counts = {}; fails = []
def rec(part, name, ok, info=""):
    counts.setdefault(part, [0, 0]); counts[part][0] += 1; counts[part][1] += bool(ok)
    print(f"{'PASS' if ok else 'FAIL'} [{part}] {name}" + (f"  ({info})" if info else "")); ok or fails.append(f"[{part}] {name}")
codes = lambda c: sorted({e[0] for e in c.errors})
def expect(part, name, c, code): ok = code in codes(c); rec(part, name, ok, f"expected {code}; got {','.join(codes(c)) or 'none'}")
def clean(part, name, c): rec(part, name, not c.errors, ",".join(codes(c)) or "no errors")
canon = {k: json.load(open(os.path.join(FVD, fn), encoding="utf-8")) for k, (fn, _, _) in M.REG_FILES.items()}
def cdocs(): return copy.deepcopy(canon)
g = lambda d, i: next(p for p in d["obligations"]["obligations"] if p["id"] == i)
def ndocs(d, mode="legacy"): return M.validate(R, mode, docs=d)
# ---------------- Part A ----------------
r = subprocess.run([sys.executable, "-I", OLD, "selftest", FVD], capture_output=True, text=True)
lines = [l for l in r.stdout.splitlines() if l.startswith(("PASS ", "FAIL "))]
for l in lines: rec("A-original", l[5:], l.startswith("PASS "))
rec("A-original", "historical selftest exit code 0 and exactly 10 cases", r.returncode == 0 and len(lines) == 10, f"rc={r.returncode}, cases={len(lines)}")
# ---------------- Part B ----------------
base_old = old.validate(canon["obligations"]["obligations"], canon["assumptions"]["assumptions"], canon["tcb"]["components"])
rec("B-repro", "historical validator: canonical baseline has no errors", base_old == [], str(base_old))
outside = tempfile.mkdtemp(prefix="fv001-outside-"); secret = os.path.join(outside, "synthetic-outside.txt"); open(secret, "w").write("synthetic file outside the repository\n")
TGT = "PO-OBJ-001"  # no dependencies, so only the mutated evidence decides
defects = {
  "FV-F01 fabricated checker-run": (dict(status="MACHINE-CHECKED", evidence=[{"type": "checker-run", "command": "false", "artifact": "not-a-real-proof", "checker": "invented"}]), "CHECKER_RUN_INCOMPLETE"),
  "FV-F02 CONDITIONAL-PAPER without review": (dict(status="CONDITIONAL-PAPER"), "REVIEW_MISSING"),
  "FV-F03 unknown evidence type": (dict(status="CONDITIONAL-PAPER", evidence=[{"type": "invented"}]), "EVIDENCE_TYPE_UNKNOWN"),
  "FV-F04 absolute path outside repository": (dict(evidence=[{"type": "document", "ref": secret, "note": ""}]), "PATH_ABSOLUTE"),
}
for name, (upd, code) in defects.items():
    d = cdocs(); g(d, TGT).update(copy.deepcopy(upd))
    e_old = [x for x in old.validate(d["obligations"]["obligations"], d["assumptions"]["assumptions"], d["tcb"]["components"]) if TGT in x]
    rec("B-repro", f"{name}: historical validator ACCEPTS (defect reproduced)", e_old == [], "; ".join(e_old) or "accepted")
    for mode in ("legacy", "strict"): expect("B-fixed", f"{name}: v0.2 rejects ({mode})", ndocs(copy.deepcopy(d), mode), code)
# ---------------- Part C ----------------
ported = [
  ("duplicate id", lambda d: d["obligations"]["obligations"].append(copy.deepcopy(d["obligations"]["obligations"][0])), "DUPLICATE_ID"),
  ("missing dependency target", lambda d: g(d, "PO-A1-002")["depends_on"].append("PO-NOPE-999"), "UNKNOWN_DEPENDENCY"),
  ("unknown assumption", lambda d: g(d, "PO-H320-003")["assumptions"].append("A-NOPE"), "UNKNOWN_ASSUMPTION"),
  ("machine-checked without checker run", lambda d: g(d, "PO-SIG-005").update(status="MACHINE-CHECKED"), "MACHINE_CHECK_UNVERIFIED"),
  ("tests promote to proof", lambda d: g(d, "PO-IMPL-001").update(status="CONDITIONAL-PAPER"), "TEST_ONLY_PROMOTION"),
  ("closure over open dependency", lambda d: g(d, "PO-H320-004").update(status="CONDITIONAL-PAPER"), "UNSUPPORTED_CLOSURE"),
  ("missing evidence", lambda d: g(d, "PO-FORS-001").update(evidence=[]), "STATUS_EVIDENCE_MISSING"),
  ("dependency cycle", lambda d: g(d, "PO-H320-001")["depends_on"].append("PO-H320-005"), "DEPENDENCY_CYCLE"),
  ("unknown TCB ref", lambda d: g(d, "PO-BIND-001")["tcb"].append("T-NOPE"), "UNKNOWN_TCB"),
  ("evidence file missing", lambda d: g(d, "PO-IMPL-001")["evidence"].append(dict(type="test", ref="tests/does-not-exist.txt")), "EVIDENCE_MISSING"),
]
for name, mut, code in ported:
    d = cdocs(); mut(d); expect("C-ported", name, ndocs(d), code)
# ---------------- synthetic fixture ----------------
def w(p, s, mode="w"):
    os.makedirs(os.path.dirname(p), exist_ok=True)
    with open(p, mode) as f: f.write(s)
def sh(p): return hashlib.sha256(open(p, "rb").read()).hexdigest()
class Fx:
    def __init__(f):
        f.base = tempfile.mkdtemp(prefix="fv001-fx-"); f.root = os.path.join(f.base, "repo"); f.fv = os.path.join(f.root, "research/formal-verification")
        for rel, txt in [("proofs/p1.md", "synthetic proof one\n"), ("proofs/p2.md", "synthetic proof two\n"), ("tests/t1.txt", "synthetic test\n"),
                         ("logs/check.log", "synthetic checker log\n"), ("proofs/thm.v", "synthetic checker artifact\n")]: w(os.path.join(f.root, rel), txt)
        os.symlink(secret, os.path.join(f.root, "proofs/link.md"))
        f.A = {"schema": "bqs-fv-assumptions/v0.1", "assumptions": [{"id": "A-X", "statement": "synthetic", "type": "synthetic"}, {"id": "A-Y", "statement": "synthetic", "type": "synthetic"}]}
        f.T = {"schema": "bqs-fv-tcb/v0.1", "components": [{"id": "T-X", "component": "synthetic", "category": "synthetic", "trust_status": "synthetic"}]}
        f.P = {"schema": "bqs-fv-proof-obligations/v0.1", "obligations": [f.po("PO-SYN-001", "OPEN", []), f.po("PO-SYN-002", "SPECIFIED", [f.doc("proofs/p1.md")]),
                                                                         f.po("PO-SYN-003", "CANDIDATE", [f.doc("proofs/p2.md")])]}
        f.bl = os.path.join(f.base, "baseline.json"); w(f.bl, json.dumps(f.P)); f.bsha = sh(f.bl)
    def po(f, i, s, ev, deps=None): return dict(id=i, title="synthetic", statement=f"synthetic statement {i}", experiment="SYN", depends_on=deps or [], assumptions=["A-X"],
                                                 evidence=ev, bound_direction="n/a", status=s, remaining_gaps=["synthetic gap"], acceptance_criteria=["synthetic"], tcb=["T-X"])
    def doc(f, ref, t="document"): return {"type": t, "ref": ref, "sha256": sh(os.path.join(f.root, ref))}
    def review(f, po_id="PO-SYN-003", artifact="proofs/p2.md", extra=None, name="reviews/r1.json"):
        r = dict(schema="bqs-fv-review/v0.2", po_id=po_id, statement_sha256=M.sha256_text("synthetic statement PO-SYN-003"), experiment="SYN", assumptions=["A-X"],
                 artifact_ref=artifact, artifact_sha256=sh(os.path.join(f.root, artifact)), reviewer="reviewer:synthetic-1", decision="ACCEPT-WITH-LIMITATIONS", limitations=["synthetic"])
        r.update(extra or {}); p = os.path.join(f.root, name); w(p, json.dumps(r)); return {"type": "review-record", "ref": name, "sha256": sh(p)}
    def checker(f, **over):
        e = dict(type="checker-run", artifact_ref="proofs/thm.v", artifact_sha256=sh(os.path.join(f.root, "proofs/thm.v")), checker="synthchk", checker_version="1.0",
                 provenance="synthetic", theorem_id="thm_syn", invocation="synthchk proofs/thm.v", log_ref="logs/check.log", log_sha256=sh(os.path.join(f.root, "logs/check.log")),
                 verification_record_id="VR-1"); e.update(over); return e
    def trust(f, reviews=(), promos=(), checkers=(), records=()):
        return dict(schema="bqs-fv-trust/v0.2", authorized_reviewers=["reviewer:synthetic-1"], authorized_reviews=list(reviews), supported_checkers=list(checkers),
                    verification_records=list(records), authorized_promotions=list(promos))
    def promo(f, pid, frm, to): return dict(po_id=pid, **{"from": frm, "to": to}, statement_sha256=M.sha256_text(f"synthetic statement {pid}"))
    def run(f, P=None, trust=None, mode="strict", allow_mc=False, trust_path=None, raw=None):
        w(os.path.join(f.fv, "ASSUMPTION-REGISTRY-V0.1.json"), json.dumps(f.A)); w(os.path.join(f.fv, "TCB-MAP-V0.1.json"), json.dumps(f.T))
        w(os.path.join(f.fv, "PROOF-OBLIGATIONS-V0.1.json"), raw if raw is not None else json.dumps(P or f.P))
        tp = trust_path
        if trust is not None:
            tp = tp or os.path.join(f.base, "trust.json"); w(tp, json.dumps(trust))
        return M.validate(f.root, mode, trust=tp, baseline=f.bl, baseline_sha256=f.bsha, allow_mc=allow_mc)
    def mut(f, pid, **upd):
        P = copy.deepcopy(f.P); next(p for p in P["obligations"] if p["id"] == pid).update(upd); return P
# ---------------- Part E (positive controls) ----------------
fx = Fx()
clean("E-positive", "synthetic OPEN/SPECIFIED/CANDIDATE registry with hashed evidence (strict)", fx.run())
rv = fx.review(); rsha = rv["sha256"]
cp_ev = [fx.doc("proofs/p2.md"), rv]
cp_trust = fx.trust(reviews=[dict(po_id="PO-SYN-003", review_sha256=rsha, reviewer="reviewer:synthetic-1")], promos=[fx.promo("PO-SYN-003", "CANDIDATE", "CONDITIONAL-PAPER")])
clean("E-positive", "CONDITIONAL-PAPER with consistent, operator-authorized review and authorized promotion", fx.run(fx.mut("PO-SYN-003", status="CONDITIONAL-PAPER", evidence=cp_ev), cp_trust))
mc_trust = fx.trust(promos=[fx.promo("PO-SYN-003", "CANDIDATE", "MACHINE-CHECKED")], checkers=[dict(checker="synthchk", version="1.0")],
                    records=[dict(id="VR-1", po_id="PO-SYN-003", theorem_id="thm_syn", artifact_sha256=fx.checker()["artifact_sha256"], log_sha256=fx.checker()["log_sha256"], checker="synthchk", checker_version="1.0")])
mcP = fx.mut("PO-SYN-003", status="MACHINE-CHECKED", evidence=[fx.checker()])
clean("E-positive", "synthetic MACHINE-CHECKED with full record, trust policy and explicit allow flag", fx.run(mcP, mc_trust, allow_mc=True))
clean("E-positive", "repository-internal symlink to a file inside the repository is accepted", (os.symlink(os.path.join(fx.root, "proofs/p1.md"), os.path.join(fx.root, "proofs/inner.md")), fx.run(fx.mut("PO-SYN-002", evidence=[fx.doc("proofs/inner.md")])))[1])
clean("E-positive", "canonical V0.1 registry validates in legacy mode", M.validate(R, "legacy"))
# ---------------- Part D (new negative tests) ----------------
D = "D-negative"
expect(D, "fabricated checker-run (old style)", fx.run(fx.mut("PO-SYN-003", evidence=[{"type": "checker-run", "command": "false", "artifact": "not-a-real-proof", "checker": "invented"}]), mc_trust, allow_mc=True), "CHECKER_RUN_INCOMPLETE")
expect(D, "missing checker artifact", fx.run(fx.mut("PO-SYN-003", status="MACHINE-CHECKED", evidence=[fx.checker(artifact_ref="proofs/missing.v")]), mc_trust, allow_mc=True), "EVIDENCE_MISSING")
expect(D, "unsupported checker", fx.run(fx.mut("PO-SYN-003", status="MACHINE-CHECKED", evidence=[fx.checker(checker="invented")]), mc_trust, allow_mc=True), "CHECKER_UNSUPPORTED")
claim = fx.mut("PO-SYN-003", status="MACHINE-CHECKED", evidence=[dict(fx.checker(verification_record_id="VR-unknown"), exit_code=0, success=True)])
c = fx.run(claim, mc_trust, allow_mc=True); expect(D, "claimed success without trusted execution: self-reported result", c, "SELF_REPORTED_RESULT")
expect(D, "claimed success without trusted execution: no verification record", fx.run(fx.mut("PO-SYN-003", status="MACHINE-CHECKED", evidence=[fx.checker(verification_record_id="VR-unknown")]), mc_trust, allow_mc=True), "CHECKER_RUN_UNVERIFIED")
expect(D, "valid MACHINE-CHECKED record still frozen without allow flag", fx.run(mcP, mc_trust), "MACHINE_CHECK_FROZEN")
expect(D, "missing independent review", fx.run(fx.mut("PO-SYN-003", status="CONDITIONAL-PAPER", evidence=[fx.doc("proofs/p2.md")]), cp_trust), "REVIEW_MISSING")
wrong = fx.review(po_id="PO-SYN-002", name="reviews/r-wrong.json")
expect(D, "review tied to the wrong obligation", fx.run(fx.mut("PO-SYN-003", status="CONDITIONAL-PAPER", evidence=[fx.doc("proofs/p2.md"), wrong]), cp_trust), "REVIEW_WRONG_OBLIGATION")
expect(D, "review not authorized (no operator trust policy)", fx.run(fx.mut("PO-SYN-003", status="CONDITIONAL-PAPER", evidence=cp_ev), None), "REVIEW_NOT_AUTHORIZED")
self_auth = fx.review(extra={"authorized": True}, name="reviews/r-self.json")
expect(D, "review record claiming its own authorization", fx.run(fx.mut("PO-SYN-003", status="CONDITIONAL-PAPER", evidence=[fx.doc("proofs/p2.md"), self_auth]), cp_trust), "SELF_REPORTED_RESULT")
expect(D, "trust policy placed inside the registry", fx.run(fx.mut("PO-SYN-003", status="CONDITIONAL-PAPER", evidence=cp_ev), cp_trust, trust_path=os.path.join(fx.fv, "trust.json")), "TRUST_IN_REGISTRY")
w(os.path.join(fx.root, "proofs/p2.md"), "synthetic proof two (modified after review)\n")
expect(D, "proof modified after review", fx.run(fx.mut("PO-SYN-003", status="CONDITIONAL-PAPER", evidence=[fx.doc("proofs/p2.md"), rv]), cp_trust), "REVIEW_STALE_ARTIFACT")
w(os.path.join(fx.root, "proofs/p2.md"), "synthetic proof two\n")
expect(D, "unknown evidence type", fx.run(fx.mut("PO-SYN-002", evidence=[{"type": "invented"}])), "EVIDENCE_TYPE_UNKNOWN")
expect(D, "test-only promotion", fx.run(fx.mut("PO-SYN-002", evidence=[fx.doc("tests/t1.txt", "test")])), "TEST_ONLY_PROMOTION")
expect(D, "absolute evidence path", fx.run(fx.mut("PO-SYN-002", evidence=[{"type": "document", "ref": secret, "sha256": sh(secret)}])), "PATH_ABSOLUTE")
expect(D, "parent-directory traversal", fx.run(fx.mut("PO-SYN-002", evidence=[{"type": "document", "ref": "../outside.txt", "sha256": "0" * 64}])), "PATH_TRAVERSAL")
expect(D, "symlink escape", fx.run(fx.mut("PO-SYN-002", evidence=[{"type": "document", "ref": "proofs/link.md", "sha256": sh(secret)}])), "PATH_ESCAPE")
expect(D, "malformed path (empty component)", fx.run(fx.mut("PO-SYN-002", evidence=[{"type": "document", "ref": "proofs//p1.md", "sha256": "0" * 64}])), "PATH_MALFORMED")
expect(D, "nonexistent required artifact", fx.run(fx.mut("PO-SYN-002", evidence=[{"type": "document", "ref": "proofs/none.md", "sha256": "0" * 64}])), "EVIDENCE_MISSING")
expect(D, "evidence hash mismatch", fx.run(fx.mut("PO-SYN-002", evidence=[{"type": "document", "ref": "proofs/p1.md", "sha256": "0" * 64}])), "HASH_MISMATCH")
expect(D, "strict mode requires sha256", fx.run(fx.mut("PO-SYN-002", evidence=[{"type": "document", "ref": "proofs/p1.md"}])), "SCHEMA_MISSING_FIELD")
P = copy.deepcopy(fx.P); del P["obligations"][1]["statement"]; expect(D, "missing required field", fx.run(P), "SCHEMA_MISSING_FIELD")
expect(D, "invalid field type", fx.run(fx.mut("PO-SYN-002", depends_on="PO-SYN-001")), "SCHEMA_TYPE")
expect(D, "unknown record field", fx.run(fx.mut("PO-SYN-002", approved_by="me")), "SCHEMA_UNKNOWN_FIELD")
P = copy.deepcopy(fx.P); P["obligations"].append(copy.deepcopy(P["obligations"][0])); expect(D, "duplicate IDs", fx.run(P), "DUPLICATE_ID")
expect(D, "invalid identifier", fx.run(fx.mut("PO-SYN-001", id="po syn 1")), "INVALID_ID")
expect(D, "unknown dependency", fx.run(fx.mut("PO-SYN-002", depends_on=["PO-NOPE-1"])), "UNKNOWN_DEPENDENCY")
P = fx.mut("PO-SYN-001", depends_on=["PO-SYN-002"]); next(p for p in P["obligations"] if p["id"] == "PO-SYN-002")["depends_on"] = ["PO-SYN-001"]
expect(D, "dependency cycle", fx.run(P), "DEPENDENCY_CYCLE")
expect(D, "unknown assumption", fx.run(fx.mut("PO-SYN-002", assumptions=["A-X", "A-NOPE"])), "UNKNOWN_ASSUMPTION")
expect(D, "unknown TCB reference", fx.run(fx.mut("PO-SYN-002", tcb=["T-NOPE"])), "UNKNOWN_TCB")
expect(D, "unauthorized status promotion", fx.run(fx.mut("PO-SYN-001", status="CANDIDATE", evidence=[fx.doc("proofs/p1.md")])), "UNAUTHORIZED_PROMOTION")
expect(D, "legacy mode refuses promotion even with authorization", fx.run(fx.mut("PO-SYN-003", status="CONDITIONAL-PAPER", evidence=cp_ev), cp_trust, mode="legacy"), "LEGACY_STATUS_CHANGED")
expect(D, "silent scope change", fx.run(fx.mut("PO-SYN-002", statement="a different statement")), "SCOPE_CHANGED")
expect(D, "assumption removed from a conditional obligation", fx.run(fx.mut("PO-SYN-002", assumptions=[])), "ASSUMPTION_REMOVED")
expect(D, "malformed JSON registry", fx.run(raw="{not json"), "MALFORMED_JSON")
expect(D, "baseline pin mismatch (canonical)", M.validate(R, "legacy", baseline=os.path.join(R, M.CANONICAL_BASELINE), baseline_sha256="0" * 64), "BASELINE_PIN_MISMATCH")
fx.run(raw="{not json")
r = subprocess.run([sys.executable, "-I", NEW, "validate", "--root", fx.root, "--baseline", fx.bl, "--baseline-sha256", fx.bsha], capture_output=True, text=True)
rec(D, "malformed JSON via CLI: exit 1, controlled diagnostic, no traceback", r.returncode == 1 and "MALFORMED_JSON" in r.stdout and "Traceback" not in r.stderr, f"rc={r.returncode}")
out_fail = os.path.join(fx.base, "out-fail")
r = subprocess.run([sys.executable, "-I", NEW, "generate-preview", "--root", fx.root, "--baseline", fx.bl, "--baseline-sha256", fx.bsha, "--out", out_fail], capture_output=True, text=True)
rec(D, "no generated output when mandatory validation fails", r.returncode == 1 and not os.path.exists(out_fail), f"rc={r.returncode}")
# ---------------- Part F ----------------
F = "F-canonical"
strict = M.validate(R, "strict")
rec(F, "canonical strict mode: missing modern qualification records are visible (findings > 0, not silently accepted)", len(strict.errors) > 0, f"{len(strict.errors)} strict findings")
rec(F, "canonical registry: machine-checked BQS proof count = 0", sum(p["status"] == "MACHINE-CHECKED" for p in canon["obligations"]["obligations"]) == 0)
rec(F, "canonical baseline matches pinned SHA-256", hashlib.sha256(open(os.path.join(R, M.CANONICAL_BASELINE), "rb").read()).hexdigest() == M.CANONICAL_BASELINE_SHA256)
def tree_hash(d): return sorted((f, hashlib.sha256(open(os.path.join(d, f), "rb").read()).hexdigest()) for f in os.listdir(d) if os.path.isfile(os.path.join(d, f)))
before = tree_hash(FVD); r = subprocess.run([sys.executable, "-I", NEW, "validate", "--root", R, "--mode", "legacy"], capture_output=True, text=True)
rec(F, "validate is read-only and exits 0 on the canonical registry (legacy)", r.returncode == 0 and tree_hash(FVD) == before, f"rc={r.returncode}")
src = open(NEW, encoding="utf-8").read()
rec(F, "validator contains no command-execution primitives", not any(t in src for t in ("subprocess", "os.system", "popen", "exec(", "eval(", "__import__", "shell=True")))
ovl = ["research/v0.2/cp2f/CP2F-PROOF-OBLIGATION-DISPOSITION.md", "research/v0.2/cp3a/CP3A-PROOF-OBLIGATION-DISPOSITION.md", "research/v0.2/cp3a/CP3A-A1-SECURITY-THEOREM.md"]
outs = []
for k in (1, 2):
    o = tempfile.mkdtemp(prefix=f"fv001-prev{k}-"); args = [sys.executable, "-I", NEW, "generate-preview", "--root", R, "--mode", "legacy", "--out", o]
    for x in ovl: args += ["--overlay", x]
    r = subprocess.run(args, capture_output=True, text=True); outs.append((r.returncode, o))
same = all(rc == 0 for rc, _ in outs) and all(open(os.path.join(outs[0][1], n), "rb").read() == open(os.path.join(outs[1][1], n), "rb").read() for n in ("VERIFICATION-MAP-V0.2-PREVIEW.json", "VERIFICATION-MAP-V0.2-PREVIEW.md"))
rec(F, "preview generation is deterministic (two runs byte-identical)", same)
pj = json.load(open(os.path.join(outs[0][1], "VERIFICATION-MAP-V0.2-PREVIEW.json")))
rec(F, "preview: required headline statements present", pj["headline"] == ["Restricted A1-R: conditional analytical qualification.", "Full BQS: QSEC128-NOT-ESTABLISHED."])
rec(F, "preview: machine-checked count 0 and canonical statuses unchanged", pj["machine_checked_bqs_proof_count"] == 0 and
    {n["id"]: n["canonical_status"] for n in pj["nodes"]} == {p["id"]: p["status"] for p in canon["obligations"]["obligations"]})
rec(F, "preview: overlays shown as PROPOSED-NOT-MERGED only", len(pj["proposed_overlays"]) == 3 and all(o["state"] == "PROPOSED-NOT-MERGED" for o in pj["proposed_overlays"]))
committed = os.path.join(HERE, "preview")
if os.path.isdir(committed) and os.listdir(committed):
    rec(F, "committed preview equals regenerated preview", all(open(os.path.join(committed, n), "rb").read() == open(os.path.join(outs[0][1], n), "rb").read() for n in ("VERIFICATION-MAP-V0.2-PREVIEW.json", "VERIFICATION-MAP-V0.2-PREVIEW.md")))
print()
for k in sorted(counts): print(f"SUMMARY {k}: {counts[k][1]}/{counts[k][0]} passed")
tot = sum(v[0] for v in counts.values()); ok = sum(v[1] for v in counts.values())
print(f"TOTAL: {ok}/{tot} passed, {tot - ok} failed"); sys.exit(0 if not fails else 1)
