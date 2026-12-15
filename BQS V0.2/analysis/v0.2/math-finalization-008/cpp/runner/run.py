"""Run all frozen components. Optional argument selects an empty output directory."""
import hashlib, json, re, subprocess, sys, tempfile
from pathlib import Path
root=Path(__file__).resolve().parents[2]
out=Path(sys.argv[1]) if len(sys.argv)>1 else Path(tempfile.mkdtemp(prefix="bqs-reference-"))
out.mkdir(exist_ok=True,parents=True)
if any(out.iterdir()): raise SystemExit("Select an empty output directory")
sources={line.split(None,1)[1]:line.split()[0] for line in (root/'frozen-source-identities.sha256').read_text().splitlines()}
version=subprocess.check_output(['c++','--version'],text=True)
(out/'compiler.txt').write_text(version)
results=[]
with tempfile.TemporaryDirectory() as tmp:
 for i,field,expected in [(1,'tests',11),(2,'checks_passed',12),(4,'passed_vectors',20),(5,'passed',12),(7,None,87)]:
  src,=(root/'cpp/reference'/str(i)).glob('*.cpp')
  archive_path,=[k for k in sources if k.endswith('/cpp/'+src.name)]
  digest=hashlib.sha256(src.read_bytes()).hexdigest()
  if digest!=sources[archive_path]:raise SystemExit("Source digest mismatch")
  binary=Path(tmp)/src.stem
  cmd=['c++','-std=c++20','-Wall','-Wextra','-Wpedantic','-Werror',str(src),'-o',str(binary)]
  if i in (1,2,5):cmd+=['-lgmpxx','-lgmp']
  build=subprocess.run(cmd,capture_output=True,text=True)
  (out/(src.stem+'.build.log')).write_text(' '.join(cmd)+'\n'+build.stdout+build.stderr)
  row=dict(component=src.stem,original=archive_path,sha256=digest,build_exit=build.returncode,execution_exit=None,passed=False)
  if build.returncode==0:
   run=subprocess.run([binary],capture_output=True,text=True)
   (out/(src.stem+'.run.log')).write_text(run.stdout+run.stderr)
   row['execution_exit']=run.returncode
   if run.returncode==0:
    observed=json.loads(run.stdout)[field] if field else int(re.fullmatch(r'layout assertions passed: (\d+)\s*',run.stdout)[1])
    row.update(assertions=observed,passed=observed==expected)
  results.append(row)
(out/'results.json').write_text(json.dumps(results,indent=2)+'\n')
print(out)
raise SystemExit(int(not all(r['passed'] for r in results)))
