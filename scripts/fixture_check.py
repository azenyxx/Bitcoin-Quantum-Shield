"""BQS CP1: parse upstream mainnet fixtures (read-only) and measure locking-script and spend sizes."""
import sys, os
def vi(b, i):
    x = b[i]
    if x < 0xfd: return x, i + 1
    n = {0xfd: 2, 0xfe: 4, 0xff: 8}[x]; return int.from_bytes(b[i+1:i+1+n], 'little'), i + 1 + n
def parse(b):
    i = 4; seg = b[4] == 0 and b[5] == 1
    if seg: i = 6
    nin, i = vi(b, i); ins = []
    for _ in range(nin):
        i += 36; l, i = vi(b, i); ins.append(l); i += l + 4
    nout, i = vi(b, i); outs = []
    for _ in range(nout):
        i += 8; l, i = vi(b, i); outs.append(l); i += l
    return seg, ins, outs
d = sys.argv[1]
for name in sorted(os.listdir(d)):
    if not name.endswith('.hex') or not name.startswith('main-'): continue
    raw = bytes.fromhex(open(os.path.join(d, name)).read().strip())
    seg, ins, outs = parse(raw)
    print(f"{name[:17]}.. bytes={len(raw)} segwit={seg} scriptSig_lens={ins} scriptPubKey_lens={outs}")
