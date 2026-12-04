"""BQS-001 CP8E-R1 (F-131): deterministic portable evidence index v3 (F-136: sorted directory walk; v2 preserved). Uses the frozen provenance snapshot (docs/audit/provenance/RC1-PROVENANCE.json) and the
verified archive-hash ledger (docs/report/HISTORICAL-ARCHIVE-HASHES.sha256) instead of git history or local archive-hash files. v1 is preserved.
Usage: python3 -I scripts/release/build_evidence_index_v3.py <repo-root> <out.json> <out.md>"""
import json, os, re, subprocess, sys
ROOT, OJ, OM = sys.argv[1:4]; E = os.path.join(ROOT, "evidence/checkpoints")
CPS = ["CP1", "CP2", "CP3", "CP4", "CP5", "CP6", "CP7", "CP8A", "CP8B", "CP8C", "CP8D-A", "CP8D-B", "CP8D-B-R1", "CP8D-A-R1", "CP8D-A-R2", "CP8D-A-R3"]
PROV = json.load(open(os.path.join(ROOT, "docs/audit/provenance/RC1-PROVENANCE.json")))
LEDGER = {l.split()[1]: l.split()[0] for l in open(os.path.join(ROOT, "docs/report/HISTORICAL-ARCHIVE-HASHES.sha256")) if l.strip() and not l.startswith("#")}
log = PROV["log"]; files = sorted(os.listdir(E))
def first(pat, text):
    m = re.search(pat, text); return m.group(0).strip() if m else None
out = []
for cp in CPS:
    pre = cp + "-"; own = [f for f in files if f.startswith(pre) and not any(f.startswith(o + "-") for o in CPS if o != cp and o.startswith(cp + "-"))]
    rep = os.path.join(E, cp + "-REPORT.md"); txt = open(rep, encoding="utf-8", errors="replace").read() if os.path.exists(rep) else ""
    ah = LEDGER.get(f"BQS-{cp}-source.tar.gz")
    commits = [l for l in log if re.search(r"\b" + re.escape(cp) + r"\b(?![-\w])", l)]
    sub = os.path.join(E, cp.lower()); 
    out.append(dict(checkpoint=cp, report=f"evidence/checkpoints/{cp}-REPORT.md" if txt else None,
        reported_status=first(r"\*\*STATUS:[^\n]*|STATUS:[^\n]{0,160}", txt), qsec_or_verdict=first(r"(QSEC[0-9A-Z-]*(NOT-ESTABLISHED|QUALIFIED|BELOW-TARGET)[^\n]{0,40})", txt),
        archive_sha256=ah, archive_sha256_note=None if ah else "not available (absent from the verified ledger)",
        manifest=f"evidence/checkpoints/{cp}-MANIFEST.sha256" if os.path.exists(os.path.join(E, cp + "-MANIFEST.sha256")) else None,
        test_results=[f"evidence/checkpoints/{f}" for f in own if re.search(r"TEST|RESULT|SUITE|BENCH", f)], mathematical_results=[f"evidence/checkpoints/{f}" for f in own if "MATHEMATICAL" in f],
        evidence_subdir=f"evidence/checkpoints/{cp.lower()}" if os.path.isdir(sub) else None, commits=commits or ["not available (checkpoint predates or is outside the commit log)"],
        independent_supervisor_disposition="as recorded in the next checkpoint's specification (Owner-supplied text); not stored in the repository unless quoted in a report",
        failed_or_incomplete_attempts=[f"evidence/checkpoints/{os.path.relpath(os.path.join(dp, f), E)}" for dp, _, fs in sorted(os.walk(sub)) for f in sorted(fs) if re.search(r"fail|error|run1|stale", f, re.I)] if os.path.isdir(sub) else []))
json.dump(dict(generated_by="scripts/release/build_evidence_index_v3.py", head=PROV["revision"], checkpoints=out), open(OJ, "w"), indent=1)
with open(OM, "w") as f:
    f.write("# Research Evidence Index v3 (portable, deterministic; from the frozen provenance snapshot and verified hash ledger; missing items are recorded, not reconstructed)\n\nMachine-readable: [RESEARCH-EVIDENCE-INDEX-V3.json](RESEARCH-EVIDENCE-INDEX-V3.json). Historical evidence only; newly executed CP8E evidence is in evidence/checkpoints/CP8E-TEST-RESULTS.txt.\n\n| Checkpoint | Reported status | Archive SHA-256 | Manifest | Test / math evidence | Commits | Failed / incomplete attempts |\n|---|---|---|---|---|---|---|\n")
    for c in out: f.write(f"| {c['checkpoint']} | {(c['reported_status'] or 'not recorded in report header')[:110].replace('|','/')} | {c['archive_sha256'] or 'not available'} | {c['manifest'] or 'not available'} | {', '.join(x.split('/')[-1] for x in c['test_results'] + c['mathematical_results']) or '—'} | {'; '.join(x[:60] for x in c['commits'])[:160].replace('|','/')} | {len(c['failed_or_incomplete_attempts'])} logged |\n")
print("evidence index:", len(out), "checkpoints;", sum(1 for c in out if c["archive_sha256"]), "with archive hash;", sum(1 for c in out if c["report"]), "with report")
