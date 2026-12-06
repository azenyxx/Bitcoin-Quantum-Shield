#!/usr/bin/env python3
"""FV-001-R1 regression suite. Run: python3 -B -I test_fvmap_v02r1.py <repo_root> <fv001_archive>
H: historical FV-001 suite (unchanged, run as a subprocess).  R: reproduction of FV-F05..F11 against the preserved v0.2 validator.
N: new negative tests against v0.2-r1.  P: positive controls.  S: canonical, determinism, safety and hygiene checks.
Every result is computed; any failure exits 1. Fixtures are synthetic temporary files; no system file is read."""
import copy, hashlib, importlib.util, json, os, random, re, subprocess, sys, tarfile, tempfile
R = os.path.realpath(sys.argv[1]); ARCH = sys.argv[2]; HERE = os.path.dirname(os.path.realpath(__file__))
NEW = os.path.join(HERE, "fvmap_v02r1.py"); OLD2 = os.path.join(R, "research/formal-verification/v0.2/fvmap_v02.py"); FVD = os.path.join(R, "research/formal-verification")
sys.dont_write_bytecode = True
def load(name, path):
    s = importlib.util.spec_from_file_location(name, path); m = importlib.util.module_from_spec(s); s.loader.exec_module(m); return m
M = load("fvmap_v02r1", NEW); M2 = load("fvmap_v02", OLD2)
counts = {}; fails = []
def rec(part, name, ok, info=""):
    counts.setdefault(part, [0, 0]); counts[part][0] += 1; counts[part][1] += bool(ok)
    print(f"{'PASS' if ok else 'FAIL'} [{part}] {name}" + (f"  ({info})" if info else "")); ok or fails.append(f"[{part}] {name}")
codes = lambda c: sorted({e[0] for e in c.errors})
def expect(part, name, c, code): rec(part, name, code in codes(c), f"expected {code}; got {','.join(codes(c)) or 'none'}")
def clean(part, name, c): rec(part, name, not c.errors, ",".join(codes(c)) or "no errors")
canon = {k: json.load(open(os.path.join(FVD, fn), encoding="utf-8")) for k, (fn, _, _) in M.REG_FILES.items()}
cd = lambda: copy.deepcopy(canon)
gp = lambda d, i: next(p for p in d["obligations"]["obligations"] if p["id"] == i)
def w(p, s):
    os.makedirs(os.path.dirname(p), exist_ok=True)
    with open(p, "w", encoding="utf-8") as f: f.write(s)
def sh(p): return hashlib.sha256(open(p, "rb").read()).hexdigest()
outside = tempfile.mkdtemp(prefix="fv001r1-outside-"); secret = os.path.join(outside, "synthetic-outside.json"); w(secret, "{}\n")
# ---------------- H: historical FV-001 suite, unchanged ----------------
r = subprocess.run([sys.executable, "-B", "-I", os.path.join(R, "research/formal-verification/v0.2/test_fvmap_v02.py"), R], capture_output=True, text=True)
m = re.search(r"TOTAL: (\d+)/(\d+) passed", r.stdout)
rec("H-historical", "unchanged FV-001 suite passes", r.returncode == 0 and m and m.group(1) == m.group(2), m.group(0) if m else "no total")
HIST = (int(m.group(1)), int(m.group(2))) if m else (0, 0)
# ---------------- synthetic fixture (works for r1; a v0.2 variant is used in part R) ----------------
class Fx:
    def __init__(f, tag="fx"):
        f.base = tempfile.mkdtemp(prefix=f"fv001r1-{tag}-"); f.root = os.path.join(f.base, "repo"); f.fv = os.path.join(f.root, "research/formal-verification")
        for rel, txt in [("proofs/p1.md", "synthetic proof one\n"), ("proofs/p2.md", "synthetic proof two\n"), ("logs/check.log", "synthetic checker log\n"),
                         ("proofs/thm.v", "synthetic checker artifact\n")]: w(os.path.join(f.root, rel), txt)
        f.A = {"schema": "bqs-fv-assumptions/v0.1", "assumptions": [{"id": "A-SYN-X", "statement": "synthetic assumption X", "type": "synthetic"},
                                                                     {"id": "A-SYN-Y", "statement": "synthetic assumption Y", "type": "synthetic"}]}
        f.T = {"schema": "bqs-fv-tcb/v0.1", "components": [{"id": "T-SYN-X", "component": "synthetic component", "category": "synthetic", "trust_status": "synthetic-unverified"}]}
        f.P = {"schema": "bqs-fv-proof-obligations/v0.1", "obligations": [
            f.po("PO-SYN-001", "OPEN", []), f.po("PO-SYN-002", "CITED-THEOREM", [{"type": "literature", "ref": "Synthetic citation", "locator": "Thm 1"}]),
            f.po("PO-SYN-003", "CANDIDATE", [f.doc("proofs/p2.md")], deps=["PO-SYN-002"])]}
        f.baseline = {}
        for kind, d in (("obligations", f.P), ("assumptions", f.A), ("tcb", f.T)):
            p = os.path.join(f.base, f"baseline-{kind}.json"); w(p, json.dumps(d)); f.baseline[kind] = (p, sh(p))
    def po(f, i, s, ev, deps=None): return dict(id=i, title="synthetic", statement=f"synthetic statement {i}", experiment="SYN", depends_on=deps or [], assumptions=["A-SYN-X"],
                                                 evidence=ev, bound_direction="n/a", status=s, remaining_gaps=["synthetic gap"], acceptance_criteria=["synthetic"], tcb=["T-SYN-X"])
    def doc(f, ref): return {"type": "document", "ref": ref, "sha256": sh(os.path.join(f.root, ref))}
    def write_regs(f, P=None, A=None, T=None, raw=None):
        raw = raw or {}
        for kind, fn, d in (("obligations", "PROOF-OBLIGATIONS-V0.1.json", P or f.P), ("assumptions", "ASSUMPTION-REGISTRY-V0.1.json", A or f.A), ("tcb", "TCB-MAP-V0.1.json", T or f.T)):
            p = os.path.join(f.fv, fn)
            if os.path.islink(p): os.unlink(p)
            w(p, raw.get(kind, json.dumps(d)))
    def trust_file(f, t, name="trust.json", raw=None, where=None):
        p = os.path.join(where or f.base, name); w(p, raw if raw is not None else json.dumps(t)); return p, sh(p)
    def run(f, P=None, A=None, T=None, trust=None, mode="strict", allow_mc=False, raw=None, skip_write=False):
        if not skip_write: f.write_regs(P, A, T, raw)
        tp, ts = trust if trust else (None, None)
        return M.validate(f.root, mode, trust=tp, trust_sha256=ts, baseline=f.baseline, allow_mc=allow_mc)
    def mut(f, pid, P=None, **upd):
        P = copy.deepcopy(P or f.P); next(p for p in P["obligations"] if p["id"] == pid).update(upd); return P
    def pcd(f, P=None, A=None, T=None, pid="PO-SYN-003"): return f.run(P, A, T).pcd[pid]
    def review(f, ctx, name="reviews/r1.json", po_id="PO-SYN-003", lim=("synthetic gap",), raw=None):
        r = dict(schema="bqs-fv-review/v0.3", po_id=po_id, context_digest=ctx, artifact_ref="proofs/p2.md", artifact_sha256=sh(os.path.join(f.root, "proofs/p2.md")),
                 reviewer="reviewer:synthetic-1", decision="ACCEPT-WITH-LIMITATIONS", limitations=list(lim))
        p = os.path.join(f.root, name); w(p, raw if raw is not None else json.dumps(r)); return {"type": "review-record", "ref": name, "sha256": sh(p)}
    def auth(f, aid, typ, **kv): return dict(auth_id=aid, type=typ, scope=kv.pop("scope", "synthetic"), **kv)
    def trust(f, auths=(), checkers=()):
        return dict(schema="bqs-fv-trust/v0.3", authorized_reviewers=["reviewer:synthetic-1"], supported_checkers=list(checkers), authorizations=list(auths))
    def checker(f, **over):
        e = dict(type="checker-run", artifact_ref="proofs/thm.v", artifact_sha256=sh(os.path.join(f.root, "proofs/thm.v")), checker="synthchk", checker_version="1.0",
                 provenance="synthetic toolchain build 1", theorem_id="thm_syn", invocation="synthchk proofs/thm.v", log_ref="logs/check.log",
                 log_sha256=sh(os.path.join(f.root, "logs/check.log"))); e.update(over); return e
    def cp_setup(f, A=None, rname="reviews/r1.json", P_override=None):
        P0 = P_override or f.mut("PO-SYN-003", status="CONDITIONAL-PAPER", evidence=[f.doc("proofs/p2.md")])
        ctx = f.pcd(P0, A); rv = f.review(ctx, rname)
        P = copy.deepcopy(P0); next(p for p in P["obligations"] if p["id"] == "PO-SYN-003")["evidence"].append(rv)
        auths = [f.auth("RA-1", "review-authorization", po_id="PO-SYN-003", context_digest=ctx, review_sha256=rv["sha256"], reviewer="reviewer:synthetic-1"),
                 f.auth("PA-1", "promotion-authorization", po_id="PO-SYN-003", **{"from": "CANDIDATE", "to": "CONDITIONAL-PAPER"}, context_digest=ctx)]
        return P, ctx, rv, auths
    def mc_setup(f, **chk):
        P = f.mut("PO-SYN-003", status="MACHINE-CHECKED", evidence=[f.doc("proofs/p2.md"), f.checker(**chk)])
        c0 = f.run(P); ctx = c0.pcd["PO-SYN-003"]; ccd = c0.ccd["PO-SYN-003"]
        chks = [dict(checker="synthchk", version="1.0", provenance="synthetic toolchain build 1")]
        auths = [f.auth("MA-1", "machine-check-authorization", po_id="PO-SYN-003", context_digest=ctx, checker_context_digest=ccd),
                 f.auth("PA-2", "promotion-authorization", po_id="PO-SYN-003", **{"from": "CANDIDATE", "to": "MACHINE-CHECKED"}, context_digest=ctx)]
        return P, auths, chks
def amend(f, kind, rid, old, new, aid="AM-1"): return f.auth(aid, "historical-amendment", kind=kind, record_id=rid, old_digest=M.record_digest(kind, old), new_digest=M.record_digest(kind, new))
# ---------------- R: reproductions against preserved v0.2 ----------------
def v02_fixture():
    f = Fx("v02"); P = copy.deepcopy(f.P); f.write_regs(P)
    bl = os.path.join(f.base, "baseline-v02.json"); w(bl, json.dumps(f.P))
    def run2(P, A=None, T=None, trust=None, allow_mc=False, raw=None):
        f.write_regs(P, A, T, raw); return M2.validate(f.root, "strict", trust=trust, baseline=bl, baseline_sha256=sh(bl), allow_mc=allow_mc)
    return f, run2
f2, run2 = v02_fixture()
stmt = M2.sha256_text("synthetic statement PO-SYN-003")
rv2p = os.path.join(f2.root, "reviews/r2.json"); w(rv2p, json.dumps(dict(schema="bqs-fv-review/v0.2", po_id="PO-SYN-003", statement_sha256=stmt, experiment="SYN", assumptions=["A-SYN-X"],
    artifact_ref="proofs/p2.md", artifact_sha256=sh(os.path.join(f2.root, "proofs/p2.md")), reviewer="reviewer:synthetic-1", decision="ACCEPT", limitations=["synthetic gap"])))
P_cp2 = f2.mut("PO-SYN-003", status="CONDITIONAL-PAPER", evidence=[f2.doc("proofs/p2.md"), {"type": "review-record", "ref": "reviews/r2.json", "sha256": sh(rv2p)}])
t2 = dict(schema="bqs-fv-trust/v0.2", authorized_reviewers=["reviewer:synthetic-1"], authorized_reviews=[dict(po_id="PO-SYN-003", review_sha256=sh(rv2p), reviewer="reviewer:synthetic-1")],
          supported_checkers=[dict(checker="synthchk", version="1.0")], verification_records=[], authorized_promotions=[dict(po_id="PO-SYN-003", **{"from": "CANDIDATE", "to": "CONDITIONAL-PAPER"}, statement_sha256=stmt)])
t2p = os.path.join(f2.base, "trust-v02.json"); w(t2p, json.dumps(t2))
rec("R-repro", "v0.2 control: authorized synthetic CONDITIONAL-PAPER accepted", not run2(P_cp2, trust=t2p).errors)
A_sub = copy.deepcopy(f2.A); A_sub["assumptions"][0]["statement"] = "a substituted assumption with a different meaning"
rec("R-repro", "FV-F05: v0.2 accepts authorized review after assumption substitution", not run2(P_cp2, A_sub, trust=t2p).errors)
d = cd(); d["assumptions"]["assumptions"][0]["statement"] = "substituted meaning"
rec("R-repro", "FV-F05: v0.2 legacy accepts modified canonical assumption statement", not M2.validate(R, "legacy", docs=d).errors)
chk2 = dict(type="checker-run", artifact_ref="proofs/thm.v", artifact_sha256=sh(os.path.join(f2.root, "proofs/thm.v")), checker="synthchk", checker_version="1.0", provenance="synthetic",
            theorem_id="thm_syn", invocation="synthchk proofs/thm.v", log_ref="logs/check.log", log_sha256=sh(os.path.join(f2.root, "logs/check.log")), verification_record_id="VR-1")
t2m = dict(t2, verification_records=[dict(id="VR-1", po_id="PO-SYN-003", theorem_id="thm_syn", artifact_sha256=chk2["artifact_sha256"], log_sha256=chk2["log_sha256"], checker="synthchk", checker_version="1.0")],
           authorized_promotions=[dict(po_id="PO-SYN-003", **{"from": "CANDIDATE", "to": "MACHINE-CHECKED"}, statement_sha256=stmt)])
t2mp = os.path.join(f2.base, "trust-v02-mc.json"); w(t2mp, json.dumps(t2m))
P_mc2 = f2.mut("PO-SYN-003", status="MACHINE-CHECKED", evidence=[dict(chk2, invocation="false", provenance="unrelated text")], assumptions=["A-SYN-X", "A-SYN-Y"], tcb=[])
rec("R-repro", "FV-F06: v0.2 accepts MACHINE-CHECKED after invocation/provenance/assumption/TCB changes", not run2(P_mc2, trust=t2mp, allow_mc=True).errors)
for name, mutf in [("removed proof dependency", lambda d: gp(d, "PO-H320-004")["depends_on"].clear()),
                   ("modified TCB trust status", lambda d: d["tcb"]["components"][0].update(trust_status="fully verified")),
                   ("replaced remaining gaps", lambda d: gp(d, "PO-H320-002").update(remaining_gaps=["none"]))]:
    d = cd(); mutf(d); rec("R-repro", f"FV-F07: v0.2 legacy accepts {name}", not M2.validate(R, "legacy", docs=d).errors)
d = cd(); gp(d, "PO-H320-002")["evidence"] = [{"type": "document", "ref": "not-a-real-file"}]
rec("R-repro", "FV-F08: v0.2 legacy accepts replaced historical evidence 'not-a-real-file'", not M2.validate(R, "legacy", docs=d).errors)
dup_raw = '{"schema": "wrong", "schema": "bqs-fv-proof-obligations/v0.1", "obligations": ' + json.dumps(f2.P["obligations"]) + '}'
rec("R-repro", "FV-F09: v0.2 accepts duplicate JSON keys", not run2(f2.P, raw={"obligations": dup_raw}).errors)
t2in = os.path.join(f2.root, "trust-in-repo.json"); w(t2in, json.dumps(t2))
rec("R-repro", "FV-F10: v0.2 accepts a trust policy inside the repository (outside the registry dir)", not run2(P_cp2, trust=t2in).errors)
with tarfile.open(ARCH) as tf: names = tf.getnames()
pyc = [n for n in names if n.endswith(".pyc") or "__pycache__" in n]
diff_txt = tf_diff = None
with tarfile.open(ARCH) as tf: diff_txt = tf.extractfile("research/v0.2/fv001/FV-001.diff").read().decode()
rec("R-repro", "FV-F11: FV-001 archive contains bytecode absent from its Git diff", bool(pyc) and ".pyc" not in diff_txt, ", ".join(pyc))
# ---------------- P: positive controls ----------------
f = Fx()
clean("P-positive", "unchanged synthetic historical records (strict)", f.run())
c1, c2 = f.run(), f.run()
rec("P-positive", "deterministic proof context digests (two runs)", c1.pcd == c2.pcd and all(v.startswith("pcd1:") for v in c1.pcd.values()))
Pp = copy.deepcopy(f.P); random.Random(7).shuffle(Pp["obligations"])
for p in Pp["obligations"]: p["assumptions"] = list(reversed(p["assumptions"]))
rec("P-positive", "PCD independent of record order and unordered-set order", f.run(Pp).pcd == c1.pcd)
P_cp, ctx, rv, auths = f.cp_setup(); tr = f.trust_file(f.trust(auths))
clean("P-positive", "authorized synthetic review and promotion (CONDITIONAL-PAPER)", f.run(P_cp, trust=tr))
P_mc, mauths, chks = f.mc_setup(); trm = f.trust_file(f.trust(mauths, chks), "trust-mc.json")
clean("P-positive", "authorized synthetic checker evidence (MACHINE-CHECKED, allow flag)", f.run(P_mc, trust=trm, allow_mc=True))
clean("P-positive", "legitimate historical compatibility: canonical registry validates in legacy mode", M.validate(R, "legacy"))
A2 = copy.deepcopy(f.A); A2["assumptions"][0]["statement"] = "synthetic assumption X, restated"
P_cp_r, ctx2, rv_r, auths_r = f.cp_setup(A=A2, rname="reviews/r-renewed.json")
renew = auths_r + [amend(f, "assumption", "A-SYN-X", f.A["assumptions"][0], A2["assumptions"][0])]
clean("P-positive", "context change followed by explicitly renewed synthetic authorization", f.run(P_cp_r, A2, trust=f.trust_file(f.trust(renew), "trust-renew.json")))
rec("P-positive", "renewed context digest differs from the original", ctx2 != ctx)
# ---------------- N: new negative tests ----------------
N = "N-negative"
expect(N, "1 changed assumption content, unchanged ID", f.run(A=A2), "ASSUMPTION_MODIFIED")
A3 = copy.deepcopy(f.A); A3["assumptions"][0]["type"] = "cryptographic idealization"; expect(N, "2 changed assumption type", f.run(A=A3), "ASSUMPTION_MODIFIED")
am = [amend(f, "assumption", "A-SYN-X", f.A["assumptions"][0], A2["assumptions"][0])]
expect(N, "3 authorized review after assumption substitution (amendment authorized)", f.run(P_cp, A2, trust=f.trust_file(f.trust(auths + am), "t3.json")), "REVIEW_CONTEXT_STALE")
expect(N, "3b promotion authorization stale after assumption substitution", f.run(P_cp, A2, trust=f.trust_file(f.trust(auths + am), "t3b.json")), "UNAUTHORIZED_PROMOTION")
expect(N, "4 removed proof dependency", f.run(f.mut("PO-SYN-003", depends_on=[])), "DEPENDENCY_CHANGED")
P5 = f.mut("PO-SYN-002", P_cp, remaining_gaps=["synthetic gap", "applicability to BQS"])
am5 = [amend(f, "obligation", "PO-SYN-002", M.semantic_view(f.P["obligations"][1]), M.semantic_view(next(p for p in P5["obligations"] if p["id"] == "PO-SYN-002")))]
expect(N, "5 modified dependency qualification context invalidates dependent review", f.run(P5, trust=f.trust_file(f.trust(auths + am5), "t5.json")), "REVIEW_CONTEXT_STALE")
expect(N, "6 removed TCB reference", f.run(f.mut("PO-SYN-003", tcb=[])), "TCB_REF_CHANGED")
T7 = copy.deepcopy(f.T); T7["components"][0]["trust_status"] = "fully verified"; expect(N, "7 changed TCB component contents", f.run(T=T7), "TCB_MODIFIED")
P8 = f.mut("PO-SYN-003", P_cp, remaining_gaps=["a different gap"])
am8 = [amend(f, "obligation", "PO-SYN-003", M.semantic_view(f.P["obligations"][2]), M.semantic_view(next(p for p in P8["obligations"] if p["id"] == "PO-SYN-003")))]
expect(N, "8 removed reviewed limitation", f.run(P8, trust=f.trust_file(f.trust(auths + am8), "t8.json")), "REVIEWED_LIMITATION_REMOVED")
expect(N, "9 changed acceptance criteria", f.run(f.mut("PO-SYN-003", acceptance_criteria=["weaker criterion"])), "ACCEPTANCE_CHANGED")
expect(N, "10 changed checker invocation", f.run(f.mut("PO-SYN-003", P_mc, evidence=[f.doc("proofs/p2.md"), f.checker(invocation="false")]), trust=trm, allow_mc=True), "MACHINE_CHECK_AUTH_STALE")
expect(N, "11 changed checker provenance", f.run(f.mut("PO-SYN-003", P_mc, evidence=[f.doc("proofs/p2.md"), f.checker(provenance="unrelated text")]), trust=trm, allow_mc=True), "CHECKER_UNSUPPORTED")
P12 = f.mut("PO-SYN-003", P_mc, assumptions=["A-SYN-X", "A-SYN-Y"])
am12 = [amend(f, "obligation", "PO-SYN-003", M.semantic_view(f.P["obligations"][2]), M.semantic_view(next(p for p in P12["obligations"] if p["id"] == "PO-SYN-003")))]
expect(N, "12 machine-check authorization after context modification", f.run(P12, trust=f.trust_file(f.trust(mauths + am12, chks), "t12.json"), allow_mc=True), "MACHINE_CHECK_AUTH_STALE")
d = cd(); gp(d, "PO-H320-002")["evidence"].append({"type": "document", "ref": "not-a-real-file"})
expect(N, "13 new legacy descriptive evidence (legacy mode)", M.validate(R, "legacy", docs=d), "LEGACY_EXEMPTION_DENIED")
d = cd(); gp(d, "PO-H320-002")["evidence"] = [{"type": "document", "ref": "not-a-real-file"}]
c14 = M.validate(R, "legacy", docs=d); expect(N, "14 modified historical legacy evidence: exemption denied", c14, "LEGACY_EXEMPTION_DENIED")
expect(N, "14b modified historical legacy evidence: historical item missing", c14, "HISTORICAL_EVIDENCE_REMOVED")
expect(N, "15a duplicate JSON key at top level of a registry", f.run(raw={"obligations": dup_raw.replace(json.dumps(f2.P["obligations"]), json.dumps(f.P["obligations"]))}), "DUPLICATE_JSON_KEY")
nested = json.dumps(f.P).replace('"locator": "Thm 1"', '"locator": "Thm 1", "locator": "Thm 2"')
expect(N, "15b duplicate JSON key nested in an evidence item", f.run(raw={"obligations": nested}), "DUPLICATE_JSON_KEY")
rv_dup = f.review(ctx, "reviews/r-dup.json", raw=json.dumps(json.load(open(os.path.join(f.root, "reviews/r1.json"))))[:-1] + ', "decision": "REJECT"}')
P15 = f.mut("PO-SYN-003", status="CONDITIONAL-PAPER", evidence=[f.doc("proofs/p2.md"), rv_dup])
expect(N, "15c duplicate JSON key in a review record", f.run(P15, trust=tr), "DUPLICATE_JSON_KEY")
expect(N, "15d duplicate JSON key in the trust policy", f.run(P_cp, trust=f.trust_file(None, "t-dup.json", raw=json.dumps(f.trust(auths))[:-1] + ', "schema": "bqs-fv-trust/v0.3"}')), "DUPLICATE_JSON_KEY")
expect(N, "15e non-standard JSON constant (NaN)", f.run(raw={"tcb": '{"schema": "bqs-fv-tcb/v0.1", "components": [], "x": NaN}'}), "NONSTANDARD_JSON")
expect(N, "16a repository-local trust policy", f.run(P_cp, trust=f.trust_file(f.trust(auths), "trust.json", where=f.root)), "TRUST_IN_REPOSITORY")
lnk = os.path.join(f.base, "trust-link.json"); os.symlink(f.trust_file(f.trust(auths), "trust-real.json", where=f.root)[0], lnk)
expect(N, "16b trust path outside repository that symlinks into it", f.run(P_cp, trust=(lnk, sh(lnk))), "TRUST_IN_REPOSITORY")
expect(N, "16c trust policy without operator pin", f.run(P_cp, trust=(tr[0], None)), "TRUST_PIN_REQUIRED")
expect(N, "16d trust policy pin mismatch", f.run(P_cp, trust=(tr[0], "0" * 64)), "TRUST_PIN_MISMATCH")
f.write_regs(); reg = os.path.join(f.fv, "TCB-MAP-V0.1.json"); os.unlink(reg); w(secret, json.dumps(f.T)); os.symlink(secret, reg)
expect(N, "17 registry-file symlink escape", f.run(skip_write=True), "PATH_ESCAPE")
rv_stale = f.review("pcd1:" + "0" * 64, "reviews/r-stale.json")
P18 = f.mut("PO-SYN-003", status="CONDITIONAL-PAPER", evidence=[f.doc("proofs/p2.md"), rv_stale])
a18 = [f.auth("RA-9", "review-authorization", po_id="PO-SYN-003", context_digest=ctx, review_sha256=rv_stale["sha256"], reviewer="reviewer:synthetic-1"), auths[1]]
expect(N, "18 stale context digest in review record", f.run(P18, trust=f.trust_file(f.trust(a18), "t18.json")), "REVIEW_CONTEXT_STALE")
a18b = [dict(auths[0], context_digest="pcd1:" + "1" * 64), auths[1]]
expect(N, "18b stale context digest in review authorization", f.run(P_cp, trust=f.trust_file(f.trust(a18b), "t18b.json")), "AUTH_CONTEXT_STALE")
expect(N, "unknown authorization record type", f.run(P_cp, trust=f.trust_file(f.trust(auths + [f.auth("X-1", "blanket-approval", po_id="PO-SYN-003")]), "tu.json")), "AUTH_TYPE_UNKNOWN")
expect(N, "duplicate authorization identifier", f.run(P_cp, trust=f.trust_file(f.trust(auths + [dict(auths[1], auth_id="RA-1")]), "td.json")), "AUTH_DUPLICATE_ID")
expect(N, "empty required semantic field in authorization", f.run(P_cp, trust=f.trust_file(f.trust([dict(auths[0], reviewer=" "), auths[1]]), "te.json")), "SCHEMA_TYPE")
expect(N, "empty required semantic field in registry", f.run(f.mut("PO-SYN-003", statement="   ")), "SCHEMA_TYPE")
expect(N, "duplicate reference in an unordered set", f.run(f.mut("PO-SYN-003", assumptions=["A-SYN-X", "A-SYN-X"])), "DUPLICATE_REFERENCE")
real_ctx = M.validate(R, "strict").pcd["PO-H320-003"]
syn_on_real = dict(schema="bqs-fv-trust/v0.3", authorized_reviewers=["reviewer:synthetic-1"], supported_checkers=[],
                   authorizations=[dict(auth_id="PA-R", type="promotion-authorization", scope="synthetic", po_id="PO-H320-003", **{"from": "OPEN", "to": "CANDIDATE"}, context_digest=real_ctx)])
spath = os.path.join(outside, "trust-real.json"); w(spath, json.dumps(syn_on_real))
d = cd(); gp(d, "PO-H320-003")["status"] = "CANDIDATE"
expect(N, "synthetic authorization cannot authorize a real BQS obligation", M.validate(R, "strict", trust=spath, trust_sha256=sh(spath), docs=d), "SYNTHETIC_SCOPE_VIOLATION")
bqs = dict(syn_on_real, authorizations=[dict(syn_on_real["authorizations"][0], scope="bqs")]); bpath = os.path.join(outside, "trust-bqs.json"); w(bpath, json.dumps(bqs))
expect(N, "real-BQS authorization is disabled", M.validate(R, "strict", trust=bpath, trust_sha256=sh(bpath), docs=d), "BQS_AUTHORIZATION_DISABLED")
expect(N, "real-BQS promotion is refused", M.validate(R, "strict", trust=bpath, trust_sha256=sh(bpath), docs=d), "UNAUTHORIZED_PROMOTION")
for name, mutf, code in [("canonical removed dependency (legacy)", lambda d: gp(d, "PO-H320-004")["depends_on"].clear(), "DEPENDENCY_CHANGED"),
                         ("canonical TCB trust status (legacy)", lambda d: d["tcb"]["components"][0].update(trust_status="fully verified"), "TCB_MODIFIED"),
                         ("canonical replaced gaps (legacy)", lambda d: gp(d, "PO-H320-002").update(remaining_gaps=["none"]), "GAPS_CHANGED"),
                         ("canonical assumption statement (legacy)", lambda d: d["assumptions"]["assumptions"][0].update(statement="substituted"), "ASSUMPTION_MODIFIED"),
                         ("canonical assumption removed (legacy)", lambda d: d["assumptions"]["assumptions"].pop(), "ASSUMPTION_REMOVED")]:
    d = cd(); mutf(d); expect(N, name, M.validate(R, "legacy", docs=d), code)
expect(N, "canonical baseline pin mismatch (all three registries pinned)", M.validate(R, "legacy", baseline=dict(M.CANONICAL, tcb=(M.CANONICAL["tcb"][0], "0" * 64))), "BASELINE_PIN_MISMATCH")
expect(N, "MACHINE-CHECKED on a real BQS obligation stays frozen even with allow flag", M.validate(R, "strict", allow_mc=True, docs=(lambda d: (gp(d, "PO-SIG-005").update(status="MACHINE-CHECKED"), d)[1])(cd())), "MACHINE_CHECK_FROZEN")
f.write_regs(raw={"obligations": "{not json"})
r = subprocess.run([sys.executable, "-B", "-I", NEW, "validate", "--root", f.root], capture_output=True, text=True)
rec(N, "malformed registry via CLI: exit 1, controlled diagnostic, no traceback", r.returncode == 1 and "MALFORMED_JSON" in r.stdout and "Traceback" not in r.stderr, f"rc={r.returncode}")
# ---------------- S: canonical, determinism, safety, hygiene ----------------
S = "S-system"
strict = M.validate(R, "strict")
rec(S, "canonical strict mode: missing modern records remain visible", len(strict.errors) > 0, f"{len(strict.errors)} findings")
rec(S, "canonical PCDs computed for every obligation", len(strict.pcd) == len(canon["obligations"]["obligations"]))
rec(S, "pins match the three canonical registries", all(sh(os.path.join(R, p)) == h for p, h in M.CANONICAL.values()))
src = open(NEW, encoding="utf-8").read()
rec(S, "validator contains no command-execution primitives", not any(t in src for t in ("subprocess", "os.system", "popen", "exec(", "eval(", "__import__", "shell=True")))
rec(S, "real-BQS authorization switch is off", M.BQS_AUTHORIZATION_ENABLED is False)
ovl = ["research/v0.2/cp2f/CP2F-PROOF-OBLIGATION-DISPOSITION.md", "research/v0.2/cp3a/CP3A-PROOF-OBLIGATION-DISPOSITION.md", "research/v0.2/cp3a/CP3A-A1-SECURITY-THEOREM.md"]
outs = []
for k in (1, 2):
    o = tempfile.mkdtemp(prefix=f"fv001r1-prev{k}-"); args = [sys.executable, "-B", "-I", NEW, "generate-preview", "--root", R, "--mode", "legacy", "--out", o]
    for x in ovl: args += ["--overlay", x]
    outs.append((subprocess.run(args, capture_output=True, text=True).returncode, o))
names = ("VERIFICATION-MAP-V0.2-R1-PREVIEW.json", "VERIFICATION-MAP-V0.2-R1-PREVIEW.md")
rec(S, "preview deterministic (two runs byte-identical)", all(rc == 0 for rc, _ in outs) and all(open(os.path.join(outs[0][1], n), "rb").read() == open(os.path.join(outs[1][1], n), "rb").read() for n in names))
pj = json.load(open(os.path.join(outs[0][1], names[0])))
rec(S, "preview headline statements", pj["headline"] == ["Restricted A1-R: conditional analytical qualification.", "Full BQS: QSEC128-NOT-ESTABLISHED."])
rec(S, "preview: machine-checked count 0; statuses unchanged; PCD on every node", pj["machine_checked_bqs_proof_count"] == 0 and
    {n["id"]: n["canonical_status"] for n in pj["nodes"]} == {p["id"]: p["status"] for p in canon["obligations"]["obligations"]} and all(n["proof_context_digest"].startswith("pcd1:") for n in pj["nodes"]))
rec(S, "preview: overlays PROPOSED-NOT-MERGED; not presented as machine-verified", len(pj["proposed_overlays"]) == 3 and all(o["state"] == "PROPOSED-NOT-MERGED" for o in pj["proposed_overlays"])
    and "not a machine-verified cryptographic proof" in open(os.path.join(outs[0][1], names[1])).read())
committed = os.path.join(HERE, "preview")
if os.path.isfile(os.path.join(committed, names[0])):
    rec(S, "committed preview equals regenerated preview", all(open(os.path.join(committed, n), "rb").read() == open(os.path.join(outs[0][1], n), "rb").read() for n in names))
rec(S, "no bytecode or cache directories in the R1 source directory", not any(n == "__pycache__" or n.endswith(".pyc") for _, ds, fs in os.walk(HERE) for n in ds + fs))
print()
for k in sorted(counts): print(f"SUMMARY {k}: {counts[k][1]}/{counts[k][0]} passed")
new_t = sum(v[0] for k, v in counts.items() if k != "H-historical"); new_ok = sum(v[1] for k, v in counts.items() if k != "H-historical")
print(f"HISTORICAL FV-001 SUITE: {HIST[0]}/{HIST[1]} passed")
print(f"NEW R1 CHECKS: {new_ok}/{new_t} passed, {new_t - new_ok} failed"); sys.exit(0 if not fails else 1)
