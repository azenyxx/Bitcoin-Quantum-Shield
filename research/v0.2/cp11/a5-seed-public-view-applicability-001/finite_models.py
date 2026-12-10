#!/usr/bin/env python3
"""CP11-A5 inert finite probability models. Exact rational arithmetic on tiny abstract sets
(N <= 6). No cryptographic data, keys, hash evaluations or transactions. A finite example
validates an identity on that instance only; general statements are proved in the report."""
import itertools, json, random, sys
from fractions import Fraction as F
from math import prod, perm
res, fails = [], []
def check(model, name, ok, info=""):
    res.append({"model": model, "check": name, "result": "PASS" if ok else "FAIL", "info": info})
    if not ok: fails.append(name)

def admission(N, K, A):
    """005 ideal admission: generation j takes the first of its A proposals not yet reserved;
    if all A collide, terminal abort. Returns {outcome: prob}, outcome = (admitted tuple, rejected list) or 'ABORT'."""
    dist = {}; p = F(1, N ** (K * A))
    for tape in itertools.product(range(N), repeat=K * A):
        used, rej, ok = [], [], True
        for j in range(K):
            for t in range(A):
                x = tape[j * A + t]
                if x in used: rej.append((j, x))
                else: used.append(x); break
            else: ok = False; break
        key = (tuple(used), tuple(rej)) if ok else "ABORT"
        dist[key] = dist.get(key, 0) + p
    return dist

for (N, K, A) in [(4, 3, 2), (5, 3, 2), (6, 2, 3)]:
    tag = f"FM1 N={N},K={K},A={A}"
    d = admission(N, K, A)
    comp = sum(v for k, v in d.items() if k != "ABORT")
    formula = prod(1 - F(j, N) ** A for j in range(K))
    check(tag, "completion probability = prod_j (1-(j/N)^A)  [Completion, 005]", comp == formula, f"{comp}")
    tup = {}
    for k, v in d.items():
        if k != "ABORT": tup[k[0]] = tup.get(k[0], 0) + v
    check(tag, "every ordered distinct tuple has unconditional prob prod_j (1-f_j)/(N-j)",
          all(v == prod((1 - F(j, N) ** A) / (N - j) for j in range(K)) for v in tup.values()) and len(tup) == perm(N, K))
    cond = {t: v / comp for t, v in tup.items()}
    check(tag, "conditional on completion: uniform 1/(N)_K over ordered distinct tuples",
          all(v == F(1, perm(N, K)) for v in cond.values()))
    check(tag, "marginal of each admitted seed exactly uniform 1/N (given completion)",
          all(sum(v for t, v in cond.items() if t[i] == x) == F(1, N) for i in range(K) for x in range(N)))
    if K >= 2:
        pj = lambda x, y: sum(v for t, v in cond.items() if t[0] == y and t[1] == x) / F(1, N)
        check(tag, "joint is NOT product: Pr[p2=x | p1=y] = 1/(N-1) for x!=y, 0 for x=y",
              all(pj(x, y) == (F(1, N - 1) if x != y else 0) for x in range(N) for y in range(N)))
        pred_others = sum(max(sum(v for t, v in cond.items() if t[1:] == o and t[0] == x) for x in range(N))
                          for o in {t[1:] for t in cond})
        check(tag, "Pred(p1 | all other admitted seeds) = 1/(N-K+1)  (vs 1/N marginally)", pred_others == F(1, N - K + 1), f"{pred_others}")
        views = {}
        for k, v in d.items():
            if k == "ABORT": continue
            views.setdefault(k[1], {}); views[k[1]][k[0][0]] = views[k[1]].get(k[0][0], 0) + v / comp
        pred_rej = sum(max(m.values()) for m in views.values())
        allin = all(x in k[0][:j] for k in d if k != "ABORT" for (j, x) in k[1])
        check(tag, "every rejected proposal equals an earlier admitted seed (structural)", allin)
        check(tag, "exposing rejected values raises Pred(p1 | view) above 1/N (leakage)", pred_rej > F(1, N), f"{pred_rej} vs 1/{N}")

for N in range(2, 9):
    for K in range(1, N + 1):
        sd = 1 - F(perm(N, K), N ** K)
        if not sd <= F(K * (K - 1), 2 * N): check("FM3", f"SD N={N},K={K}", False)
check("FM3 N=2..8, all K", "SD(iid K-tuple, uniform-distinct) = 1-(N)_K/N^K <= K(K-1)/(2N)  [CP2E §7 coupling]", "FM3" not in [f.split()[0] for f in fails])

rng = random.Random(20261211)
def rdist(n): w = [rng.randint(1, 9) for _ in range(n)]; s = sum(w); return [F(x, s) for x in w]
ok_avg, worst_ratio = True, F(0)
for _ in range(400):
    nR, nX = rng.randint(2, 4), rng.randint(2, 4)
    pR = rdist(nR); pX = [rdist(nX) for _ in range(nR)]
    E = [[rng.random() < 0.85 for _ in range(nX)] for _ in range(nR)]
    PE = sum(pR[r] * pX[r][x] for r in range(nR) for x in range(nX) if E[r][x])
    if PE == 0: continue
    before = sum(pR[r] * max(pX[r]) for r in range(nR))
    after = sum(max((pR[r] * pX[r][x] if E[r][x] else 0) for x in range(nX)) for r in range(nR)) / PE
    ok_avg &= after <= before / PE
    worst_ratio = max(worst_ratio, after * PE / before)
check("FM5 400 random instances, E depends on (R,X)", "Pred_avg(X|R,E) <= Pred_avg(X|R)/Pr[E] for every conditioning event E", ok_avg, f"max (after*Pr[E]/before) = {worst_ratio}")
pR, pX = [F(99, 100), F(1, 100)], [[F(1, 4)] * 4, [F(1, 4)] * 4]
E = [[True] * 4, [True, False, False, False]]
PE = sum(pR[r] * pX[r][x] for r in range(2) for x in range(4) if E[r][x])
before = sum(pR[r] * max(pX[r]) for r in range(2))
after = sum(max((pR[r] * pX[r][x] if E[r][x] else 0) for x in range(4)) for r in range(2)) / PE
pt_before = max(max(pX[r]) for r in range(2)); pt_after = max(max((pX[r][x] if E[r][x] else 0) for x in range(4)) / sum(pX[r][x] for x in range(4) if E[r][x]) for r in range(2))
check("FM5 tightness example", "averaged bound attained with equality (Pr[E]=397/400)", after == before / PE, f"{after} = {before}/{PE}")
check("FM5 tightness example", "pointwise worst case is not controlled by 1/Pr[E] (1/4 -> 1)", pt_before == F(1, 4) and pt_after == 1 and pt_after > pt_before / PE)

ok_ci, ok_mono, ok_meta = True, True, True
for _ in range(300):
    nR, nX, nZ = rng.randint(2, 3), rng.randint(2, 4), rng.randint(2, 3)
    pR = rdist(nR); pX = [rdist(nX) for _ in range(nR)]
    pZ_ci = [rdist(nZ) for _ in range(nR)]                    # Z depends on R only
    pZ_dep = [[rdist(nZ) for _ in range(nX)] for _ in range(nR)]
    base = sum(pR[r] * max(pX[r]) for r in range(nR))
    ci = sum(max(pR[r] * pX[r][x] * pZ_ci[r][z] for x in range(nX)) for r in range(nR) for z in range(nZ))
    dep = sum(max(pR[r] * pX[r][x] * pZ_dep[r][x][z] for x in range(nX)) for r in range(nR) for z in range(nZ))
    ok_ci &= ci == base; ok_mono &= dep >= base; ok_meta &= dep <= nZ * base
check("FM6 300 random instances", "Z independent of X given R  =>  Pred_avg(X|R,Z) = Pred_avg(X|R) exactly", ok_ci)
check("FM6 300 random instances", "extra classical information never decreases Pred_avg (monotone)", ok_mono)
check("FM6 300 random instances", "Metadata lemma: Pred_avg(X|R,M) <= m * Pred_avg(X|R), m = |alphabet of M|", ok_meta)
out = {"results": res, "passed": len(res) - len(fails), "failed": len(fails), "total": len(res)}
print(json.dumps(out, indent=1)); sys.exit(1 if fails else 0)
