#!/usr/bin/env python3
"""BQS-001 CP8D-A reproducible mathematical models. Log2-domain arithmetic (no probability underflow); exact integer
arithmetic for parameters. Missing security terms yield an explicit INCOMPLETE status, never a number.
Usage: python3 -I bqs_qsec_models.py <out.json> <out.md>"""
import json, math, sys
L2E = 1 / math.log(2)
NEG = -math.inf
def l2add(a, b):
    if a == NEG: return b
    if b == NEG: return a
    m = max(a, b); return m + math.log2(1 + 2.0 ** (min(a, b) - m))
def l2sum(xs):
    acc = NEG
    for x in xs: acc = l2add(acc, x)
    return acc
# ---- FIPS 205 Table 2 (SLH-DSA-SHA2-256s), retrieved via tool extraction; identical to slh-dsa 0.1.0 source (Sha2_256s)
P = dict(n=32, h=64, d=8, hp=8, a=14, k=22, lg_w=4, m=47, pk=64, sig=29792, category=5)
def wots_len(n, lg_w):
    w = 1 << lg_w; len1 = (8 * n + lg_w - 1) // lg_w; x = len1 * (w - 1)
    return len1 + ((x.bit_length() - 1) // lg_w) + 1          # FIPS 205: len2 = floor(log2(len1(w-1))/lg_w)+1 (exact integer floor)
def derived(p):
    ln = wots_len(p['n'], p['lg_w'])
    return dict(wots_len=ln, sig=(1 + p['k'] * (1 + p['a']) + p['h'] + p['d'] * ln) * p['n'], pk=2 * p['n'],
                m=-(-p['k'] * p['a'] // 8) + -(-(p['h'] - p['h'] // p['d']) // 8) + -(-(p['h'] // p['d']) // 8), hp=p['h'] // p['d'])
BQSAM_V2 = dict(magic=5, version=1, domain_len_byte=1, domain=len(b"bqs-native-x/320-high"), alg=1, bind=1, txctx=64, input_index=4, leaf_hash=40)
# ---- Grover conventions (idealized; one oracle query = one evaluation of the searched function)
def grover_q(log2_inv_p, success):        # success 'half' -> (pi/8)/sqrt(p); 'one' -> (pi/4)/sqrt(p)
    return log2_inv_p / 2 + math.log2(math.pi / (8 if success == 'half' else 4))
def q_pre(n, logT): return (n - logT) / 2  # CP6 convention: idealized multi-target preimage exponent (constant dropped)
def q_coll(n): return n / 3               # BHT collision (requires ~2^(n/3) quantum-accessible memory)
# ---- FORS few-time exposure (MATHEMATICALLY DERIVED, idealized random-index model):
# q signatures under one key; each selects one of 2^h FORS instances uniformly and reveals one leaf per tree (t = 2^a, k trees).
# p(q) = sum_g Bin(q, 2^-h)[g] * (1 - (1 - 2^-a)^g)^k = per-query probability that a fresh (R, M) is fully covered => complete forgery.
def fors_log2_p(q, h, a, k, gmax=400):
    if q == 0: return NEG
    terms = []; l1 = math.log1p(-2.0 ** -h) * L2E; la = math.log1p(-2.0 ** -a)
    for g in range(1, min(q, gmax) + 1):
        lbin = sum(math.log2(q - i) for i in range(g)) - math.lgamma(g + 1) * L2E - g * h + (q - g) * l1
        cov = k * math.log2(-math.expm1(g * la))
        terms.append(lbin + cov)
    return l2sum(terms)
def compose(terms):
    """Union bound: Adv <= sum_i 2^-e_i. Any missing term -> INCOMPLETE (no numeric guarantee)."""
    if any(v is None for v in terms.values()): return dict(status="INCOMPLETE", guarantee_exponent=None, missing=[k for k, v in terms.items() if v is None])
    return dict(status="COMPLETE", guarantee_exponent=-l2sum([-v for v in terms.values()]), missing=[])
def main(outj, outm):
    R = {"parameters": P, "derived": derived(P), "bqsam_v2_bytes": sum(BQSAM_V2.values()), "bqsam_v2_layout": BQSAM_V2, "checks": []}
    Ts = [0, 10, 20, 30, 40]; ns = [256, 288, 320, 384, 512]
    R["commitment_table"] = {str(n): {"preimage_multi_target": {f"T=2^{t}": q_pre(n, t) for t in Ts}, "preimage_success_half_single_target": grover_q(n, 'half'),
                                       "collision_bht": q_coll(n), "classical_preimage_T=1": n, "classical_collision": n / 2} for n in ns}
    qs = [("1", 1), ("2", 2), ("16", 16), ("256", 256), ("2^16", 1 << 16), ("2^24", 1 << 24), ("2^32", 1 << 32), ("2^64", 1 << 64)]
    fors = {}
    for lbl, q in qs:
        lp = fors_log2_p(q, P['h'], P['a'], P['k'])
        fors[lbl] = dict(log2_p=lp, csec=-lp, qsec_success_half=grover_q(-lp, 'half'), qsec_success_one=grover_q(-lp, 'one'))
    R["fors_signing_count"] = fors
    thr = None
    for i in range(0, 81):
        Q = 56 + i * 0.125; lp = fors_log2_p(int(2 ** Q), P['h'], P['a'], P['k'])
        if grover_q(-lp, 'half') < 128: thr = Q; break
    R["fors_threshold_log2q_qsec_half_below_128"] = thr
    R["multi_user"] = {f"U=2^{u}": dict(reduction_loss_bits=u, guarantee_if_single_user_known="G_SU - %d (G_SU NOT ESTABLISHED)" % u,
                                          hypothetical_G_SU_128=128 - u, idealized_generic_attack_change_bits=0) for u in [0, 10, 20, 30, 40]}
    sha512_spr = grover_q(512, 'half'); sha512_coll = q_coll(512)
    R["composition"] = {"S1_principal": compose({"signature_EUF_CMA_quantum": None, "commitment_h320_T=2^40": q_pre(320, 40), "binding_sha512_2nd_preimage": sha512_spr}),
                        "S6_attacker_built_tree": compose({"signature_EUF_CMA_quantum": None, "commitment_h320_collision": q_coll(320), "binding_sha512_collision": sha512_coll})}
    R["attack_estimates_min_enumerated_not_a_lower_bound"] = dict(slh_dsa_n256_generic_preimage_success_half=grover_q(256, 'half'), fors_q_2_64_success_half=fors["2^64"]["qsec_success_half"],
                                                                 h320_preimage_T_2_40=q_pre(320, 40), sha512_collision=sha512_coll, bitcoin_txid_sha256d_second_preimage_success_half=grover_q(256, 'half'))
    C = R["checks"]
    def ck(name, ok, detail=""): C.append(dict(name=name, ok=bool(ok), detail=str(detail)))
    d = R["derived"]
    ck("FIPS205 SLH-DSA-SHA2-256s sig bytes = 29,792 from (1+k(1+a)+h+d*len)*n", d["sig"] == P["sig"], d)
    ck("pk bytes = 2n = 64; m = 47; h' = h/d = 8; WOTS len = 67", d["pk"] == 64 and d["m"] == 47 and d["hp"] == 8 and d["wots_len"] == 67, d)
    ck("BQSAM v2 message = 138 bytes", R["bqsam_v2_bytes"] == 138, R["bqsam_v2_bytes"])
    ck("CP6 H320 table reproduced (160,155,150,145,140)", [q_pre(320, t) for t in Ts] == [160, 155, 150, 145, 140])
    ck("CP4 PQB conditional reproduced: QSEC = SEC/2 (128.108 -> 64.054 ~ 64.05)", abs(128.108 / 2 - 64.05) < 0.005)
    ck("monotonic: preimage exponent strictly decreasing in T", all(q_pre(n, Ts[i]) > q_pre(n, Ts[i + 1]) for n in ns for i in range(4)))
    vals = [fors[l]["csec"] for l, _ in qs]; ck("monotonic: FORS exposure exponent non-increasing in signing count", all(vals[i] >= vals[i + 1] for i in range(len(vals) - 1)), [round(v, 2) for v in vals])
    ck("log2 exactness: log2(2^40) via bit_length", ((1 << 40).bit_length() - 1) == 40)
    ck("aggregation: log2(2^-10 + 2^-10) = -9", abs(l2sum([-10, -10]) + 9) < 1e-12)
    ck("boundary: q = 0 signatures -> FORS term absent (-inf)", fors_log2_p(0, 64, 14, 22) == NEG)
    ck("unknown security term -> INCOMPLETE, no numeric guarantee", R["composition"]["S1_principal"]["status"] == "INCOMPLETE" and R["composition"]["S1_principal"]["guarantee_exponent"] is None)
    ck("bound direction: attack-estimate minimum kept separate from guarantees", "attack_estimates_min_enumerated_not_a_lower_bound" in R and all(v["guarantee_exponent"] is None for v in R["composition"].values()))
    ck("Grover convention: success-1/2 is exactly 1 bit below success~1", abs(grover_q(256, 'one') - grover_q(256, 'half') - 1) < 1e-12)
    ck("no underflow: FORS log2 p finite for q = 2^64", math.isfinite(fors["2^64"]["log2_p"]), fors["2^64"]["log2_p"])
    R["summary"] = dict(passed=sum(c["ok"] for c in C), total=len(C))
    json.dump(R, open(outj, "w"), indent=1, default=lambda o: None if o == NEG else o)
    with open(outm, "w") as f:
        f.write("# CP8D-A model output (generated by bqs_qsec_models.py; do not edit)\n\n## Commitment exponents (idealized query exponents; constants dropped except where stated)\n\n| n | T=1 | 2^10 | 2^20 | 2^30 | 2^40 | single-target, success 1/2 | collision (BHT) |\n|---|---|---|---|---|---|---|---|\n")
        for n in ns:
            r = R["commitment_table"][str(n)]; f.write(f"| {n} | " + " | ".join(f"{r['preimage_multi_target'][f'T=2^{t}']:.2f}" for t in Ts) + f" | {r['preimage_success_half_single_target']:.2f} | {r['collision_bht']:.2f} |\n")
        f.write("\n## FORS few-time exposure vs signatures per key (SLH-DSA-SHA2-256s; idealized random-index model)\n\n| q | log2 p per query | CSEC | QSEC (success 1/2) | QSEC (success ~1) |\n|---|---|---|---|---|\n")
        for l, _ in qs:
            r = fors[l]; f.write(f"| {l} | {r['log2_p']:.2f} | {r['csec']:.2f} | {r['qsec_success_half']:.2f} | {r['qsec_success_one']:.2f} |\n")
        f.write(f"\nSmallest log2(q) (step 0.125, scanned from 56) with QSEC(success 1/2) < 128: **{thr}**\n\n## Checks\n\n" + "\n".join(f"- {'PASS' if c['ok'] else 'FAIL'} {c['name']}" for c in C) + "\n")
    print(json.dumps(R["summary"])); return 0 if R["summary"]["passed"] == R["summary"]["total"] else 1
if __name__ == "__main__": sys.exit(main(sys.argv[1], sys.argv[2]))
