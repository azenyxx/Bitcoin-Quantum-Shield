import json, os, subprocess, sys, time, base64, urllib.request, urllib.error, socket, secrets, re, fcntl, struct
BIN, BN, WD, LD = sys.argv[1:5]; os.makedirs(f"{WD}/specs", exist_ok=True)
R = []; LOG = open(f"{LD}/runner.log", "w")
def log(*a): print(*a, file=LOG, flush=True)
def ok(v): return v is not None and v != "" and v != [] and v != {}
def same(a, b): return ok(a) and ok(b) and a == b          # F-091: empty never matches
def rec(rid, fixture, expected, observed, rc, verdict, limit=""):
    R.append(dict(id=rid, fixture=fixture, expected=expected, observed=str(observed)[:600], exit=rc, verdict=verdict, limitation=limit))
    print(f"[{verdict}] {rid}: {str(observed)[:110]}", flush=True)
HEX64 = re.compile(r"^[0-9a-f]{64}$")
def valid_snap(sn): return isinstance(sn, tuple) and len(sn) == 3 and isinstance(sn[0], int) and not isinstance(sn[0], bool) and sn[0] >= 0 and isinstance(sn[1], str) and bool(HEX64.match(sn[1])) and isinstance(sn[2], str) and bool(HEX64.match(sn[2]))
st = [same("", "") is False, same(None, None) is False, same([], []) is False, same("a", "a") is True, same("a", "b") is False]
def verdict_reject(rejected, disc_found, chain_unchanged):
    if rejected is None: return "BLOCKED"
    if not rejected: return "FAIL"
    if not chain_unchanged: return "FAIL"
    return "PASS" if disc_found else "PARTIAL"
st += [verdict_reject(False, True, True) == "FAIL", verdict_reject(True, False, True) == "PARTIAL", verdict_reject(True, True, False) == "FAIL", verdict_reject(None, True, True) == "BLOCKED"]
st += [valid_snap((1, "a"*64, "b"*64)) is True, valid_snap((1, "", "b"*64)) is False, valid_snap((None, "a"*64, "b"*64)) is False, valid_snap((True, "a"*64, "b"*64)) is False, valid_snap(None) is False]
rec("F091-SELFTEST", "runner", "all accounting self-checks true", st, 0, "PASS" if all(st) else "FAIL")
if not all(st): sys.exit(5)
s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
fl = struct.unpack('16sH', fcntl.ioctl(s, 0x8913, struct.pack('16sH', b'lo', 0))[:18])[1]; fcntl.ioctl(s, 0x8914, struct.pack('16sH', b'lo', fl | 1))
ifs = [l.split(':')[0].strip() for l in open('/proc/net/dev').read().splitlines()[2:]]
routes = [l.split()[0] for l in open('/proc/net/route').read().splitlines()[1:]]
def direct(ip):
    c = socket.socket(); c.settimeout(3)
    try: c.connect((ip, 443)); return "CONNECTED"
    except OSError as e: return f"errno={e.errno}"
d1, d2 = direct("1.1.1.1"), direct("140.82.112.3")
iso = (ifs == ["lo"]) and routes == [] and "CONNECTED" not in (d1, d2)
rec("ISO-1", "netns", "only lo; no routes; direct TCP fails (no proxy involved)", f"ifaces={ifs} routes={routes} 1.1.1.1:{d1} 140.82.112.3:{d2}", 0, "PASS" if iso else "FAIL")
if not iso: print("ABORT: isolation not established"); sys.exit(4)
PW = secrets.token_hex(16); OP = urllib.request.build_opener(urllib.request.ProxyHandler({}))
class RpcProtocolError(Exception): pass
def rpc(m, *p):
    q = urllib.request.Request("http://127.0.0.1:18443/", data=json.dumps({"jsonrpc": "1.0", "id": 1, "method": m, "params": list(p)}).encode(),
        headers={"Authorization": "Basic " + base64.b64encode(f"bqs:{PW}".encode()).decode(), "content-type": "text/plain"})
    try: r = json.load(OP.open(q, timeout=300))
    except urllib.error.HTTPError as e: r = json.load(e)
    log("RPC", m, json.dumps(p)[:200], "->", json.dumps(r)[:400])
    if not isinstance(r, dict) or "result" not in r or "error" not in r: raise RpcProtocolError(f"malformed response to {m}")
    if r["error"] is not None and not (isinstance(r["error"], dict) and "message" in r["error"]): raise RpcProtocolError(f"malformed error for {m}")
    return r["result"], r["error"]
DD = f"{WD}/dd"; ARGS = [BIN, "-regtest", f"-datadir={DD}", "-nolisten", "-noconnect", "-dnsseed=0", "-fixedseeds=0", "-discover=0", "-natpmp=0",
    "-server=1", "-rpcbind=127.0.0.1", "-rpcallowip=127.0.0.1", "-rpcuser=bqs", f"-rpcpassword={PW}", "-printtoconsole=0"]
P = None
def start(tag):
    global P; os.makedirs(DD, exist_ok=True); P = subprocess.Popen(ARGS, stdout=open(f"{LD}/bitcoind-{tag}.out", "w"), stderr=subprocess.STDOUT)
    for _ in range(120):
        if P.poll() is not None: return False
        try:
            r, e = rpc("getblockcount")
            if e is None and r is not None: return True
        except Exception: pass
        time.sleep(1)
    return False
def stop():
    rpc("stop"); return P.wait(timeout=180)
DBG = f"{DD}/regtest/debug.log"
def dbgpos(): return os.path.getsize(DBG) if os.path.exists(DBG) else 0
def dbgnew(pos):
    with open(DBG, errors="replace") as f: f.seek(pos); return [l for l in f.read().splitlines() if "bqs" in l.lower()]
HEX64 = re.compile(r"^[0-9a-f]{64}$")
def valid_snap(sn): return isinstance(sn, tuple) and len(sn) == 3 and isinstance(sn[0], int) and not isinstance(sn[0], bool) and sn[0] >= 0 and isinstance(sn[1], str) and bool(HEX64.match(sn[1])) and isinstance(sn[2], str) and bool(HEX64.match(sn[2]))
def snap():
    (h, e1), (t, e2), (u, e3) = rpc("getblockcount"), rpc("getbestblockhash"), rpc("gettxoutsetinfo", "hash_serialized_3")
    if e1 or e2 or e3 or not isinstance(u, dict): return None
    sn = (h, t, u.get("hash_serialized_3")); return sn if valid_snap(sn) else None
def same_snap(a, b): return valid_snap(a) and valid_snap(b) and a == b
def tool(name, spec):
    p = f"{WD}/specs/{name}.spec"; open(p, "w").write(spec)
    r = subprocess.run([BN, "l4", "build", p], capture_output=True, text=True, timeout=600)
    out = r.stdout.strip().splitlines(); hx = out[-1] if out else ""
    rv = [l for l in r.stderr.splitlines() if l.startswith("RUSTVERIFY")]
    log("TOOL", name, "rc", r.returncode, rv, r.stderr[-300:]); return r.returncode, hx, rv
sp = subprocess.run([BN, "l4", "spks"], capture_output=True, text=True); SPK = dict(l.split() for l in sp.stdout.split("\n") if l.strip())
rec("TOOL-SPKS", "bqs-native l4 spks", "6 spk entries", sorted(SPK), sp.returncode, "PASS" if sp.returncode == 0 and len(SPK) == 6 else "FAIL")
W = SPK["wsh_true"]
try:
    up = start("1"); rec("L-1 guarded start", "isolated regtest flags", "RPC up", up, 0 if up else 1, "PASS" if up else "FAIL")
    if not up: sys.exit(6)
    desc = rpc("getdescriptorinfo", f"raw({W})")[0]["descriptor"]
    g, e = rpc("generatetodescriptor", 110, desc)
    cbh = rpc("getblockhash", 1)[0]; blk = rpc("getblock", cbh, 2)[0]; cb = blk["tx"][0]; V = round(cb["vout"][0]["value"] * 1e8)
    rec("L-2 synthetic coinbase", "generatetodescriptor raw(P2WSH(OP_TRUE))", "110 blocks; cb vout0 spk = wsh_true", f"blocks={len(g or [])} cbspk={cb['vout'][0]['scriptPubKey']['hex'][:20]}.. value={V}", 0,
        "PASS" if g and len(g) == 110 and cb["vout"][0]["scriptPubKey"]["hex"] == W else "FAIL")
    conf = rpc("gettxout", cb["txid"], 0)[0]
    rec("L-3 maturity", "coinbase h=1", ">=100 confirmations", (conf or {}).get("confirmations"), 0, "PASS" if conf and conf["confirmations"] >= 100 else "FAIL")
    OUTS = ["320A", "320A", "320B", "256R", "128s", "unk"]; AMT = 800000000; chg = V - AMT * len(OUTS) - 10000
    rc, fhex, _ = tool("F1", f"in {cb['txid']} 0 {V} {W} wsh_true\n" + "".join(f"out {AMT} {SPK[o]}\n" for o in OUTS) + f"out {chg} {W}\n")
    F1, e = rpc("sendrawtransaction", fhex, 0); path = "mempool"
    if e: log("F1 mempool rejected", e); rb, e2 = rpc("generateblock", desc, [fhex]); path = f"generateblock ({e['message'][:60]})"; F1 = rpc("decoderawtransaction", fhex)[0]["txid"] if not e2 else None
    else: rpc("generatetodescriptor", 1, desc)
    fo = [rpc("gettxout", F1, i)[0] if F1 else None for i in range(6)]
    okf = F1 and all(fo[i] and fo[i]["scriptPubKey"]["hex"] == SPK[OUTS[i]] for i in range(6))
    rec("L-4 BQS-320 funding", "spec F1 (6 BQS outputs)", "6 confirmed BQS outputs with expected spks", f"txid={F1} path={path} present={[bool(x) for x in fo]}", rc, "PASS" if okf else "FAIL")
    if not okf: raise SystemExit(7)
    def inp(i, signer, val=AMT): return f"in {F1} {i} {val} {SPK[OUTS[i]]} {signer}\n"
    def neg(rid, name, spec, expect_codes=None, expect_str=None, expect_rust=None):
        rc, hx, rv = tool(name, spec); pos = dbgpos(); before = snap()
        if not hx: rec(rid, name, expect_codes or expect_str, f"tool rc={rc} no tx", rc, "BLOCKED", "tool produced no transaction"); return None
        ta, tae = rpc("testmempoolaccept", [hx], 0); gb, gbe = rpc("generateblock", desc, [hx]); after = snap(); new = dbgnew(pos)
        rejected = None if (gb is None and gbe is None) else (gbe is not None)
        txt = " | ".join([str((gbe or {}).get("message", "")), str((ta or [{}])[0].get("reject-reason", "")), *new])
        diag = [m.groups() for m in (re.search(r"BQS-DIAG verify_input_v2 n_in=(\d+) rc=(-?\d+) detail=(\d+)", l) for l in new) if m]
        if rc != 0: rec(rid, name, "tool rc 0", f"tool rc={rc}", rc, "BLOCKED", "tool failed"); return None
        if expect_codes: found = len(diag) > 0 and all(d[1] != "0" for d in diag) and any(d[2] in expect_codes for d in diag)
        else: found = bool(expect_str) and expect_str in str((gbe or {}).get("message", ""))
        if expect_rust is not None: found = found and len(diag) == 0
        v = verdict_reject(rejected, found, same_snap(before, after))
        if expect_rust is not None and not any(f"code={expect_rust}" in x for x in rv): v = "FAIL" if v == "PASS" else v
        rec(rid, name, f"reject; discriminator {expect_codes or expect_str}; chain unchanged" + (f"; RUSTVERIFY code={expect_rust}" if expect_rust is not None else ""),
            f"gb_err={(gbe or {}).get('message','')[:140]} | mempool={(ta or [{}])[0].get('reject-reason')} | rust={rv} | diag={diag} | unchanged={same_snap(before, after)}", rc, v)
        return gbe
    O = f"out 799990000 {W}\n"
    neg("N-01 invalid PQ sig", "N01", inp(1, "320A") + O + "mut flip_sig 0\n", ["15", "109"])
    neg("N-02 changed recipient", "N02", inp(1, "320A") + O + "mut out_spk_flip 0\n", ["15", "109"])
    neg("N-03 changed amount", "N03", inp(1, "320A") + O + "mut out_value 0 799980000\n", ["15", "109"])
    neg("N-04 incorrect spent context", "N04", inp(1, "320A") + O + f"signspent 0 {AMT+1}\n", ["15", "109"])
    neg("N-05 wrong input association", "N05", inp(0, "320A") + inp(1, "320A") + f"out 1599990000 {W}\n" + "mut swap_sig 0 1\n", ["15", "109"])
    neg("N-06 cross-profile 256R", "N06", inp(3, "256R") + O, ["104"])
    neg("N-07 unknown algorithm", "N07", inp(5, "unk") + O, ["13"])
    neg("N-08 weaker 128s", "N08", inp(4, "128s") + O, ["17"])
    neg("N-09 missing witness", "N09", inp(2, "none") + O, ["6"])
    neg("N-10 invalid proof", "N10", inp(2, "320B") + O + "mut bad_ctrl 0\n", ["8"])
    neg("N-11 missing input", "N11", f"in {'ab'*32} 0 {AMT} {SPK['320A']} 320A\n" + O, expect_str="missingorspent")
    neg("N-13 duplicate input", "N13", inp(2, "none") + inp(2, "none") + O, expect_str="bad-txns-inputs-duplicate")
    neg("N-14 negative output", "N14", inp(2, "none") + O + "mut out_value 0 18446744073709551615\n", expect_str="bad-txns-vout-negative")
    neg("N-15 output > MAX_MONEY", "N15", inp(2, "none") + O + "mut out_value 0 2100000000000001\n", expect_str="bad-txns-vout-toolarge")
    neg("N-16 F-75 outputs > inputs (valid sig)", "N16", inp(1, "320A") + f"out 900000000 {W}\n", expect_str="bad-txns-in-belowout", expect_rust=0)
    _, n1, _ = tool("N01b", inp(1, "320A") + O + "mut flip_sig 0\n")
    e1 = rpc("generateblock", desc, [n1])[1]; e2 = rpc("generateblock", desc, [n1])[1]
    rec("C-1 cold/warm repeat (invalid)", "N01b x2 via generateblock", "identical non-empty verdicts", f"{(e1 or {}).get('message','')[:80]} || {(e2 or {}).get('message','')[:80]}", 0,
        "PARTIAL" if same((e1 or {}).get("message"), (e2 or {}).get("message")) else "FAIL", "F-096: repeatability of rejection only; not cache evidence")
    rc, s1, rv = tool("S1", inp(0, "320A") + O)
    rec("L-5 PQ authorization (tool)", "S1 spec", "RUSTVERIFY code=0", rv, rc, "PASS" if rc == 0 and rv == ["RUSTVERIFY in=0 code=0"] else "FAIL")
    t1, _ = rpc("testmempoolaccept", [s1], 0); t2, _ = rpc("testmempoolaccept", [s1], 0)
    rec("L-6 local submission (mempool)", "S1", "observe mempool verdict", (t1 or [{}])[0], 0, "PASS" if (t1 or [{}])[0].get("allowed") else "PARTIAL", "mempool policy outcome recorded as observed")
    rec("C-2 cold/warm repeat (valid, mempool)", "S1 x2", "identical non-empty verdicts", f"{t1} || {t2}", 0, "PARTIAL" if same(t1, t2) else "FAIL", "F-096: repeatability of policy rejection only")
    pa = dbgpos(); ca, cae = rpc("generateblock", desc, [s1], False); la = [l for l in dbgnew(pa) if "BQS-DIAG" in l]
    pb = dbgpos(); cb2, cbe = rpc("generateblock", desc, [s1], False); lb = [l for l in dbgnew(pb) if "BQS-DIAG" in l]
    rec("C-3 script-cache observation", "S1 TestBlockValidity x2 (submit=false)", "verifier invoked on 1st; on 2nd: 0 invocations => cache hit", f"1st ok={cae is None and isinstance(ca, dict)} diag={len(la)}; 2nd ok={cbe is None and isinstance(cb2, dict)} diag={len(lb)}", 0,
        ("PASS" if (cae is None and cbe is None and len(la) >= 1 and len(lb) == 0) else ("PARTIAL" if cae is None and cbe is None and len(la) >= 1 else "FAIL")), "cache-hit inferred from absent verifier invocation; source reason for non-hit (parallel checks) in report")
    pos = dbgpos(); gb, gbe = rpc("generateblock", desc, [s1]); S1 = rpc("decoderawtransaction", s1)[0]["txid"]; lc = [l for l in dbgnew(pos) if "BQS-DIAG" in l]
    rec("C-4 connect after checks", "S1 generateblock submit", "observe verifier invocations on real connect", f"diag={len(lc)}", 0, "PASS" if gb and len(lc) >= 0 else "FAIL", "observation only")
    spent = rpc("gettxout", F1, 0)[0]; new = rpc("gettxout", S1, 0)[0]
    rec("L-7 block confirmation", "S1 via generateblock", "block accepted", gb if gb else gbe, 0, "PASS" if gb and not gbe else "FAIL")
    rec("L-8 UTXO verification", "S1", "F1:0 spent; S1:0 present", f"F1:0={spent} S1:0={'present' if new else None}", 0, "PASS" if spent is None and new else "FAIL")
    neg("N-12 double spend", "N12", inp(0, "320A") + f"out 799980000 {W}\n", expect_str="missingorspent")
    neg("N-17 invalid sig in block, chainstate unchanged", "N17", inp(1, "320A") + O + "mut flip_sig 0\n", ["15", "109"])
    b = snap(); rc1 = stop(); up = start("2"); a = snap() if up else None
    rec("R-1 BQS-state restart", "after S1", "tip and UTXO hash identical; F1:0 spent, S1:0 present", f"before={b} after={a} stop_rc={rc1}", rc1,
        "PASS" if up and same(b, a) and rpc("gettxout", F1, 0)[0] is None and rpc("gettxout", S1, 0)[0] else "FAIL")
    bs1 = b[1]; rpc("invalidateblock", bs1); restored = rpc("gettxout", F1, 0, True)[0]; mp = rpc("getrawmempool")[0]
    x1 = rpc("generateblock", desc, [])[0]; x2 = rpc("generateblock", desc, [])[0]; rpc("reconsiderblock", bs1); tip = rpc("getbestblockhash")[0]
    unsp = rpc("gettxout", F1, 0, True)[0]
    rec("G-1 competing-branch reorg", "invalidate S1 block, mine 2-block branch, reconsider", "new branch active; S1 block inactive; F1:0 unspent on active chain",
        f"restored_after_invalidate={bool(restored)} mempool_has_S1={S1 in (mp or [])} newtip={tip==(x2 or {}).get('hash')} F1:0_unspent={bool(unsp)}", 0,
        "PASS" if restored and x2 and tip == x2.get("hash") and unsp else "FAIL", "if S1 re-entered the mempool, F1:0 is unspent only on the chain")
    gb2, gbe2 = rpc("generateblock", desc, [s1])
    rec("G-2 re-inclusion on new branch", "S1 re-validated", "accepted; F1:0 spent", f"gb={bool(gb2)} err={gbe2} F1:0={rpc('gettxout', F1, 0)[0]}", 0, "PASS" if gb2 and not gbe2 and rpc("gettxout", F1, 0)[0] is None else "FAIL")
    rc2 = stop(); rec("L-10 shutdown", "rpc stop", "exit 0", rc2, rc2, "PASS" if rc2 == 0 else "FAIL")
finally:
    if P and P.poll() is None: P.kill(); P.wait()
    cl = [l for l in open(DBG, errors="replace").read().splitlines() if "shutdown counters" in l] if os.path.exists(DBG) else []
    json.dump(dict(results=R, shutdown_counters=cl), open(f"{LD}/results.json", "w"), indent=1)
    print("COUNTERS:", *[c.split("counters:")[1].strip()[:240] for c in cl], sep="\n  ")
