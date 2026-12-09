"""BQS Academic Research Presentation Standard v1.0.
Reproduce the CP10 public figures from fixed archived counts (not new experiments).
Requires matplotlib; output SVGs are self-contained. Numerical sources and scope: data.json.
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
plt.rcParams.update({'figure.facecolor':'white','axes.facecolor':'white','savefig.facecolor':'white','font.family':'DejaVu Serif','font.size':11,'axes.titlesize':14,'axes.labelsize':11,'axes.spines.top':False,'axes.spines.right':False,'axes.axisbelow':True,'grid.color':'#E5E5E5','grid.linewidth':.65,'axes.edgecolor':'#333333','svg.fonttype':'path','svg.hashsalt':'BQS-CP10','legend.framealpha':1,'legend.edgecolor':'#C8C8C8','legend.fancybox':False})
def save(fig,name):
 fig.savefig(P/(name+'.svg'),bbox_inches='tight',pad_inches=.18,metadata={'Date':None});plt.close(fig)
def horiz(name,title,labels,values,colors,xlabel,xmax,step,fmt=lambda v:str(v),height=.55):
 f,a=plt.subplots(figsize=(8.7,3.6)); y=range(len(labels));a.barh(list(y),values,color=colors,height=height);a.set_yticks(list(y),labels);a.invert_yaxis();a.set_xlim(0,xmax);a.xaxis.set_major_locator(MultipleLocator(step));a.grid(axis='x');a.set_xlabel(xlabel);a.set_title(title,pad=11)
 for i,v in enumerate(values):a.text(v+xmax*.018,i,fmt(v),va='center',fontsize=10)
 save(f,name)
horiz('fig-cp9-formal','CP9 machine-checked declarations',D['formal']['labels'],D['formal']['counts'],B,'Recorded structural declarations',40,10)
horiz('fig-cpp-reference','C++20 / GMP mathematical reference suite',D['cpp']['labels'],D['cpp']['counts'],B,'Passed reference assertions',100,20,lambda v:f'{v}/{v}')
f,a=plt.subplots(figsize=(8.7,3.7)); labels=D['rust']['labels']; vals=D['rust']['counts']; x=list(range(len(vals)));a.bar(x,[82]*len(x),width=.58,color=Z,label='Historical baseline');a.bar(x,[v-82 for v in vals],bottom=[82]*len(x),width=.58,color=B,label='CP10 additions');a.set_xticks(x,labels);a.set_ylim(0,142);a.yaxis.set_major_locator(MultipleLocator(20));a.grid(axis='y');a.set_ylabel('Passed workspace tests');a.set_title('CP10 cumulative Rust test results',pad=12);a.legend(loc='upper left',ncol=2,fontsize=9)
for i,v in enumerate(vals):a.text(i,v+2,str(v),ha='center',fontsize=10)
save(f,'fig-rust-progression')
f,a=plt.subplots(figsize=(8.7,3.7)); x=[0,1]; c=D['lifecycle']['cpp']; r=D['lifecycle']['rust'];a.bar([v-.19 for v in x],c,.14,color=B,label='C++ reference');a.bar([v+.19 for v in x],r,.14,color=O,label='Rust diagnostic model');a.set_xticks(x,['Candidate transitions','Accepted checks']);a.set_ylim(0,23000);a.yaxis.set_major_locator(MultipleLocator(5000));a.grid(axis='y');a.set_ylabel('Recorded count');a.set_title('Bounded lifecycle model exploration (depth 4)');a.legend(loc='upper right',fontsize=10)
for i,(u,v) in enumerate(zip(c,r)):
 a.text(i-.19,u+400,f'{u:,}',ha='center',fontsize=10);a.text(i+.19,v+400,f'{v:,}',ha='center',fontsize=10)
save(f,'fig-lifecycle-exploration')
horiz('fig-admission','Exact synthetic admission enumeration (4,096 sequences)',['Completed','Aborted'],[2880,1216],[B,O],'Enumerated sequences',3400,800,lambda v:f'{v:,} ({100*v/4096:.2f}%)',height=.22)
horiz('fig-cp10-readiness','CP10 initial requirement classification',D['readiness']['labels'],D['readiness']['counts'],[B,O,Z,R],'Number of requirements (original classification)',20,4,lambda v:f'{v} ({v*4}%)')
f,a=plt.subplots(figsize=(8.7,3.3)); y=[0,1,2]; vals=[6e-7,.125,.5]; labels=['Restricted A1-R ceiling','Commitment budget','Global probability threshold']; colors=[B,Z,R];a.set_xscale('log');a.set_xlim(1e-7,1);a.set_yticks(y,labels);a.set_ylim(2.45,-.45);a.grid(axis='x',which='major');a.set_xlabel('Probability (log scale)');a.set_title('Conditional probability comparison')
for i,(v,c,l) in enumerate(zip(vals,colors,['6 × 10⁻⁷','1/8','1/2'])):
 a.hlines(i,1e-7,v,color=c,lw=2.4);a.plot(v,i,'o',color=c);a.annotate(l,(v,i),xytext=(-7,9),textcoords='offset points',ha='right',fontsize=10)
save(f,'fig-a1r-probability')
f,a=plt.subplots(figsize=(8.7,3.6));a.set_xlim(5.96,6.006);a.set_ylim(-.65,1.65);a.set_yticks([0,1],['Actual C','Conservative C']);a.invert_yaxis();a.grid(axis='x');a.set_title('V7 conditional maxima (magnified scale)');a.set_xlabel('Upper bound (× 10⁻⁷)');a.axvline(6,ls='--',color=R,lw=1.5,label='Conditional ceiling');a.legend(loc='upper right',fontsize=9)
for i,v in enumerate([5.97624543,5.98654574]):a.plot(v,i,'o',color=[B,V][i]);a.annotate(f'{v:.8f}',(v,i),xytext=(7,-9),textcoords='offset points',fontsize=10)
save(f,'fig-v7-maxima')
# Schematic diagrams: boxes are conceptual, not additional evidence.
def box(a,x,y,w,h,title,subtitle,color=B):
 a.add_patch(Rectangle((x,y),w,h,facecolor='white',edgecolor=color,lw=1.25));a.text(x+w/2,y+h*.64,title,ha='center',va='center',fontsize=11);a.text(x+w/2,y+h*.27,subtitle,ha='center',va='center',fontsize=9,color='#444444')
def arrow(a,p,q):a.annotate('',xy=q,xytext=p,arrowprops={'arrowstyle':'->','color':'#777777','lw':1.1,'shrinkA':2,'shrinkB':2})
f,a=plt.subplots(figsize=(9.0,4.0));a.set_xlim(0,10);a.set_ylim(0,6);a.axis('off');a.set_title('CP10 diagnostic module relationships',pad=12)
box(a,.3,4.4,4.4,.95,'Mathematical foundation','Exact arithmetic and typed domain');box(a,5.3,4.4,4.4,.95,'Synthetic state models','Lifecycle and admission')
box(a,2.8,2.8,4.4,.95,'Diagnostic journal and model','Versioned synthetic history');arrow(a,(2.5,4.4),(4,3.75));arrow(a,(7.5,4.4),(6,3.75))
box(a,.3,1.0,4.4,.95,'Portable diagnostic codec','Structural fixture validation');box(a,5.3,1.0,4.4,.95,'Recovery model','Supplied independent authority',O);arrow(a,(4,2.8),(2.5,1.95));arrow(a,(6,2.8),(7.5,1.95));a.text(5,.32,'Diagnostic only — no physical durability or production authorization guarantee.',ha='center',fontsize=10,color='#333333');save(f,'fig-diagnostic-scope')
f,a=plt.subplots(figsize=(9.0,3.8));a.set_xlim(0,10);a.set_ylim(0,5.6);a.axis('off');a.set_title('Fundamental proof-closure dependencies',pad=12)
box(a,2.15,4.0,5.7,.9,'Accepted structural and conditional results','CP2–CP10 evidence');
for x,t,st in [(.1,'A — H320 / QROM','Concrete applicability'),(3.45,'B — Signatures','Sufficient quantitative bound'),(6.8,'C — Canonical A1–A4','Event coverage / composition')]:
 box(a,x,2.25,3.1,1.05,t,st,R);arrow(a,(5,4.0),(x+1.55,3.3));arrow(a,(x+1.55,2.25),(5,1.55))
box(a,2.4,.55,5.2,1.0,'Canonical QSEC₅₀ ≥ 128','NOT ESTABLISHED',R);save(f,'fig-proof-closure')
