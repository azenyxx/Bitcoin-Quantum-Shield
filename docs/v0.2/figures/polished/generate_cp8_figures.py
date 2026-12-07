#!/usr/bin/env python3
"""Presentation-only charts from historical CP8.4/CP8.5 recorded evidence.
Requires matplotlib; does not run any node, change tests or qualify security.
"""
from pathlib import Path
from collections import Counter
import re, json
import matplotlib
matplotlib.use('Agg')
import matplotlib.pyplot as plt
OUT = Path(__file__).resolve().parent
ROOT = OUT.parents[3]
paths = ['level4-functional-completion-001', 'diagnostic-qualification-001']
records = [json.loads((ROOT/'analysis/v0.2/cp8'/p/'logs/results.json').read_text()) for p in paths]
plt.rcParams.update({'svg.fonttype':'none','svg.hashsalt':'bqs-cp8-public-001','font.family':'DejaVu Sans','font.size':11,'figure.facecolor':'white','axes.spines.top':False,'axes.spines.right':False,'axes.titlesize':14,'axes.labelsize':12,'xtick.labelsize':11,'ytick.labelsize':11,'legend.fontsize':10.5,'savefig.facecolor':'white'})
BLUE,ORANGE,GREEN,PURPLE = '#1f77b4','#ff7f0e','#2ca02c','#9467bd'
def save(fig,name):
    path=OUT/name
    fig.savefig(path,format='svg',metadata={'Date':None})
    path.write_text('\n'.join(line.rstrip() for line in path.read_text().splitlines())+'\n',encoding='utf-8')
    plt.close(fig)
def plot(title, ylabel, foot):
    fig, ax = plt.subplots(figsize=(8,5.1))
    fig.subplots_adjust(left=.14,right=.96,top=.87,bottom=.25)
    ax.set(title=title,ylabel=ylabel); ax.grid(axis='y',alpha=.22); ax.set_axisbelow(True)
    fig.text(.05,.045,foot,fontsize=10,va='bottom',linespacing=1.45,color='#333333')
    return fig,ax
counts=[Counter(x['verdict'] for x in r['results']) for r in records]
assert [(x['PASS'],x['PARTIAL'],x['FAIL']) for x in counts]==[(22,12,0),(32,4,0)]
fig,ax=plot('Native functional qualification','Recorded requirements','Executor classification: 34 and 36 recorded requirements; 0 FAIL in both runs.\nBlocked vectors and other unexecuted obligations are outside these denominators.')
x=[0,1]; p=[r['PASS'] for r in counts]; q=[r['PARTIAL'] for r in counts]
ax.bar(x,p,width=.45,color=BLUE,label='PASS'); ax.bar(x,q,bottom=p,width=.45,color=ORANGE,label='PARTIAL')
for k in x:
    ax.text(k,p[k]/2,str(p[k]),color='white',ha='center',va='center',fontsize=13,fontweight='bold')
    ax.text(k,p[k]+q[k]/2,str(q[k]),color='#202020',ha='center',va='center',fontsize=12,fontweight='bold')
    ax.text(k,p[k]+q[k]+.6,str(p[k]+q[k]),ha='center')
ax.set(xticks=x,xticklabels=['CP8.4','CP8.5'],ylim=(0,42),xlim=(-.6,1.6)); ax.legend(loc='upper left',ncol=2)
save(fig,'fig7-cp8-functional-qualification.svg')
keys=['sig_verify','txctx_hash_320','ctx_create','ctx_destroy']
labels=['Signature\nverification','H320 context\ndigest','Context\ncreation','Context\ndestruction']
def count(r,k):return sum(int(re.search(r'\b'+k+r'=(\d+)',s).group(1)) for s in r['shutdown_counters'])
values=[[0]*4]+[[count(r,k) for k in keys] for r in records]
assert values==[[0,0,0,0],[13,16,17,17],[15,18,19,19]]
fig,ax=plot('Observed native BQS runtime execution','Recorded calls','CP8.3: ordinary-node run; no BQS verification. CP8.4/5: summed shutdown counters.\nCalls are not independent security trials; context balance is not a memory-safety proof.')
for idx,(series, color, label) in enumerate(zip(values,[PURPLE,BLUE,GREEN],['CP8.3','CP8.4','CP8.5'])):
    pos=[n+(idx-1)*.24 for n in range(4)]; ax.bar(pos,series,width=.22,color=color,label=label)
    for xx,v in zip(pos,series): ax.text(xx,v+.32,str(v),ha='center',fontsize=10)
ax.set(xticks=range(4),xticklabels=labels,ylim=(0,23));ax.legend(loc='upper left',ncol=3)
save(fig,'fig8-cp8-runtime-counters.svg')
