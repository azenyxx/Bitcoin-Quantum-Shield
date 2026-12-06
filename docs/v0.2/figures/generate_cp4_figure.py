#!/usr/bin/env python3
"""Reproduce CP4 proof-expression thresholds from frozen CP4B output; not security levels."""
from pathlib import Path
import re
root=Path(__file__).resolve().parents[3]
s=(root/'research/v0.2/cp4b/cp4b_bounds_output.txt').read_text()
rows=[]
for label, pattern in [('SM-UD with w = 16', r'PASS w\*SM-UD: boundary exact.*?1/2 at 2\^([\d.]+)'), ('Explicit partial sum', r'PASS explicit partial sum: boundary exact.*?1/2 at 2\^([\d.]+)'), ('Hypothetical without SM-UD', r'PASS no-UD ceilings exact.*?1/2 at 2\^([\d.]+)')]:
    rows.append((label,float(re.search(pattern,s).group(1))))
X=lambda v: 330+(v-110)*25
svg=['<svg xmlns="http://www.w3.org/2000/svg" width="880" height="355" viewBox="0 0 880 355" font-family="Arial, Helvetica, sans-serif">','<rect width="880" height="355" fill="white"/>','<text x="26" y="32" font-size="21" font-weight="bold" fill="#17324d">SLH-DSA proof-route thresholds</text>','<text x="26" y="55" font-size="13" fill="#526476">CP4B | evaluated expressions at n = 256 | threshold = 1/2</text>']
for v in range(110,131,5):
    x=X(v); svg.append(f'<path d="M{x} 78 V253" stroke="#dce3e9"/><text x="{x}" y="274" text-anchor="middle" font-size="12" fill="#526476">{v}</text>')
for i,(label,v) in enumerate(rows):
    y=104+i*56; x=X(v); svg.append(f'<text x="26" y="{y+5}" font-size="14" fill="#17324d">{label}</text><path d="M{X(110)} {y} H{x}" stroke="#457b9d" stroke-width="3"/><circle cx="{x}" cy="{y}" r="5" fill="#17324d"/><text x="{x+10}" y="{y-9}" font-size="13" fill="#17324d">{v:.3f}</text>')
x=X(128); svg.append(f'<path d="M{x} 72 V253" stroke="#b45309" stroke-width="2" stroke-dasharray="6 4"/><text x="{x-6}" y="73" text-anchor="end" font-size="12" fill="#b45309">128-bit target</text>')
svg.extend(['<text x="580" y="296" text-anchor="middle" font-size="13" fill="#526476">log2(query count in the evaluated expression)</text>','<text x="26" y="322" font-size="12" fill="#526476">Unknown terms are not zero; primitive-query transfer remains open.</text>','<text x="26" y="340" font-size="12" fill="#526476">These are numerical formula thresholds, not measured attack work or proven security levels.</text>','</svg>'])
Path(__file__).with_name('fig6-cp4-proof-thresholds.svg').write_text('\n'.join(svg)+'\n')
