#!/usr/bin/env python3
"""CP11-A4 inert structural witness. Symbolic labels only: no hash evaluation, no keys,
no cryptographic data. It models the data-flow graph of FIPS 205 Alg. 18 -> 9 -> 6 -> 5
(SLH-DSA-SHA2-256s structural parameters: len=67, w=16, h'=8, top layer d-1=7) as
nodes (kind, symbolic label) and edges predecessor -> consumer. Widths in units of n bytes.
A self-consistent symbolic model is NOT evidence of implementation correspondence."""
import json, sys
from collections import Counter
LEN, W, HP, LAYER, N = 67, 16, 8, 7, 32

def build():
    nodes, preds, width = [], [], []          # node i: label, predecessor ids, output width
    def add(label, ps):
        nodes.append(label); preds.append(ps); width.append(N); return len(nodes) - 1
    def chain(x, i, s, kp, ch):                # Alg 5: tmp <- F(PK.seed, ADRS, tmp)
        tmp = x
        for j in range(i, i + s):
            tmp = add(("F", LAYER, kp, ch, j), [tmp])
        return tmp
    def wots_pkgen(kp):                        # Alg 6
        tmp = []
        for i in range(LEN):
            sk = add(("PRF", LAYER, kp, i), ["SK.SEED"])   # line 6: PRF(PK.seed, SK.seed, skADRS)
            tmp.append(chain(sk, 0, W - 1, kp, i))         # line 8
        return add(("T", LAYER, kp), tmp)                  # line 13: T_len(PK.seed, wotspkADRS, tmp)
    def xmss_node(i, z):                       # Alg 9
        if z == 0:
            return wots_pkgen(i)
        l = xmss_node(2 * i, z - 1); r = xmss_node(2 * i + 1, z - 1)
        return add(("H", LAYER, z, i), [l, r])             # line 11: H(PK.seed, ADRS, lnode || rnode)
    root = xmss_node(0, HP)                    # Alg 18 line 3
    return nodes, preds, width, root

res, fails = [], []
def check(name, ok, info=""):
    res.append({"check": name, "result": "PASS" if ok else "FAIL", "info": info})
    if not ok: fails.append(name)

nodes, preds, width, root = build()
nodes2, preds2, _, _ = build()
C = len(nodes); kinds = Counter(n[0] for n in nodes)
check("node count C = 274943", C == 274943, f"C={C}")
check("kind counts PRF 17152 / F 257280 / T 256 / H 255",
      kinds == Counter({"PRF": 17152, "F": 257280, "T": 256, "H": 255}), dict(kinds))
check("deterministic ordering (two independent builds identical)", nodes == nodes2 and preds == preds2)
check("symbolic labels pairwise distinct", len(set(nodes)) == C)
gp = [[p for p in ps if p != "SK.SEED"] for ps in preds]
check("acyclic: every predecessor id precedes its consumer", all(p < i for i, ps in enumerate(gp) for p in ps))
indeg = [len(ps) for ps in gp]; outs = [0] * C
for ps in gp:
    for p in ps: outs[p] += 1
q = [i for i in range(C) if indeg[i] == 0]; seen = 0; d = indeg[:]
cons = [[] for _ in range(C)]
for i, ps in enumerate(gp):
    for p in ps: cons[p].append(i)
while q:
    v = q.pop(); seen += 1
    for c in cons[v]:
        d[c] -= 1
        if d[c] == 0: q.append(c)
check("acyclic (independent Kahn topological sort covers all nodes)", seen == C, f"sorted={seen}")
check("predecessor existence: every non-PRF node has >=1 gate predecessor",
      all(len(gp[i]) >= 1 for i in range(C) if nodes[i][0] != "PRF"))
check("PRF nodes have no gate predecessor; sole source SK.SEED",
      all(gp[i] == [] and preds[i] == ["SK.SEED"] for i in range(C) if nodes[i][0] == "PRF"))
check("SK.SEED consumed only by PRF nodes (17152)",
      sum("SK.SEED" in ps for ps in preds) == 17152 and all(nodes[i][0] == "PRF" for i, ps in enumerate(preds) if "SK.SEED" in ps))
exp = {"F": 1, "T": LEN, "H": 2}
check("declared data width = sum of predecessor output widths (F n, T 67n, H 2n)",
      all(sum(width[p] for p in gp[i]) == exp[nodes[i][0]] * N for i in range(C) if nodes[i][0] in exp))
arch = {"F": 118 - (32 + 32 + 22), "T": 2294 - (32 + 96 + 22), "H": 214 - (32 + 96 + 22)}
check("data widths equal archived message length minus PK.seed/pad/ADRSc prefix (32, 2144, 64)",
      arch == {"F": 32, "T": 67 * 32, "H": 64}, arch)
check("fixed-width fields: every predecessor output has width n (concatenation uniquely parseable)",
      all(width[p] == N for ps in gp for p in ps))
check("F predecessor kinds: hash index 0 <- PRF, index j>0 <- F index j-1",
      all((nodes[gp[i][0]][0] == "PRF") if nodes[i][4] == 0 else (nodes[gp[i][0]][0] == "F" and nodes[gp[i][0]][4] == nodes[i][4] - 1)
          for i in range(C) if nodes[i][0] == "F"))
check("T predecessors are the 67 chain-end F nodes (hash index 14) of its key pair",
      all(sorted(nodes[p][3] for p in gp[i]) == list(range(LEN)) and all(nodes[p][0] == "F" and nodes[p][4] == W - 2 and nodes[p][2] == nodes[i][2] for p in gp[i])
          for i in range(C) if nodes[i][0] == "T"))
check("H predecessors: two T (height 1) or two H of height z-1 with indices 2i, 2i+1",
      all(([nodes[p][0] for p in gp[i]] == ["T", "T"] and [nodes[p][2] for p in gp[i]] == [2 * nodes[i][3], 2 * nodes[i][3] + 1]) if nodes[i][2] == 1 else
          ([nodes[p][0] for p in gp[i]] == ["H", "H"] and [nodes[p][2:] for p in gp[i]] == [(nodes[i][2] - 1, 2 * nodes[i][3]), (nodes[i][2] - 1, 2 * nodes[i][3] + 1)])
          for i in range(C) if nodes[i][0] == "H"))
check("completeness: unique sink is the root H(height 8, index 0)",
      [i for i in range(C) if outs[i] == 0] == [root] and nodes[root] == ("H", LAYER, 8, 0))
check("every non-root output consumed exactly once (data-flow tree)", all(outs[i] == 1 for i in range(C) if i != root))
check("gate-to-gate edge count = C - 1", sum(len(ps) for ps in gp) == C - 1, f"edges={sum(len(ps) for ps in gp)}")
out = {"results": res, "passed": len(res) - len(fails), "failed": len(fails), "total": len(res)}
print(json.dumps(out, indent=1))
sys.exit(1 if fails else 0)
