#!/usr/bin/env python3
"""Presentation-only rendering of frozen BQS V0.2/CP4 evidence.
Run with Python 3 and matplotlib 3.10.8. Original standard-library SVG generators remain untouched.
No mathematical models or acceptance predicates are modified.
"""
from pathlib import Path
import re
import matplotlib
matplotlib.use('Agg')
import matplotlib.pyplot as plt
from matplotlib.patches import FancyBboxPatch

OUT = Path(__file__).resolve().parent
ROOT = OUT.parents[3]
V7 = (ROOT/'research/v0.2/cp2f/V7-OUTPUT.txt').read_text()
E = (ROOT/'research/v0.2/cp2e/cp2e_eval_output.txt').read_text()
CP4 = (ROOT/'research/v0.2/cp4b/cp4b_bounds_output.txt').read_text()
plt.rcParams.update({'svg.fonttype':'none','svg.hashsalt':'bqs-cp4-polish-r1','font.family':'DejaVu Sans','font.size':11,'figure.facecolor':'white','axes.spines.top':False,'axes.spines.right':False,'axes.titlesize':14,'axes.labelsize':12,'xtick.labelsize':11,'ytick.labelsize':11,'legend.fontsize':10.5,'lines.linewidth':2.0,'lines.markersize':6,'savefig.facecolor':'white'})
BLUE, ORANGE, GREEN, RED, PURPLE, GRAY = '#1f77b4','#ff7f0e','#2ca02c','#d62728','#9467bd','#7f7f7f'

def save(fig,name):
    path = OUT/name
    fig.savefig(path, format='svg', metadata={'Date':None})
    path.write_text('\n'.join(line.rstrip() for line in path.read_text().splitlines())+'\n', encoding='utf-8')
    plt.close(fig)

def plot(title,xlabel,ylabel,foot):
    fig,ax=plt.subplots(figsize=(8,5.1))
    fig.subplots_adjust(left=.14,right=.96,top=.87,bottom=.26)
    ax.set(title=title,xlabel=xlabel,ylabel=ylabel); ax.grid(alpha=.22); ax.set_axisbelow(True)
    fig.text(.05,.045,foot,fontsize=10,va='bottom',linespacing=1.45,color='#333333')
    return fig,ax

# Figure 1: all 25 frozen rows are parsed; four depth curves as in original figure.
block=V7.split('== actual C=274943 ==')[1].split('== conservative')[0]
rows={(int(m[1]),int(m[2])):float(m[3].split()[-1]) for m in re.finditer(r'^2\^(\d+)\s+(\d+)\s+2\^\d+\s+\|\s+(.*?)\s+\|\s+(True|False)',block,re.M)}
assert len(rows)==25
fig,ax=plot('Integrated H320 success upper bound','log₂ T (designated target roots)','log₂ probability upper bound', 'V7, Q = 2¹²⁸; four depth curves nearly coincide. 50/50 stress scenarios ≤ 1/8.\nConditional A1-R model; theoretical populations, not physical attack cost.')
for d,c,m in zip([0,8,16,32],[BLUE,ORANGE,GREEN,PURPLE],['o','s','^','D']):
    ax.plot([0,10,20,30,40],[rows[(t,d)] for t in [0,10,20,30,40]],color=c,marker=m,markersize=5,fillstyle='none',label=f'Depth {d}')
ax.axhline(-3,color=RED,ls='--',label='Budget 1/8'); ax.axhline(-1,color=GRAY,ls=':',label='Acceptance 1/2')
ax.set(xticks=[0,10,20,30,40],ylim=(-65,3)); ax.legend(loc='lower right',ncol=2,frameon=True,framealpha=.96)
save(fig,'fig1-integrated-h320-bound.svg')

# Figure 2
pairs=[(int(m[2]),int(m[3])) for m in re.finditer(r'^2\^(\d+), 32, 2\^(\d+) \| (\d+) \|',E,re.M)]
m=re.search(r'\[\((\d+), (\d+), (\d+)\)\]',V7); d0=[(0,int(m[1])),(40,int(m[2]))]
slb=int(re.search(r's_lb=(\d+)',E)[1]); assert len(pairs)==5 and pairs[-1]==(72,int(m[3]))
fig,ax=plot('Sufficient conditional leaf entropy','log₂ L (honest committed leaves)','Required average min-entropy (bits)', 'CP2E / V7; sufficient thresholds for a conditional 1/8 commitment budget.\nEntropy bits are not quantum-security bits. Seed-source qualification remains open.')
for p,c,l in [(d0,BLUE,'Depth 0'),(pairs,ORANGE,'Depth 32')]:
    ax.plot(*zip(*p),color=c,marker='o',label=l)
    for x,y in p:
        offset=(-8,-15) if (x,y)==d0[-1] else (0,7)
        ax.annotate(str(y),(x,y),xytext=offset,textcoords='offset points',ha='center',fontsize=10)
ax.axhline(slb,color=GREEN,ls='--',label=f'Certified average ≥ {slb}')
ax.axhline(256,color=RED,ls=':',label='Worst-case pointwise = 256')
ax.set(xlim=(-3,78),ylim=(245,385),xticks=[0,10,20,30,40,50,60,70]); ax.legend(loc='upper left',frameon=True,framealpha=.96)
save(fig,'fig2-leaf-entropy-thresholds.svg')

# Figure 3
m=re.search(r'actual C ([\d.]+); C=2\^20 \(Lemma K\) ([\d.]+); supervisor form C=2\^20 ([\d.]+)',E)
labels=['Pointwise min-entropy','Required at stress envelope','Fourth moment: supervisor form','Lemma K: conservative C','Lemma K: actual C']
vals=[256,float(pairs[-1][1]),float(m[3]),float(m[2]),float(m[1])]
fig,ax=plt.subplots(figsize=(8,4.9)); fig.subplots_adjust(left=.39,right=.91,top=.86,bottom=.28)
ax.barh(range(5),[v-240 for v in vals],left=240,color=[RED,GRAY,PURPLE,BLUE,GREEN],height=.52)
ax.set(yticks=range(5),yticklabels=labels,xlim=(240,392),xticks=[240,260,280,300,320,340,360,380],xlabel='Conditional min-entropy (bits)',title='CP2E entropy bounds and sufficient threshold'); ax.invert_yaxis(); ax.grid(axis='x',alpha=.22); ax.set_axisbelow(True)
for i,v in enumerate(vals): ax.text(v+2,i,f'{v:.2f}',va='center',fontsize=10.5)
fig.text(.05,.045,'Stress case: T = 2⁴⁰, depth = 32, L = 2⁷². Axis begins at 240 bits.\nActual C = 274,943 (static inventory); conservative C = 2²⁰.\nConditional candidate bounds under A-SEED-IND; not security exponents.',fontsize=10,va='bottom',linespacing=1.4,color='#333333')
save(fig,'fig3-certified-entropy-vs-threshold.svg')

# Figure 4: readable, transposed matrix; long scope descriptions in report.
fig,ax=plt.subplots(figsize=(8.3,5.4)); ax.axis('off'); fig.subplots_adjust(left=.035,right=.965,top=.85,bottom=.24)
fig.suptitle('Security lifecycle qualification matrix (V0.2)',fontsize=14,y=.95)
headers=['Evidence','A1-R','A1','A2','A3','A4']
cells=[['Analytical\nbound','Conditional\n≤ 6 × 10⁻⁷','Partial','Not\nestablished','Not\nestablished','Not\nestablished'],['Numerical\n(V7)','50/50\n≤ 1/8','—','—','—','—'],['Implementation','L2 tests','L2 tests','L2 tests','L2 tests','L2 tests'],['Machine-\nchecked','0','0','0','0','0'],['Qualification','Conditional','Open gaps','Not\nqualified','Not\nqualified','Not\nqualified']]
tab=ax.table(cellText=cells,colLabels=headers,cellLoc='center',colLoc='center',colWidths=[.22,.156,.156,.156,.156,.156],bbox=[0,0,1,1]); tab.auto_set_font_size(False); tab.set_fontsize(11)
for (r,c),cell in tab.get_celld().items():
    cell.set_edgecolor('#c8cdd2'); cell.set_linewidth(.8); cell.set_facecolor('#ffffff' if r%2==0 else '#f5f7f9')
    if r==0 or c==0: cell.set_facecolor('#e8eef5'); cell.set_text_props(weight='bold')
    if r==5 and c>0: cell.set_facecolor('#e3f1df' if c==1 else '#fff1d4' if c==2 else '#f6e0e0'); cell.set_text_props(weight='bold')
fig.text(.04,.055,'A1-R: restricted pre-disclosure model. A1: canonical model.\nA2: disclosure; A3: adaptive signing; A4: key/root reuse.\nL2 harness evidence is not proof. Full BQS: QSEC128-NOT-ESTABLISHED.',fontsize=11,va='bottom',linespacing=1.5)
save(fig,'fig4-lifecycle-qualification-matrix.svg')

# Figure 5: vertical routing with separate left digest chain and right preview.
fig,ax=plt.subplots(figsize=(8.3,9.0)); ax.set(xlim=(0,100),ylim=(0,110)); ax.axis('off'); fig.subplots_adjust(left=.035,right=.965,top=.91,bottom=.06)
fig.suptitle('Formal verification architecture V0.2-R1',fontsize=14,y=.97)
fig.text(.5,.935,'Proof Context Digest (PCD) binding and evidence governance',ha='center',fontsize=11)
def box(x,y,w,h,title,sub='',fc='#f7f7f7'):
    ax.add_patch(FancyBboxPatch((x,y),w,h,boxstyle='round,pad=0.3,rounding_size=1',fc=fc,ec='#65717d',lw=1.0))
    ax.text(x+w/2,y+h*.68 if sub else y+h/2,title,ha='center',va='center',fontsize=11,weight='bold')
    if sub: ax.text(x+w/2,y+h*.32,sub,ha='center',va='center',fontsize=10,linespacing=1.2)
def arrow(x1,y1,x2,y2): ax.annotate('',(x2,y2),(x1,y1),arrowprops={'arrowstyle':'-|>','lw':1.4,'color':'#53616c','shrinkA':0,'shrinkB':0,'mutation_scale':11})
def line(x1,y1,x2,y2): ax.plot([x1,x2],[y1,y2],color='#53616c',lw=1.4)
box(1,97,30,12,'Pinned registries','27 obligations · 14 assumptions\n12 TCB components','#e8eef5')
box(35,97,30,12,'Evidence','Allowlisted types\nPinned legacy evidence','#e8eef5')
box(69,97,30,12,'External trust policy','Pinned, fail-closed\nOutside repository','#fff1d4')
for x in (16,84): line(x,97,x,94); line(x,94,50,94)
line(50,97,50,94); arrow(50,94,50,90)
box(16,78,68,12,'Validator · fvmap_v02r1.py','Strict JSON · schema · cycles · governance\nNo command execution','#e3f1df')
line(50,78,50,74); line(50,74,27,74); arrow(27,74,27,71); line(50,74,77,74); arrow(77,74,77,71)
box(1,60,52,11,'1. Proof Context Digest (pcd1)','Statement · assumptions · TCB\nDependencies · gaps · evidence','#e8eef5')
box(56,60,43,11,'Verification Map preview','Canonical statuses unchanged\nProposals not merged','#e8eef5')
for y,title,sub in [(47,'2. Review record','Bound to context_digest'),(34,'3. Review / promotion approval','Bound to PCD + review SHA-256'),(21,'4. Checker context digest (ccd1)','PCD · checker · version\nProvenance · invocation · log'),(8,'5. Machine-check authorization','Bound to PCD + CCD\nReal BQS authorizations disabled')]:
    arrow(27,y+13,27,y+11); box(1,y,52,11,title,sub)
ax.text(77,49,'Evidence boundary',ha='center',weight='bold',fontsize=11)
ax.text(77,40,'A digest identifies context;\nit does not prove correctness.\nOperator, reviewer and checker\ntrust remain explicit.',ha='center',va='center',fontsize=10.5,linespacing=1.5)
ax.text(77,21,'Machine-checked BQS\ncryptographic proofs: 0\n\nFV-001: 87/87\nFV-001-R1: 74/74',ha='center',va='center',fontsize=11,linespacing=1.35)
fig.text(.5,.027,'No circular digest dependencies. Validator acceptance is not mathematical proof.',ha='center',fontsize=10)
save(fig,'fig5-fv-architecture-pcd.svg')

# Figure 6: same visual vocabulary as V0.1, frozen CP4B thresholds.
patterns=[r'PASS w\*SM-UD: boundary exact.*?1/2 at 2\^([\d.]+)',r'PASS explicit partial sum: boundary exact.*?1/2 at 2\^([\d.]+)',r'PASS no-UD ceilings exact.*?1/2 at 2\^([\d.]+)']
vals=[float(re.search(p,CP4)[1]) for p in patterns]
fig,ax=plt.subplots(figsize=(8,4.6)); fig.subplots_adjust(left=.37,right=.95,top=.83,bottom=.30)
for i,(v,c) in enumerate(zip(vals,[BLUE,ORANGE,GREEN])):
    ax.hlines(i,110,v,color=c,lw=2.5); ax.plot(v,i,'o',color=c); ax.annotate(f'{v:.3f}',(v,i),xytext=(7,0),textcoords='offset points',va='center',fontsize=11)
ax.axvline(128,color=RED,ls='--',lw=1.6,label='128-bit target'); ax.legend(loc='lower right',frameon=True,framealpha=.96)
ax.set(title='SLH-DSA proof-route thresholds',xlabel='log₂ query count in evaluated expression',yticks=[0,1,2],yticklabels=['SM-UD (w = 16)','Explicit partial sum','Hypothetical\nwithout SM-UD'],xlim=(110,131),xticks=[110,115,120,125,130],ylim=(2.6,-.6)); ax.grid(axis='x',alpha=.22); ax.set_axisbelow(True)
fig.text(.05,.045,'CP4B, n = 256; probability-expression threshold 1/2. Axis begins at 110.\nThese are formula thresholds, not proven security levels or measured attack work.\nUnknown terms remain open; primitive-query transfer is not established.',fontsize=10,va='bottom',linespacing=1.4,color='#333333')
save(fig,'fig6-cp4-proof-thresholds.svg')
print('Generated six presentation-only SVGs from frozen evidence.')
