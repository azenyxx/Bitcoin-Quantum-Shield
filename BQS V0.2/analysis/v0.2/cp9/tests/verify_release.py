#!/usr/bin/env python3
"""Validate CP9 publication integrity and optionally reproduce existing proof/arithmetic checks."""
import argparse, hashlib, json, os, re, shutil, subprocess, tempfile
from pathlib import Path, PurePosixPath

ROOT = Path(__file__).resolve().parents[4]
BASE = ROOT / 'analysis/v0.2/cp9'
MAN = ROOT / 'docs/manifests/PUBLIC-RELEASE-MANIFEST-V0.2-CP9.sha256'

def check(ok, message):
    if not ok:
        raise SystemExit('FAIL: ' + message)

def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def static_checks():
    seen = set()
    for row in MAN.read_text().splitlines():
        h, name = row.split('  ', 1)
        p = PurePosixPath(name)
        check(not p.is_absolute() and '..' not in p.parts and name not in seen, name)
        seen.add(name)
        check((ROOT/name).is_file() and digest(ROOT/name) == h, name)
    inv = json.loads((BASE/'formal/inventory.json').read_text())
    total = 0
    for m in inv['modules']:
        path = BASE/'formal'/m['module']
        text = path.read_text()
        check(digest(path) == m['sha256'], m['module'] + ' source identity')
        check(len(re.findall(r'^theorem\s+', text, re.M)) == m['declarations'], m['module'] + ' theorem count')
        ax = (ROOT/m['evidence']/'axiom-inventory.txt').read_text()
        lines = [l for l in ax.splitlines() if 'depends on axioms:' in l or 'does not depend on any axioms' in l]
        check(len(lines) == m['declarations'] and 'sorryAx' not in ax, m['module'] + ' recorded axiom count')
        for l in lines:
            if 'depends on axioms:' in l:
                a = l.split('depends on axioms: [', 1)[1].rstrip(']').split(', ')
                check(set(a) <= {'propext','Classical.choice','Quot.sound'}, 'unexpected axiom')
        total += m['declarations']
    check(total == inv['historical_checked_declarations'] == 108, 'historical declaration total')
    for rel, rec in json.loads((BASE/'evidence/public-provenance.json').read_text())['source_copies'].items():
        check(digest(ROOT/rel) == rec['sha256'], 'provenance: ' + rel)
    q = json.loads((BASE/'quantitative/assessment.json').read_text())
    check(all(v == 'OPEN' for v in q['canonical_profiles'].values()), 'canonical scope')
    print(f'PASS: {len(seen)} manifest entries; 5 frozen modules; 108 historical declaration/axiom records; provenance and scope')
    return inv

def lean_check(inv):
    lean = shutil.which('lean')
    check(lean is not None, 'Lean not installed; optional check unavailable')
    version = subprocess.check_output([lean,'--version'],text=True)
    check('version 4.24.0' in version, 'expected Lean 4.24.0: '+version)
    with tempfile.TemporaryDirectory(prefix='bqs-cp9-lean-') as tmp:
        p = Path(tmp)
        for m in inv['modules']:
            shutil.copy2(BASE/'formal'/m['module'],p/m['module'])
        env = dict(os.environ, LEAN_PATH=str(p))
        for m in inv['modules']:
            name = m['module']
            result = subprocess.run([lean,'-o',str(Path(name).with_suffix('.olean')),name],cwd=p,env=env,capture_output=True,text=True,timeout=120)
            log = result.stdout+result.stderr
            check(result.returncode==0 and 'sorryAx' not in log and not re.search(r'(?m)^.*(?:error|warning):',log), name+'\n'+log)
            ax = [l for l in log.splitlines() if 'depends on axioms:' in l or 'does not depend on any axioms' in l]
            check(len(ax)==m['declarations'],name+' new axiom count')
            for l in ax:
                if 'depends on axioms:' in l:
                    check(set(l.split('depends on axioms: [',1)[1].rstrip(']').split(', ')) <= {'propext','Classical.choice','Quot.sound'},name+' unexpected axiom')
            print(f'PASS: {name} ({len(ax)} declarations)')

def numeric_check():
    compiler = os.environ.get('CXX','c++')
    calc = BASE/'quantitative/astra/calc'
    flags = []
    brew = shutil.which('brew')
    if brew:
        r = subprocess.run([brew,'--prefix','gmp'],capture_output=True,text=True,timeout=30)
        if r.returncode == 0 and Path(r.stdout.strip(),'include','gmpxx.h').is_file():
            flags = ['-I'+r.stdout.strip()+'/include','-L'+r.stdout.strip()+'/lib']
    with tempfile.TemporaryDirectory(prefix='bqs-cp9-numeric-') as tmp:
        exe = Path(tmp)/'numeric'
        subprocess.run([compiler,'-std=c++20','-O2','-Wall','-Wextra','-Wpedantic',*flags,str(calc/'cp9q2_astra_numeric.cpp'),'-lgmpxx','-lgmp','-o',str(exe)],check=True,timeout=120)
        result = subprocess.check_output([str(exe)],text=True,timeout=30)
        check(json.loads(result)==json.loads((calc/'numeric-results.json').read_text()),'numeric output differs')
        check(json.loads(result)['checks_pass'] is True,'numerical checks failed')
        print('PASS: C++20/GMP arithmetic matches archived independent audit')

if __name__ == '__main__':
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument('--lean',action='store_true')
    ap.add_argument('--numeric',action='store_true')
    args = ap.parse_args()
    inv = static_checks()
    if args.lean: lean_check(inv)
    else: print('NOT RUN: fresh Lean proof check (use --lean)')
    if args.numeric: numeric_check()
    else: print('NOT RUN: C++ arithmetic (use --numeric)')
