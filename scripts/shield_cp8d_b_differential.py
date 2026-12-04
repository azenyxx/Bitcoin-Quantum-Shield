"""BQS-001 CP8D-B: v0.2 (CP8C baseline) vs v0.3 on scenarios s17..s21. Usage: <old> <new> <dir>"""
import json, os, subprocess, sys
OLD, NEW, D = sys.argv[1:4]
CMD = {'s17': 'plan', 's18': 'plan', 's19': 'scan', 's20': 'scan', 's21': 'policy-check'}
def run(b, cmd, path):
    p = subprocess.run([b, cmd, '--input', path, '--json'] + (['--fee-rate', '2'] if cmd == 'plan' else []), capture_output=True, text=True, timeout=120); out = p.stdout + p.stderr
    try: j = json.loads(p.stdout)
    except Exception: j = None
    if j is None: proj = 'NON-JSON'
    elif 'error_code' in j: proj = 'ERROR ' + j['error_code'] + ' ' + str(list(j['error'].values())[0] if isinstance(j['error'], dict) else '')[:60]
    elif cmd == 'scan': proj = 'risks=' + ','.join(a['risk'] for a in j['assessments']) + ' source=' + j['assessments'][0]['evidence_source'][:40]
    elif cmd == 'plan': proj = 'PLAN weight=%d' % j['estimated_weight_wu']
    else: proj = 'findings=' + ','.join(sorted({f['code'] for f in j['findings']}))
    return p.returncode, proj, 'SECRETSYNTH' in out
for f in sorted(os.listdir(D)):
    sid = f[:3]
    if sid not in CMD: continue
    o = run(OLD, CMD[sid], os.path.join(D, f)); n = run(NEW, CMD[sid], os.path.join(D, f))
    print(f"{f[:-5]:<34} {CMD[sid]:<12} | v0.2 rc={o[0]} {o[1][:95]}{' [ECHOES INPUT]' if o[2] else ''}\n{'':<47} | v0.3 rc={n[0]} {n[1][:95]}{' [ECHOES INPUT]' if n[2] else ''}")
