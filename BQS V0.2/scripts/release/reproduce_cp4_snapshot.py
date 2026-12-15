#!/usr/bin/env python3
"""Reproduce path-bound public CP4 evidence in an isolated frozen R1 tree."""
import argparse
import hashlib
import io
from pathlib import Path
import shutil
import subprocess
import sys
import tarfile
import tempfile

REV = 'f5dfa7a77b8917d72b873947d343516db4eb9e94'
MAN = 'PUBLIC-RELEASE-MANIFEST-V0.2-CP4-R1.sha256'
MAN_SHA = '8df711a2b4913fce13c7c492805c1479cc63d4dc194fd95544c5961b576651f7'
FV_SHA = '213ce51ff95d2c1a538de1592754158bfe7760272b027565bcde66fd6863522a'

def digest(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()

def verify(root):
    manifest = root / MAN
    if digest(manifest) != MAN_SHA:
        raise SystemExit('Unexpected historical manifest digest')
    expected = set()
    for line in manifest.read_text().splitlines():
        sha, name = line.split('  ', 1)
        p = root / name
        if name in expected or not p.is_file() or digest(p) != sha:
            raise SystemExit('Historical file mismatch: ' + name)
        expected.add(name)
    actual = {p.relative_to(root).as_posix() for p in root.rglob('*') if p.is_file()}
    if actual != expected | {MAN}:
        raise SystemExit('Historical tree inventory mismatch')
    print(f'Historical R1 manifest: {len(expected)}/{len(expected)} PASS', flush=True)

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--snapshot-dir', type=Path, help='Extracted complete R1 archive (offline alternative)')
    parser.add_argument('--fv-archive', type=Path, help='Original FV-001 delta archive for R1 regression suite')
    parser.add_argument('command', nargs=argparse.REMAINDER)
    args = parser.parse_args()
    fv = args.fv_archive.resolve() if args.fv_archive else None
    if fv and digest(fv) != FV_SHA:
        raise SystemExit('Unexpected FV-001 archive digest')
    with tempfile.TemporaryDirectory(prefix='bqs-r1-') as tmp:
        root = Path(tmp) / 'snapshot'
        if args.snapshot_dir:
            shutil.copytree(args.snapshot_dir.resolve(), root)
        else:
            root.mkdir()
            repo = Path(__file__).resolve().parents[2]
            data = subprocess.check_output(['git','-C',str(repo),'archive','--format=tar',REV])
            with tarfile.open(fileobj=io.BytesIO(data)) as tar:
                for m in tar.getmembers():
                    if (not (m.isfile() or m.isdir()) or Path(m.name).is_absolute() or '..' in Path(m.name).parts):
                        raise SystemExit('Unexpected historical archive member')
                tar.extractall(root)
        verify(root)
        def run(path, *extra, expected=0):
            cmd = [sys.executable, '-B', '-I', path, *extra]
            print('Running:', ' '.join(cmd), flush=True)
            result = subprocess.run(cmd, cwd=root)
            if result.returncode != expected:
                raise SystemExit(f'Unexpected exit {result.returncode}; expected {expected}: {path}')
        command = args.command[1:] if args.command[:1] == ['--'] else args.command
        if command:
            return subprocess.call(command, cwd=root)
        for path in ('research/v0.2/cp2f/bqs_qsec_models_v7.py','research/v0.2/cp2e/cp2e_eval.py','research/v0.2/cp4a/cp4a_feasibility.py','research/v0.2/cp4b/cp4b_bounds.py'):
            run(path)
        run('research/v0.2/cp3a/cp3a_evidence.py', '.')
        run('research/formal-verification/v0.2/test_fvmap_v02.py', '.')
        if fv:
            run('research/formal-verification/v0.2-r1/test_fvmap_v02r1.py', '.', str(fv))
        else:
            print('R1 regression suite not run: provide --fv-archive for the original FV-001 input.', flush=True)
        validator = 'research/formal-verification/v0.2-r1/fvmap_v02r1.py'
        run(validator, 'validate', '--root', '.', '--mode', 'legacy')
        run(validator, 'validate', '--root', '.', '--mode', 'strict', expected=1)
        print('Historical reproduction: PASS (strict mode failed as expected).')
    return 0

if __name__ == '__main__':
    sys.exit(main())
