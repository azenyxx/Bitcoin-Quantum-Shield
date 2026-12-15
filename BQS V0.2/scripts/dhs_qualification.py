"""BQS CP4 DHS bounded closure experiment. *** SYNTHETIC / NON-PRODUCTION ***
Hypothesis H-DHS-1: CHECKMULTISIG+FindAndDelete cannot enforce distinct deletion sets; a holder of t revealed deletion items can
produce 2^t - 1 distinct consensus-valid digests (subsets via duplicates) plus filler variants.
Construction under test (NOT a secure design; isolates semantics): spk = OP_0 OP_IF <D_1..D_n> OP_ENDIF OP_CHECKMULTISIG,
scriptSig = [OP_0, sigs.., OP_k, keys.., OP_k]. The table sits in a NON-EXECUTED branch (H12/H15 question: does FindAndDelete
still remove it from scriptCode?). Control: the honest 4-distinct set. Keys are recovered per digest (public functions of z)."""
import hashlib, subprocess, sys, itertools, os
H, OUT = sys.argv[1], sys.argv[2]
def sha(b): return hashlib.sha256(b).digest()
def push(b): return bytes([len(b)]) + b
def vi(n): return bytes([n]) if n < 0xfd else b'\xfd' + n.to_bytes(2, 'little')
def dersig(r, s):
    def di(v):
        b = v.to_bytes(max(1, (v.bit_length() + 7) // 8), 'big'); b = b'\x00' + b if b[0] & 0x80 else b; return b'\x02' + bytes([len(b)]) + b
    body = di(r) + di(s); return b'\x30' + bytes([len(body)]) + body + b'\x01'
def ser(ss, lt=0):
    return (b'\x01\x00\x00\x00\x01' + sha(b'BQS-CP4-SYNTHETIC-PREVOUT') + b'\x00' * 4 + vi(len(ss)) + ss + b'\xff' * 4 + b'\x01'
            + (90000).to_bytes(8, 'little') + b'\x16\x00\x14' + sha(b'BQS-CP4-synthetic-recipient')[:20] + lt.to_bytes(4, 'little'))
n = 8; D = [dersig(1, e + 1) for e in range(n)]; FILL = dersig(1, 99)
spk = b'\x00\x63' + b''.join(push(d) for d in D) + b'\x68\xae'   # OP_0 OP_IF table OP_ENDIF OP_CHECKMULTISIG
def attempt(sigs, tag):
    f = f"{OUT}/{tag}.unsigned.hex"; open(f, 'w').write(ser(b'').hex())
    r = subprocess.run([H, 'zkeys', f, '0', spk.hex(), '100000', ','.join(s.hex() for s in sigs)], capture_output=True, text=True)
    z = [l.split()[1] for l in r.stdout.splitlines() if l.startswith('Z ')][0]; ks = [bytes.fromhex(l.split()[1]) for l in r.stdout.splitlines() if l.startswith('K ')]
    k = len(sigs); ss = b'\x00' + b''.join(push(s) for s in sigs) + bytes([0x50 + k]) + b''.join(push(x) for x in ks) + bytes([0x50 + k])
    g = f"{OUT}/{tag}.hex"; open(g, 'w').write(ser(ss).hex())
    v = subprocess.run([H, 'verify', g, '0', spk.hex(), '100000', 'consensus'], capture_output=True, text=True).stdout.strip()
    return z, v
print(f"spk_bytes={len(spk)} counted_static_ops=3 (IF, ENDIF, CHECKMULTISIG) table_entries={n} table_in_non_executed_branch=True")
zc, vc = attempt(D[:4], 'control-4-distinct'); print("CONTROL honest distinct {D1..D4}:", vc.split(' flags')[0], "z=", zc[:16])
revealed = D[:4]; digests = {}; valid = 0; total = 0
for combo in itertools.combinations_with_replacement(range(4), 4):
    z, v = attempt([revealed[i] for i in combo], 'ms-' + ''.join(map(str, combo))); total += 1; valid += v.startswith('RESULT VALID')
    digests.setdefault(z, set()).add(frozenset(combo))
print(f"MULTISETS of size 4 over 4 revealed items: tried={total} consensus_VALID={valid} distinct_digests={len(digests)} (expected 2^4-1=15)")
print("  every digest corresponds to exactly one deletion SET:", all(len(v) == 1 for v in digests.values()))
zf, vf = attempt([D[0], D[1], D[2], FILL], 'filler'); z3 = [z for z, sets in digests.items() if frozenset({0, 1, 2}) in sets][0]
print("FILLER (D1,D2,D3,+non-table DER sig):", vf.split(' flags')[0], "| digest equals {D1,D2,D3}-subset digest:", zf == z3)
zx, _ = attempt([FILL], 'only-filler'); zy, _ = attempt([D[0]], 'only-D1')
print("NON-EXECUTED-BRANCH deletion changes digest (z{D1} != z{filler}):", zx != zy)
