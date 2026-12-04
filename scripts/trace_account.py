"""BQS CP2: interpreter-level accounting from the traced Core v32.1 EvalScript (scriptPubKey run)."""
import sys
N = {0x61:'NOP',0x63:'IF',0x64:'NOTIF',0x67:'ELSE',0x68:'ENDIF',0x69:'VERIFY',0x6b:'TOALT',0x6c:'FROMALT',0x6d:'2DROP',0x74:'DEPTH',0x75:'DROP',0x76:'DUP',
     0x77:'NIP',0x78:'OVER',0x79:'PICK',0x7a:'ROLL',0x7c:'SWAP',0x7d:'TUCK',0x82:'SIZE',0x87:'EQUAL',0x88:'EQUALVERIFY',0xa3:'MIN',0xa4:'MAX',0xa6:'RIPEMD160',
     0xa7:'SHA1',0xa8:'SHA256',0xa9:'HASH160',0xaa:'HASH256',0xab:'CODESEP',0xac:'CHECKSIG',0xad:'CHECKSIGVERIFY',0xae:'CHECKMULTISIG',0xaf:'CHECKMULTISIGVERIFY'}
runs, cur, last = [], [], -1
for ln in open(sys.argv[1]):
    if not ln.startswith('T '): continue
    off, op, n, ex, st, top, sv = ln.split()[1:]; rec = (int(off), int(op, 16), int(n), int(ex), int(st), int(top))
    if rec[0] <= last: runs.append(cur); cur = []
    cur.append(rec); last = rec[0]
runs.append(cur)
for k, run in enumerate(runs):
    print(f"run{k}: ops_traced={len(run)} max_off={max(r[0] for r in run)} final_nOpCount={run[-1][2]} max_stack={max(r[4] for r in run)} max_top_elem={max(r[5] for r in run)}")
spk = max(runs, key=lambda r: max(x[0] for x in r))
counted = [r for r in spk if r[1] > 0x60]; prev = 0; jumps = []
for r in spk:
    if r[2] - prev > 1: jumps.append((r[0], N.get(r[1], hex(r[1])), r[2] - prev - 1))
    prev = r[2]
print(f"SPK: counted_ops_static_executed={len(counted)} unexecuted_counted={sum(1 for r in counted if not r[3])} final_nOpCount={spk[-1][2]} CHECKMULTISIG_key_increments={jumps}")
seq, pushes = [], 0
for r in spk:
    if r[1] <= 0x60: pushes += 1; continue
    if pushes: seq.append(f"p{pushes}"); pushes = 0
    nm = N.get(r[1], hex(r[1])); seq.append(f"{nm}@{r[0]}[n={r[2]}]" if nm.startswith('CHECK') or nm in ('DEPTH','SHA1') else nm)
if pushes: seq.append(f"p{pushes}")
print("SEQ", ' '.join(seq))
