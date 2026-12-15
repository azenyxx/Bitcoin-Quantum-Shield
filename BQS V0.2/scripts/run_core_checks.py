"""BQS CP2: run harness on every paired job (consensus vs policy flag sets) and every negative vector (consensus)."""
import sys, json, subprocess, os
H, jobs = sys.argv[1], sys.argv[2]
for ln in open(jobs):
    if not (ln.startswith('JOB') or ln.startswith('NEG')): continue
    kind, js = ln.split(' ', 1); j = json.loads(js)
    sets = ['consensus', 'standard', 'standard_minus_constscriptcode', 'standard_minus_nullfail_constscriptcode'] if kind == 'JOB' else ['consensus']
    for fs in sets:
        r = subprocess.run([H, 'verify', j['file'], str(j['nin']), j['spk'], str(j['amount']), fs], capture_output=True, text=True, timeout=60)
        print(kind, j.get('mutation', 'original'), os.path.basename(j['file'])[:30], 'in', j['nin'], 'spk_len', j['spk_len'], r.stdout.strip() or r.stderr.strip()[:200])
