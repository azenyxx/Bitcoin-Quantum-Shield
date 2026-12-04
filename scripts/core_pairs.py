"""BQS CP2: pair fixture spends with prevouts by txid; emit verification jobs + negative mutation vectors."""
import sys, os, glob, hashlib, json
def vi(b, i):
    x = b[i]
    if x < 0xfd: return x, i + 1
    n = {0xfd: 2, 0xfe: 4, 0xff: 8}[x]; return int.from_bytes(b[i+1:i+1+n], 'little'), i + 1 + n
def parse(raw):
    seg = raw[4] == 0 and raw[5] == 1; i = 6 if seg else 4; b0 = i
    n, i = vi(raw, i); ins = []
    for _ in range(n):
        prev = raw[i:i+32][::-1].hex(); idx = int.from_bytes(raw[i+32:i+36], 'little'); i += 36
        l, i = vi(raw, i); ins.append(dict(prev=prev, idx=idx, ss_off=i, ss_len=l)); i += l + 4
    n, i = vi(raw, i); outs = []
    for _ in range(n):
        vo = i; val = int.from_bytes(raw[i:i+8], 'little'); i += 8; l, i = vi(raw, i)
        outs.append(dict(value=val, voff=vo, spk=raw[i:i+l].hex(), soff=i)); i += l
    nw = raw[:4] + raw[b0:i] + raw[-4:]; w = len(nw) * 3 + len(raw)
    return dict(seg=seg, ins=ins, outs=outs, txid=hashlib.sha256(hashlib.sha256(nw).digest()).digest()[::-1].hex(),
                weight=w, vsize=(w + 3) // 4, size=len(raw))
roots, outdir = sys.argv[1:-1], sys.argv[-1]; txs = {}
for r in roots:
    for f in sorted(glob.glob(os.path.join(r, '*.hex'))):
        try:
            raw = bytes.fromhex(open(f).read().strip()); t = parse(raw)
        except Exception as e:
            print('SKIP', os.path.basename(f), type(e).__name__, str(e)[:80]); continue
        t['file'] = f; t['raw'] = raw; txs[t['txid']] = t
for k, v in txs.items():
    print('TX', os.path.basename(v['file'])[:40], 'txid', k[:16], 'size', v['size'], 'vsize', v['vsize'], 'weight', v['weight'], 'segwit', v['seg'],
          'txid_matches_filename', k in os.path.basename(v['file']))
jobs = []
for t in txs.values():
    for n, inp in enumerate(t['ins']):
        p = txs.get(inp['prev'])
        if p:
            o = p['outs'][inp['idx']]
            jobs.append(dict(file=t['file'], nin=n, spk=o['spk'], amount=o['value'], spend=t['txid'], lock=p['txid'], spk_len=len(o['spk']) // 2))
os.makedirs(outdir, exist_ok=True); negs = []
for j in jobs:
    if j['spk_len'] < 1000: continue
    t = txs[j['spend']]; raw = t['raw']; tag = j['spend'][:8]; m = {}
    r = bytearray(raw); v = t['outs'][0]['voff']; r[v:v+8] = (t['outs'][0]['value'] - 1).to_bytes(8, 'little'); m['value_minus_1sat'] = r
    r = bytearray(raw); r[-4] ^= 1; m['locktime_bitflip'] = r
    r = bytearray(raw); o = t['outs'][0]; r[o['soff'] + len(o['spk']) // 2 - 1] ^= 1; m['recipient_spk_bitflip'] = r
    s = t['ins'][j['nin']]; r = bytearray(raw); r[s['ss_off'] + s['ss_len'] // 2] ^= 1; m['scriptsig_mid_bitflip'] = r
    for k, r in m.items():
        p = os.path.join(outdir, f'{tag}-{k}.hex'); open(p, 'w').write(bytes(r).hex()); negs.append(dict(j, file=p, mutation=k))
for j in jobs: print('JOB', json.dumps(j))
for j in negs: print('NEG', json.dumps(j))
