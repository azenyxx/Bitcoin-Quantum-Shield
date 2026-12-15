"""BQS-001 CP8C: run each synthetic scenario through the v0.1 (CP7-semantics) and v0.2 Shield binaries and project the
security-relevant fields. Establishes original defects (v0.1) and corrected behaviour (v0.2). Usage: <old> <new> <dir>"""
import json, os, subprocess, sys
OLD, NEW, D = sys.argv[1:4]
CMD = {'s01': 'scan', 's02': 'scan', 's03': 'scan', 's04': 'scan', 's05': 'scan', 's06': 'policy-check', 's07': 'plan', 's08': 'plan', 's09': 'plan', 's10': 'plan',
       's11': 'plan', 's12': 'plan', 's13': 'scan', 's14': 'scan', 's15': 'policy-check', 's16': 'plan'}
def run(binary, cmd, path):
    args = [binary, cmd, '--input', path, '--json'] + (['--fee-rate', '2'] if cmd == 'plan' else [])
    p = subprocess.run(args, capture_output=True, text=True, timeout=120); out = p.stdout + p.stderr
    try: j = json.loads(p.stdout)
    except Exception: j = None
    if j is None: proj = 'NON-JSON: ' + out.strip()[:90]
    elif 'error_code' in j: proj = 'ERROR ' + j['error_code']
    elif cmd == 'scan': proj = 'risks=' + ','.join(a['risk'] for a in j['assessments'])
    elif cmd == 'plan': proj = 'PLAN weight=%d outputs_sum=%d status=%s' % (j['estimated_weight_wu'], sum(o['amount_sat'] for o in j['outputs']), j.get('plan_status', 'n/a (v0.1)'))
    else: proj = 'findings=' + ','.join(sorted({f['code'] for f in j['findings']}))
    echo = ('SECRETSYNTH' in out) or ('KKKKKKKKKK' in out)
    return p.returncode, proj, echo
rows = []
for f in sorted(os.listdir(D)):
    sid = f[:3]; path = os.path.join(D, f); cmd = CMD[sid]
    o = run(OLD, cmd, path); n = run(NEW, cmd, path)
    rows.append((f[:-5], cmd, o, n))
    print(f"{f[:-5]:<38} {cmd:<12} | v0.1 rc={o[0]} {o[1][:70]}{' [ECHOES INPUT]' if o[2] else ''}\n{'':<51} | v0.2 rc={n[0]} {n[1][:70]}{' [ECHOES INPUT]' if n[2] else ''}")
