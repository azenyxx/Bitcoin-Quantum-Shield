"""Reproduce the report figures from the explicitly scoped historical data below."""
from pathlib import Path
from math import log2, pi
import matplotlib.pyplot as plt
ROOT = Path(__file__).resolve().parent / 'assets' / 'charts'
ROOT.mkdir(parents=True, exist_ok=True)
plt.rcParams.update({'svg.fonttype':'none','font.size':10,'figure.facecolor':'white','axes.spines.top':False,'axes.spines.right':False})
def save(fig, name):
    fig.tight_layout(); fig.savefig(ROOT / (name+'.svg'), format='svg', metadata={'Date':None}); plt.close(fig)
fig,ax=plt.subplots(figsize=(8,4.4)); t=[0,10,20,30,40]
for b in [160,256,320]: ax.plot(t,[b/2-i/2+log2(pi/8) for i in t],marker='o',label=f'H{b}')
ax.axhline(128,ls='--',label='Research target'); ax.set(xlabel='log2(number of targets)',ylabel='log2(Grover iterations)',title='Idealized preimage search, 50% success'); ax.legend(); ax.grid(alpha=.2); save(fig,'commitment-search')
fig,ax=plt.subplots(figsize=(8,4.4)); q=[0,16,24,32,48,56,60,64]; bounds=[-372,-336.1306306643,-326.9987122825,-319.9175615912,-297.9172893550,-281.0754655284,-267.5900424400,-249.4424258341]; ax.plot(q,[-b/2+log2(pi/8) for b in bounds],marker='o',label='V6 conditional covering model'); ax.axhline(128,ls='--',label='Research target'); ax.set(xlabel='log2(signatures per key)',ylabel='log2(idealized iterations)',title='FORS covering search — conditional model only'); ax.legend(); ax.grid(alpha=.2); save(fig,'fors-covering')
fig,ax=plt.subplots(figsize=(8,4.2)); labels=['Fireblocks PQB','BQS 128s reference','BQS Native 320']; vals=[1508,2058,7591]; bars=ax.barh(labels,vals,height=.32); ax.bar_label(bars,padding=4,fmt='%d vB'); ax.set(xlabel='Virtual bytes',title='Historical spending-transaction measurements',xlim=(0,8800)); save(fig,'transaction-size')
fig,ax=plt.subplots(figsize=(8,4.3)); n=[1,2,4,8,16]; raw=[30022,59970,119866,239658,479242]; ax.plot(n,[i*b for i,b in zip(n,raw)],marker='o',label='Per-input reparse'); ax.plot(n,raw,marker='o',label='Shared transaction context'); ax.set(xlabel='Native inputs',ylabel='Bytes parsed (log scale)',title='CP8A transaction-context scaling',yscale='log',xticks=n); ax.legend(); ax.grid(alpha=.2); save(fig,'context-scaling')
fig,ax=plt.subplots(figsize=(8,4.3)); n=[10,100,1000,10000]; ax.plot(n,[.03,.29,2.36,35.4],marker='o',label='Scan'); ax.plot(n,[.04,.43,4.79,68.2],marker='o',label='Plan'); ax.set(xlabel='Synthetic UTXOs',ylabel='Elapsed ms',title='CP7 historical Shield prototype benchmark',xscale='log',yscale='log'); ax.legend(); ax.grid(alpha=.2); save(fig,'shield-scaling')
fig,ax=plt.subplots(figsize=(8,4.3)); n=[256,259,288,320,384,512]; ax.plot(n,[x/2+log2(pi/8) for x in n],marker='o',label='Single target'); ax.plot(n,[x/2-20+log2(pi/8) for x in n],marker='o',label='2^40 shared-domain targets'); ax.axhline(128,ls='--',label='Research target'); ax.set(xlabel='Uniform seed-search space exponent (bits)',ylabel='log2(idealized iterations)',title='Seed search: conditional, not an entropy certification'); ax.legend(); ax.grid(alpha=.2); save(fig,'seed-search')
