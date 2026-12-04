"""BQS CP3 synthetic H05/H08 component. *** NON-PRODUCTION: synthetic secrets, synthetic prevout, never broadcast. ***
PQB-style shared table (dummy DER sig + commitment per entry), 7-op selection (index ROLL, DUP PICK, secret ROLL, rung, EQUALVERIFY,
dummy ROLL), key-gather ROLL, CHECKMULTISIG(VERIFY) over selected dummies + one fixed sigma. Commitments: '160' = HASH160 two-rung
(PQB), '256' = SHA-256 hash chain C = SHA256^r(s); round k reveals SHA256^(k)(s) and applies SHA256^(r-k) (HASH256 = 2 applications).
Puzzle (DER-on-SHA256(key)) and SHA-1 menu stages are ELIDED (unsolvable without ~2^45 grind); their measured CP2 costs
(menu 7, puzzle 4 counted ops per stage) are added by the model, not executed here. Usage: synth_round.py <harness> <trace_harness> <outdir>"""
import hashlib, subprocess, sys, os, random, json
H, HT, OUT = sys.argv[1], sys.argv[2], sys.argv[3]
def sha(b): return hashlib.sha256(b).digest()
def rip(b): x = hashlib.new('ripemd160'); x.update(b); return x.digest()
def push(b): return b'\x00' if not b else (bytes([len(b)]) + b if len(b) <= 75 else bytes([0x4c, len(b)]) + b)
def nb(n):
    if n == 0: return b''
    v = n.to_bytes((n.bit_length() + 7) // 8, 'little'); return v + b'\x00' if v[-1] & 0x80 else v
def num(n): return b'\x00' if n == 0 else (bytes([0x50 + n]) if n <= 16 else push(nb(n)))
def vi(n): return bytes([n]) if n < 0xfd else b'\xfd' + n.to_bytes(2, 'little')
def derint(v):
    b = v.to_bytes(max(1, (v.bit_length() + 7) // 8), 'big'); b = b'\x00' + b if b[0] & 0x80 else b; return b'\x02' + bytes([len(b)]) + b
def dersig(r, s): body = derint(r) + derint(s); return b'\x30' + bytes([len(body)]) + body + b'\x01'
def strict_der(g):
    if len(g) < 9 or len(g) > 73 or g[0] != 0x30 or g[1] != len(g) - 3: return False
    lr = g[3]
    if 5 + lr >= len(g): return False
    ls = g[5 + lr]
    if lr + ls + 7 != len(g) or g[2] != 2 or lr == 0 or g[4] & 0x80 or (lr > 1 and g[4] == 0 and not g[5] & 0x80): return False
    if g[lr + 4] != 2 or ls == 0 or g[lr + 6] & 0x80 or (ls > 1 and g[lr + 6] == 0 and not g[lr + 7] & 0x80): return False
    return True
OP = dict(DEPTH=0x74, EQUALVERIFY=0x88, ROLL=0x7a, DUP=0x76, PICK=0x79, SHA256=0xa8, HASH160=0xa9, HASH256=0xaa, RIPEMD160=0xa6, CMSV=0xaf, CMS=0xae)
def chain(x, k):
    for _ in range(k): x = sha(x)
    return x
def build(mode, n, ts, seed=1):
    r = len(ts); sec = [sha(b'BQS-CP3-SYNTHETIC-NONPRODUCTION|%d|%d' % (seed, e)) for e in range(n)]
    if mode == '160':
        C = [rip(sha(s)) for s in sec]; rung = [['HASH160'], ['RIPEMD160']][:r]; rev = lambda e, k: sec[e] if k == 0 else sha(sec[e])
    else:
        C = [chain(s, r) for s in sec]; rung = [['HASH256'] * ((r - k) // 2) + (['SHA256'] if (r - k) % 2 else []) for k in range(r)]
        rev = lambda e, k: chain(sec[e], k)
    D = [dersig(1, e + 1) for e in range(n)]; SIG = [dersig(2, int.from_bytes(sha(b'BQS-CP3-sigma|%d' % k)[:31], 'big')) for k in range(r)]
    assert not any(strict_der(c) for c in C), 'generator refuses DER-parsable commitment'
    ss = [('k', k, j) for k in range(r) for j in range(ts[k] + 1)] + [x for k in range(r) for j in range(ts[k]) for x in (('s', k, j), ('i', k, j))]
    st = list(ss); sc = bytearray(); ops = [0]; plan = []
    def op(o): sc.append(OP[o]); ops[0] += 1
    def dep(l): return len(st) - 1 - st.index(l)
    sc += bytes([OP['DEPTH']]) + num(len(ss)) + bytes([OP['EQUALVERIFY']]); ops[0] += 2
    sc += b'\x51'; st.append('FLOOR')
    for e in reversed(range(n)): sc += push(D[e]) + push(C[e]); st += [('D', e), ('C', e)]
    for k in range(r):
        sc += b'\x00'; st.append(('NULL', k))
        for j in range(ts[k]):
            d = dep(('i', k, j)); sc += num(d); op('ROLL'); st.pop(len(st) - 1 - d); st.append('I'); op('DUP'); op('PICK'); st.append('COPY')
            d = dep(('s', k, j)); sc += num(d); op('ROLL'); st.pop(len(st) - 1 - d); st.append('S')
            for h in rung[k]: op(h)
            op('EQUALVERIFY'); op('ROLL'); del st[-3:]; i = max(x for x, y in enumerate(st) if isinstance(y, tuple) and y[0] == 'D'); st.pop(i); st.append(('SEL', k, j))
        sc += push(SIG[k]) + num(ts[k] + 1); st += [('SIG', k), 'M']
        for j in range(ts[k] + 1): d = dep(('k', k, j)); sc += num(d); op('ROLL'); st.pop(len(st) - 1 - d); st.append(('K', k, j))
        sc += num(ts[k] + 1); op('CMS' if k == r - 1 else 'CMSV'); del st[-(2 * ts[k] + 4):]  # keys t+1, M, sigs t+1, NULL (CP3 fix: was 2t+5)
    return dict(spk=bytes(sc), static_ops=ops[0], C=C, D=D, SIG=SIG, rev=rev, ss=ss, n=n, ts=ts, r=r, rung=rung, mode=mode)
def ser(ssig, outs, lt):
    t = b'\x01\x00\x00\x00\x01' + sha(b'BQS-CP3-SYNTHETIC-PREVOUT') + b'\x00' * 4 + vi(len(ssig)) + ssig + b'\xff' * 4 + vi(len(outs))
    for v, s in outs: t += v.to_bytes(8, 'little') + vi(len(s)) + s
    return t + lt.to_bytes(4, 'little')
OUTS = [(90000, b'\x00\x14' + sha(b'BQS-CP3-synthetic-recipient')[:20])]
def run(Bd, sel, name, vals=None, idxs=None, outs=OUTS, lt=0, keyswap=False, pad=False, nonmin=False, flags=('consensus',), keys_from=None):
    """sel[k] = entry list for round k. vals[(k,j)] overrides revealed value; idxs[(k,j)] overrides index."""
    vals = vals or {}; idxs = idxs or {}; st = list(Bd['ss']) + ['FLOOR']
    for e in reversed(range(Bd['n'])): st += [('D', e), ('C', e)]
    I, sigs = {}, []
    for k in range(Bd['r']):
        st.append(('NULL', k)); sk = []
        for j, e in enumerate(sel[k]):
            st.remove(('i', k, j)); S = list(st)
            i = idxs.get((k, j), (len(S) - 1 - S.index(('C', e)) + 1) if ('C', e) in S else 1); I[(k, j)] = i
            st.remove(('s', k, j)); took = st[-1 - i] if i < len(st) else 'OOB'
            if took != 'OOB': st.remove(took)
            st.append(took); sk.append(took)
        lab = lambda x: Bd['D'][x[1]] if x[0] == 'D' else (Bd['C'][x[1]] if x[0] == 'C' else b'\x01')
        sigs.append([lab(x) if isinstance(x, tuple) else b'\x01' for x in sk] + [Bd['SIG'][k]])
        st = [y for y in st if not (isinstance(y, tuple) and y[0] in ('k',) and y[1] == k)]
        st = st[:len(st) - len(sk) - 1]
    base = OUT + '/' + name; tx0 = ser(b'', outs, lt); open(base + '.unsigned.hex', 'w').write(tx0.hex()); keys = {}
    for k in range(Bd['r']):
        r = subprocess.run([H, 'zkeys', base + '.unsigned.hex', '0', Bd['spk'].hex(), '100000', ','.join(s.hex() for s in sigs[k])], capture_output=True, text=True)
        ks = [l.split()[1] for l in r.stdout.splitlines() if l.startswith('K ')]
        keys[k] = [bytes.fromhex(x) if x != 'FAIL' else b'\x02' + sha(b'placeholder') for x in ks]
        keys[('z', k)] = [l.split()[1] for l in r.stdout.splitlines() if l.startswith('Z ')][0]
    if keys_from: keys = keys_from
    ss = b''
    for lab in Bd['ss']:
        t, k, j = lab
        if t == 'k': kk = keys[k][:]; kk = kk[::-1] if keyswap else kk; ss += push(kk[j])
        elif t == 's': ss += push(vals.get((k, j), Bd['rev'](sel[k][j], k)))
        else: ss += (b'\x4c' + bytes([len(nb(I[(k, j)]))]) + nb(I[(k, j)])) if (nonmin and (k, j) == (0, 0)) else num(I[(k, j)])
    if pad: ss += b'\x51'
    tx = ser(ss, outs, lt); open(base + '.hex', 'w').write(tx.hex()); res = []
    for f in flags:
        r = subprocess.run([H, 'verify', base + '.hex', '0', Bd['spk'].hex(), '100000', f], capture_output=True, text=True); res.append(r.stdout.strip())
    return res, keys, len(ss), len(tx)
def short(r): return ' | '.join(x.split(' flags=')[0].replace('RESULT ', '') + ' [' + x.split('flags=')[1].split()[0] + ']' for x in r)
CFG = {'A_160_r1': ('160', 109, (8,)), 'B_256_r2': ('256', 109, (8, 9)), 'C_256_r3': ('256', 109, (5, 5, 5)), 'D_256_r3_over201': ('256', 109, (7, 7, 7))}
rng = random.Random(20261203); summary = {}
for name, (mode, n, ts) in CFG.items():
    Bd = build(mode, n, ts); pool = list(range(n)); rng.shuffle(pool); sel = []; p = 0
    for t in ts: sel.append(pool[p:p + t]); p += t
    pred = 2 + sum(9 * t + 3 + t * (len(Bd['rung'][k]) - 1) for k, t in enumerate(ts))
    res, keys, ssl, txl = run(Bd, sel, name + '-P1-honest')
    print(f"\n### {name}: mode={mode} n={n} t={ts} rung_ops={[len(x) for x in Bd['rung']]} spk_bytes={len(Bd['spk'])} static_ops={Bd['static_ops']} "
          f"model_dynamic_ops={pred} scriptSig_bytes={ssl} tx_bytes={txl} weight={4*txl}")
    print("  P1 honest:", short(res)); summary[name] = dict(spk=len(Bd['spk']), static=Bd['static_ops'], pred=pred, ss=ssl, tx=txl)
    if name.startswith('D'): continue
    tr = subprocess.run([HT, 'verify', OUT + '/' + name + '-P1-honest.hex', '0', Bd['spk'].hex(), '100000', 'consensus'], capture_output=True, text=True, env=dict(os.environ, BQS_TRACE='1'))
    open(OUT + '/' + name + '-trace.txt', 'w').write(tr.stderr)
    ta = subprocess.run(['python3', '-I', 'scripts/trace_account.py', OUT + '/' + name + '-trace.txt'], capture_output=True, text=True).stdout
    print("  TRACE:", ' '.join(l for l in ta.splitlines() if l.startswith('run') or l.startswith('SPK')).replace('CHECKMULTISIG', 'CMS')[:400])
    T = []
    T.append(('N1 wrong secret (random 32B) r0 s0', dict(vals={(0, 0): sha(b'attacker-guess')})))
    T.append(('N2 duplicate entry within round 0 (secret known)', dict(sel_override=[[sel[0][0]] + [sel[0][0]] + sel[0][2:]] + sel[1:])))
    T.append(('N5 stack padding (+1 scriptSig item)', dict(pad=True)))
    T.append(('N6 index off-by-one (points at dummy)', dict(idxs={(0, 0): None})))
    T.append(('N8 key order swapped (ECDSA-dependent control)', dict(keyswap=True)))
    T.append(('N9 permuted selection order within round 0 (same set)', dict(sel_override=[sel[0][::-1]] + sel[1:])))
    T.append(('M1 non-minimal index push (harmless malleability)', dict(nonmin=True, flags=('consensus', 'standard_minus_constscriptcode'))))
    T.append(('N10 forger: new outputs, same revealed values, keys recomputed (puzzle ELIDED)', dict(outs=[(90000, b'\x00\x14' + sha(b'attacker')[:20])])))
    if Bd['r'] >= 2:
        T.append(('N3 cross-round reuse: round-1 slot re-opens an entry consumed in round 0', dict(sel_override=[sel[0], [sel[0][1]] + sel[1][1:]] + sel[2:],
                  vals={(1, 0): Bd['rev'](sel[0][1], 1)})))
        T.append(('N4 rung downgrade: round-0 slot uses an entry revealed only at round-1 rung', dict(sel_override=[[sel[1][0]] + sel[0][1:], sel[1]] + sel[2:],
                  vals={(0, 0): Bd['rev'](sel[1][0], 1)})))
    for label, kw in T:
        s2 = kw.pop('sel_override', sel)
        if 'idxs' in kw:   # off-by-one relative to honest index
            _, _, _, _ = (None,) * 4
            st = list(Bd['ss']) + ['FLOOR'] + [x for e in reversed(range(n)) for x in (('D', e), ('C', e))] + [('NULL', 0)]
            st.remove(('i', 0, 0)); kw['idxs'] = {(0, 0): len(st) - 1 - st.index(('C', s2[0][0])) + 2}
        res2, k2, _, _ = run(Bd, s2, name + '-' + label.split()[0], **kw)
        zsame = ''
        if label.startswith('N9'): zsame = ' digest_identical_to_honest=' + str(k2[('z', 0)] == keys[('z', 0)])
        print(f"  {label}: {short(res2)}{zsame}")
json.dump(summary, open(OUT + '/summary.json', 'w'), indent=1)
# correlation probe on B (reduced-parameter predicate p=1/8, NOT the DER predicate)
Bd = build('256', 109, (8, 9)); pool = list(range(109)); random.Random(7).shuffle(pool); s0, s1 = pool[:8], pool[8:17]
g0 = [Bd['SIG'][0]]; g1 = [Bd['SIG'][0]] + [Bd['D'][e] for e in s0]; g2 = [Bd['SIG'][1]] + [Bd['D'][e] for e in s1]
grp = ';'.join(','.join(x.hex() for x in g) for g in (g0, g1, g2))
r = subprocess.run([H, 'corr', Bd['spk'].hex(), '60000', grp], capture_output=True, text=True, timeout=200); print("\n" + r.stdout.strip())
