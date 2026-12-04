"""BQS CP1: static count of consensus-counted opcodes (opcode > OP_16) in the upstream mainnet PQB locking
script (fixture main-7bad...). Does not add CHECKMULTISIG key counts (added at execution time)."""
import sys
raw = bytes.fromhex(open(sys.argv[1]).read().strip())
i = 4 + (2 if raw[4] == 0 and raw[5] == 1 else 0)
def vi(i):
    x = raw[i]
    if x < 0xfd: return x, i + 1
    n = {0xfd: 2, 0xfe: 4, 0xff: 8}[x]; return int.from_bytes(raw[i+1:i+1+n], 'little'), i + 1 + n
nin, i = vi(i)
for _ in range(nin): i += 36; l, i = vi(i); i += l + 4
nout, i = vi(i); i += 8; l, i = vi(i); s = raw[i:i+l]
j = ops = pushes = cms = 0; maxpush = 0
while j < len(s):
    o = s[j]; j += 1
    if 0 < o <= 0x4e:
        n = o if o < 0x4c else int.from_bytes(s[j:j+{0x4c:1,0x4d:2,0x4e:4}[o]], 'little'); j += {0x4c:1,0x4d:2,0x4e:4}.get(o, 0)
        j += n; pushes += 1; maxpush = max(maxpush, n)
    elif o > 0x60:
        ops += 1; cms += o in (0xae, 0xaf)
print(f"script_bytes={len(s)} counted_ops={ops} checkmultisig={cms} pushes={pushes} max_push={maxpush} first_byte=0x{s[0]:02x}")
