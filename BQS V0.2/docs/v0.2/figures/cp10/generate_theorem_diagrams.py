#!/usr/bin/env python3
"""Additive BQS README supplement; Python 3 standard library only."""
from pathlib import Path
from xml.sax.saxutils import escape
import argparse, hashlib, re, subprocess

DIR = Path('docs/v0.2/figures/cp10')
MAN = Path('docs/manifests/PUBLIC-UPDATE-MANIFEST-V0.2-CP10.sha256')
GEN = DIR / 'generate_theorem_diagrams.py'
B, G, R, P, O, GR = '#1F77B4', '#2CA02C', '#D62728', '#9467BD', '#FF7F0E', '#7F7F7F'

class Fig:
    def __init__(self, title, h):
        self.h=h
        self.a=[f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 820 {h}" width="820" height="{h}" role="img">',f'<title>{escape(title)}</title>', '<rect width="100%" height="100%" fill="white"/>', '<g font-family="Georgia, Times New Roman, serif" fill="#111111">']
        self.text(410,30,title,23)
    def text(self,x,y,s,size=17,color='#111111',anchor='middle'):
        self.a.append(f'<text x="{x}" y="{y}" font-size="{size}" fill="{color}" text-anchor="{anchor}">{escape(s)}</text>')
    def rect(self,x,y,w,h,stroke=GR,fill='white'):
        self.a.append(f'<rect x="{x}" y="{y}" width="{w}" height="{h}" fill="{fill}" stroke="{stroke}" stroke-width="1.1"/>')
    def box(self,x,y,w,h,lines,stroke=GR,fill='white',size=17):
        self.rect(x,y,w,h,stroke,fill)
        for i,s in enumerate(lines): self.text(x+w/2,y+h/2+size*.34+(i-(len(lines)-1)/2)*(size+5),s,size)
    def path(self,d,color=GR,sw=1.2,extra=''):
        self.a.append(f'<path d="{d}" fill="none" stroke="{color}" stroke-width="{sw}" {extra}/>')
    def arrow(self,x1,y1,x2,y2,color=GR):
        self.path(f'M{x1} {y1} L{x2} {y2}',color)
        if y1==y2:
            self.a.append(f'<polygon points="{x2},{y2} {x2-9},{y2-4} {x2-9},{y2+4}" fill="{color}"/>')
        else: self.a.append(f'<polygon points="{x2},{y2} {x2-4},{y2-9} {x2+4},{y2-9}" fill="{color}"/>')
    def finish(self): return ('\n'.join(self.a+['</g>','</svg>'])+'\n').encode()

def diagrams():
    out={}
    f=Fig('Shared-oracle domain model',253)
    f.box(260,48,300,50,['Ideal SHA-512 oracle'],GR,'#F5F5F5',20)
    f.path('M410 98 V124 M110 124 H710')
    for i,(label,val,col) in enumerate([('Leaf domain','H320',B),('Branch domain','H320',B),('Context domain','512-bit digest',P),('Remaining domain','Other inputs',GR)]):
        x=18+200*i; f.path(f'M{x+92} 124 V148'); f.rect(x,148,184,62,col); f.text(x+92,172,label,17); f.text(x+92,194,val,16,col)
    f.text(410,239,'Conceptual partition; concrete shared-oracle simulation remains conditional.',14)
    out['fig-shared-oracle-model.svg']=f.finish()
    f=Fig('Integrated H320 bound structure',340)
    for i,(label,val) in enumerate([('Domain','ε_domain'),('Duplicate','ε_duplicate'),('Collision','ε_collision')]):
        x=30+i*260; f.box(x,50,240,58,[label,val],GR,'#F5F5F5'); f.path(f'M{x+120} 108 V120')
    f.path('M150 120 H670 M670 120 H795 V289 H710')
    f.box(30,139,370,52,['Reference acceptance term'],B,'#F2F7FB')
    f.box(420,139,370,52,['Averaged predictability term'],G,'#F3F8F2')
    f.path('M215 191 V211 H605 V191 M410 211 V228')
    f.box(132,228,556,48,['Hybrid square including the cross term'],B,'white')
    f.path('M410 276 V289'); f.path('M410 289 H710'); f.arrow(410,289,410,301)
    f.box(115,301,590,31,['Three exceptional terms + hybrid bound'],GR,'white',16)
    out['fig-integrated-h320-structure.svg']=f.finish()
    f=Fig('Conditional event transfer',310)
    f.rect(65,48,690,220,GR); f.text(80,70,'Common probability space Ω',16,anchor='start')
    # W_can is a subset of the union by construction: both outer ellipses
    # contain the entire dashed ellipse's corresponding half.
    f.a.append(f'<ellipse cx="300" cy="163" rx="200" ry="82" fill="{B}" fill-opacity="0.09" stroke="{B}" stroke-width="1.5"/>')
    f.a.append(f'<ellipse cx="520" cy="163" rx="200" ry="82" fill="{R}" fill-opacity="0.07" stroke="{R}" stroke-width="1.5"/>')
    f.a.append('<ellipse cx="410" cy="163" rx="170" ry="43" fill="none" stroke="#111111" stroke-width="1.6" stroke-dasharray="6 4"/>')
    f.text(241,112,'W_res',20,B); f.text(589,112,'B',20,R); f.text(410,169,'W_can',20)
    f.text(410,259,'W_can ⊆ W_res ∪ B',17); f.text(410,294,'Schematic event inclusion; areas are not probabilities.',14)
    out['fig-conditional-event-transfer.svg']=f.finish()
    f=Fig('Common-simulation composition',231)
    for i,(label,sym,col) in enumerate([('Simulation gap','δᵢ',P),('Exceptional events','eᵢ',R),('Component bounds','Σ bᵢⱼ',B)]):
        x=28+260*i; f.rect(x,50,244,70,col); f.text(x+122,75,label,17); f.text(x+122,102,sym,20,col); f.path(f'M{x+122} 120 V140')
    f.path('M150 140 H670 M410 140 V160')
    f.box(183,160,454,49,['Uᵢ = min(1, δᵢ + eᵢ + Σ bᵢⱼ)'],B,'#F2F7FB',19)
    out['fig-common-simulation.svg']=f.finish()
    f=Fig('Serialization and projection identities',280)
    f.text(410,63,'x = (x₁, x₂, x₃, x₄)',20); f.arrow(410,72,410,99); f.text(427,91,'E',15)
    for i in range(4): f.box(50+180*i,100,180,48,[f'Field {i+1}'],B if i==2 else GR,'#DCEAF5' if i==2 else '#F5F5F5',19)
    f.arrow(500,148,500,183,B); f.text(518,169,'P₃',16,B)
    f.box(430,185,140,40,['x₃'],B,'white',20); f.text(410,257,'P₃(E(x)) = x₃',19)
    out['fig-serialization-projection.svg']=f.finish()
    f=Fig('Abstract lifecycle invariant preservation',270)
    for i in range(4):
        x=85+i*216; f.a.append(f'<circle cx="{x}" cy="100" r="36" fill="#F2F7FB" stroke="{B}" stroke-width="1.5"/>'); f.text(x,107,'S'+str(i),22); f.text(x,155,f'I(S{i}) holds',15,G)
        if i<3: f.arrow(x+36,100,x+180,100); f.text(x+108,85,'Transition',14)
    f.box(42,180,736,55,['Base case + invariant-preserving transitions','⇒ Invariant holds over reachable abstract states'],GR,'white',17)
    f.text(410,256,'The result assumes the specified transition system.',14)
    out['fig-lifecycle-invariant-preservation.svg']=f.finish()
    return {DIR/k:v for k,v in out.items()}

def fig(name, alt, caption):
    return f'<p align="center"><img src="{DIR/name}" alt="{alt}" width="820"></p>\n\n<p align="center"><em>{caption}</em></p>\n\n'

# Original lines are never replaced. Each insertion has a unique anchor.
INSERTS = [
    ('### 3.4. Shared-oracle and integrated H320 theorem (CP2D–CP2F)',r'''#### 3.3.1. Higher-moment lemma and Theorem E — derivation

Under the historical CP2E Model A assumptions, the leaf representation is a bijection of the public seed and root with fixed framing. The fourth-moment and Jensen step, with the registered uniform collision bound over the public seed, gives:

$$
\mathrm{Pred}_{\mathrm{avg}}(\ell\mid R)\leq 2^{-192}P_{\mathrm{4coll}}^{1/4}.
$$

The factor $2^{-192}$ is essential. Substitution of the Lemma K collision bound above gives Theorem E with denominator $2^{384}$. These are conditional results of the historical model, not a new proof of concrete circuit applicability. See the [V0.2 technical report, section 7](docs/v0.2/BQS-TECHNICAL-RESEARCH-REPORT-V0.2.md#7-higher-moment-leaf-entropy-cp2e).

#### 3.3.2. Static evaluation inventory

<div align="center">
<table align="center">
<thead><tr><th align="center">Oracle</th><th align="center">Message-level evaluations</th></tr></thead>
<tbody>
<tr><td align="center">SHA-256</td><td align="center">274,432</td></tr>
<tr><td align="center">SHA-512</td><td align="center">511</td></tr>
<tr><td align="center"><strong>Total</strong></td><td align="center"><strong>274,943</strong></td></tr>
</tbody>
</table>
</div>

The inventory is statically derived; it is not an instrumented measurement.

'''),
    ('### 3.5. V7 exact arithmetic and restricted A1-R','#### 3.4.1. Shared-oracle domain model\n\n'+fig('fig-shared-oracle-model.svg','Conceptual shared SHA-512 oracle partition','Figure 3a. Conceptual domain partition; concrete shared-oracle simulation remains conditional.')+'#### 3.4.2. Integrated theorem structure\n\n'+fig('fig-integrated-h320-structure.svg','Integrated conditional H320 bound components','Figure 3b. Three exceptional-event terms and the full hybrid square, including its cross term.')),
    (r'The shared simulation gap is counted once only for an actually common simulation. Unknown terms are not zero.', '#### 3.6.1. Conditional event transfer and common simulation\n\n'+fig('fig-conditional-event-transfer.svg','Conditional event inclusion in a common probability space','Figure 6a. Schematic event inclusion; areas are not probabilities.')+fig('fig-common-simulation.svg','Conditional common-simulation composition','Figure 6b. Composition under a justified common simulation; unknown terms remain unknown.')),
    ('### 3.7. CP9 formal structural verification','#### 3.6.2. Serialization and projection identities\n\n'+fig('fig-serialization-projection.svg','Fixed-field projection and serialization identity','Figure 6c. Generic structural projection, not a claim of hash injectivity.')),
    (r'I(S_0)\land(\forall S,S\': I(S)\land\mathrm{Transition}(S,S\')\Rightarrow I(S\'))\Rightarrow\forall S\in\mathrm{Reachable}(S_0):I(S).'.replace("\\'", "'")+'\n$$\n\n', None),
]
# The invariant equation is matched literally, including its closing delimiter.
INV = "I(S_0)\\land(\\forall S,S': I(S)\\land\\mathrm{Transition}(S,S')\\Rightarrow I(S'))\\Rightarrow\\forall S\\in\\mathrm{Reachable}(S_0):I(S).\n$$\n\n"
INSERTS[-1]=(INV, '#### 14.1.1. Inductive invariant preservation\n\n'+fig('fig-lifecycle-invariant-preservation.svg','Inductive invariant preservation across abstract states','Figure 11a. Inductive preservation in the specified abstract transition system.'))

def digest(b): return hashlib.sha256(b).hexdigest()
def git_blob(b): return hashlib.sha1(b'blob '+str(len(b)).encode()+b'\0'+b).hexdigest()

def prepare(root):
    rd=root/'README.md'; manifest=root/MAN
    old=rd.read_bytes(); text=old.decode('utf-8'); original=text
    if '#### 3.3.1. Higher-moment lemma and Theorem E' in text: raise SystemExit('Supplement already present; no changes made.')
    if re.findall(r'(?m)^## (\d+)\.',text)!=list(map(str,range(1,23))): raise SystemExit('Unexpected section numbering; no changes made.')
    if not all(x in text for x in ['fig-proof-closure.svg','### 3.3. Averaged predictability and Lemma K (CP2E)','## 22. Support the research']): raise SystemExit('Unexpected README baseline; no changes made.')
    for anchor, addition in INSERTS:
        if text.count(anchor)!=1: raise SystemExit('Missing or ambiguous anchor: '+anchor[:100])
        if anchor==INV: text=text.replace(anchor,anchor+addition,1)
        else: text=text.replace(anchor,addition+anchor,1)
    # Prove the edit is insertion-only, including all previous formula bytes.
    recovered=text
    for _,addition in reversed(INSERTS):
        assert recovered.count(addition)==1
        recovered=recovered.replace(addition,'',1)
    assert recovered==original
    assert text.split('## 22. Support the research',1)[1]==original.split('## 22. Support the research',1)[1]
    assert re.findall(r'(?m)^## (\d+)\.',text)==list(map(str,range(1,23)))
    assert r'\operatorname{' not in text
    files=diagrams(); files[GEN]=Path(__file__).read_bytes(); files[Path('README.md')]=text.encode('utf-8')
    for p in files:
        if p!=Path('README.md') and (root/p).exists(): raise SystemExit('Refusing to overwrite existing file: '+str(p))
    m=manifest.read_text(encoding='utf-8').splitlines(); entries={}
    for line in m:
        h,sep,name=line.partition('  ')
        if not sep or not re.fullmatch('[0-9a-f]{64}',h) or name in entries: raise SystemExit('Unexpected manifest entry: '+line)
        entries[name]=h
    if entries.get('README.md')!=digest(old): raise SystemExit('Current README does not match manifest; no changes made.')
    for p,b in files.items():
        if p!=Path('README.md') and str(p) in entries: raise SystemExit('Unexpected preexisting manifest entry: '+str(p))
        entries[str(p)]=digest(b)
    files[MAN]=(''.join(f'{h}  {n}\n' for n,h in sorted(entries.items()))).encode()
    return files

def main():
    ap=argparse.ArgumentParser(); ap.add_argument('--repo',type=Path,default=Path('.')); ap.add_argument('--apply',action='store_true'); ap.add_argument('--generate-only',action='store_true'); a=ap.parse_args(); root=a.repo.resolve()
    if a.generate_only:
        for p,b in diagrams().items(): (root/p).parent.mkdir(parents=True,exist_ok=True); (root/p).write_bytes(b)
        print('Generated 6 deterministic SVG files'); return
    files=prepare(root)
    print('PASS: insertion-only README; 22 sections and support unchanged; 6 new SVG files; manifest prepared')
    for p,b in files.items(): print(p, digest(b))
    if not a.apply: print('Dry run only. Use --apply to write.'); return
    for p,b in files.items(): (root/p).parent.mkdir(parents=True,exist_ok=True); (root/p).write_bytes(b)
    print('PASS: applied. Inspect git diff before staging.')
if __name__=='__main__': main()
