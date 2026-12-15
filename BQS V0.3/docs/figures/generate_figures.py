"""BQS Academic Research Presentation Standard v1.0 — V0.3 data views.
The CP10 visual settings are retained; no new cryptographic experiments.
"""
from pathlib import Path
import json
import matplotlib
matplotlib.use('Agg')
import matplotlib.pyplot as plt
from matplotlib.ticker import MultipleLocator
from matplotlib.patches import Rectangle
P=Path(__file__).resolve().parent
D=json.loads((P/'data.json').read_text())
B,O,G,R,V,Z='#1F77B4','#FF7F0E','#2CA02C','#D62728','#9467BD','#7F7F7F'
plt.rcParams.update({'figure.facecolor':'white','axes.facecolor':'white','savefig.facecolor':'white','font.family':'DejaVu Serif','font.size':11,'axes.titlesize':14,'axes.labelsize':11,'axes.spines.top':False,'axes.spines.right':False,'axes.axisbelow':True,'grid.color':'#E5E5E5','grid.linewidth':.65,'axes.edgecolor':'#333333','svg.fonttype':'path','svg.hashsalt':'BQS-V03','legend.framealpha':1,'legend.edgecolor':'#C8C8C8','legend.fancybox':False})
def save(f,name):
 f.savefig(P/(name+'.svg'),bbox_inches='tight',pad_inches=.18,metadata={'Date':None});plt.close(f)
def horiz(name,title,labels,values,colors,xlabel,xmax,step,fmt=lambda v:f'{v:,}',height=.55):
 f,a=plt.subplots(figsize=(8.7,3.6)); y=range(len(labels));a.barh(list(y),values,color=colors,height=height);a.set_yticks(list(y),labels);a.invert_yaxis();a.set_xlim(0,xmax);a.xaxis.set_major_locator(MultipleLocator(step));a.grid(axis='x');a.set_xlabel(xlabel);a.set_title(title,pad=11)
 for i,v in enumerate(values):a.text(v+xmax*.018,i,fmt(v),va='center',fontsize=10)
 save(f,name)
horiz('fig-witness-progression','BQS recorded serialized witness sizes',['V0.2 reference','Forest-80 reference','V0.3 c2 reference'],[31141,24793,3069],[Z,O,B],'Serialized witness (bytes)',37000,10000)
horiz('fig-size-objective','Reference witness and research size ceiling',['V0.3 reference','Research ceiling'],[3069,5776],[B,Z],'Bytes',7000,1000)
horiz('fig-shrincs-size','Published byte quantities: distinct evidence scopes',['SHRINCS original signature','SHRINCS ring proposal signature','BQS c2 serialized witness'],[5777,3429,3069],[Z,O,B],'Bytes (not security-equivalent)',7000,1000)
horiz('fig-validation-median','Observed verification latency (2,700/configuration)',['Rust / sha2 0.10.9','C++ / OpenSSL 3.5.10','C++ / OpenSSL 3.0.13'],[6.687,10.786,12.727],[B,O,Z],'Median milliseconds',16,4,lambda v:f'{v:.3f}')
horiz('fig-validation-max','Observed maximum latency — not a worst-case bound',['Rust','C++ / OpenSSL 3.5.10','C++ / OpenSSL 3.0.13'],[14.231,17.014,21.150],[B,O,Z],'Maximum observed milliseconds',26,5,lambda v:f'{v:.3f}')
horiz('fig-formal','Primary structural theorem status',['Archived axiom reports','Owner-reported axiom result','Open primary candidates'],[8,1,6],[B,O,Z],'Number of primary statements',11,2)
horiz('fig-conformance','Recorded engineering checks by scope',['Cross-language records','Lifecycle tests','Integration tests','Accounting tests','Bitcoin Core decodes'],[40,16,8,13,3],[B,B,B,B,O],'Recorded count (not additive)',50,10,lambda v:f'{v}/{v}')
f,a=plt.subplots(figsize=(8.7,3.6));x=[1,5,10,25,50,100];a.plot(x,[870*v for v in x],'-o',color=B,lw=2);a.grid();a.set_xlabel('Illustrative fee rate (sat/vB)');a.set_ylabel('Arithmetic fee (sat)');a.set_title('Reference transaction fee arithmetic (870 vB)',pad=11);a.set_xlim(0,105);a.set_ylim(0,95000);save(f,'fig-fee-arithmetic')
def box(a,x,y,w,h,title,sub,color=B):
 a.add_patch(Rectangle((x,y),w,h,facecolor='white',edgecolor=color,lw=1.25));a.text(x+w/2,y+h*.64,title,ha='center',va='center',fontsize=11);a.text(x+w/2,y+h*.27,sub,ha='center',va='center',fontsize=9,color='#444444')
def arrow(a,p,q):a.annotate('',xy=q,xytext=p,arrowprops={'arrowstyle':'->','color':'#777777','lw':1.1,'shrinkA':2,'shrinkB':2})
f,a=plt.subplots(figsize=(9,4));a.set_xlim(0,10);a.set_ylim(0,6);a.axis('off');a.set_title('V0.3 research component relationships',pad=12)
box(a,.3,4.4,4.4,.95,'C++20 / Rust','Public-data components');box(a,5.3,4.4,4.4,.95,'Lean 4','Abstract structural statements');box(a,2.8,2.7,4.4,1.05,'Engineering evidence','Conformance, size and timing');arrow(a,(2.5,4.4),(4,3.75));arrow(a,(7.5,4.4),(6,3.75));box(a,.3,.8,4.4,.95,'Bitcoin format','Offline decoding only',O);box(a,5.3,.8,4.4,.95,'Canonical assurance','Research objectives',R);arrow(a,(4,2.7),(2.5,1.75));arrow(a,(6,2.7),(7.5,1.75));save(f,'fig-research-architecture')
f,a=plt.subplots(figsize=(9,3.8));a.set_xlim(0,10);a.set_ylim(0,5.6);a.axis('off');a.set_title('Scientific qualification roadmap',pad=12);box(a,2.15,4,5.7,.9,'Frozen V0.3 engineering evidence','FQ2 / FR2');
for x,t,s in [(.1,'A — Canonical model','Specification and history'),(3.45,'B — Formal assurance','Proof and correspondence'),(6.8,'C — Bitcoin integration','Provider and validation')]:
 box(a,x,2.25,3.1,1.05,t,s,O);arrow(a,(5,4),(x+1.55,3.3));arrow(a,(x+1.55,2.25),(5,1.55))
box(a,2.4,.55,5.2,1,'128-bit quantum-query objective','Research qualification',R);save(f,'fig-roadmap')
