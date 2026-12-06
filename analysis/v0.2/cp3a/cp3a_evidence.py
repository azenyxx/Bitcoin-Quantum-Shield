#!/usr/bin/env python3
"""CP3A evidence: (1) frozen V7 byte-identity and rerun; (2) exact re-certification of the A1-R maximum;
(3) static code-order facts C1-C3 of the BQS-320 verifier (static text checks; no instrumented execution).
Usage: python3 -I cp3a_evidence.py <repo_root>. Exits 1 on any failed check."""
import hashlib, re, subprocess, sys
from fractions import Fraction as F
from math import isqrt
R = sys.argv[1]; res = []
def check(n, ok, info=""): res.append(bool(ok)); print(("PASS " if ok else "FAIL ") + n + (f"  [{info}]" if info else ""))
v7 = f"{R}/research/v0.2/cp2f/bqs_qsec_models_v7.py"
h = hashlib.sha256(open(v7, "rb").read()).hexdigest()
man = open(f"{R}/research/v0.2/cp2f/DELTA-MANIFEST.sha256").read()
check("V7 byte-identical to CP2F manifest entry", f"{h}  bqs_qsec_models_v7.py" in man, h[:16])
out = subprocess.run([sys.executable, "-I", v7], capture_output=True, text=True)
check("frozen V7 rerun: exit 0, 107/107", out.returncode == 0 and "107 run, 107 passed, 0 failed" in out.stdout)
check("frozen V7: no certified False", "False" not in out.stdout)
# exact re-certification of the worst cell (conservative C = 2^20, T = 2^40, d = 32, K = L)
M = 2 ** 320; Q = 2 ** 128; QP = Q + 34; S = 2 ** 700
def sqrt_up(x):
    x = F(x); n = -((-x.numerator * S * S) // x.denominator); r = isqrt(n); r += (r * r < n); return F(r, S)
def root4_up(n, b):
    N = n << (4 * b); r = isqrt(isqrt(N))
    while r ** 4 < N: r += 1
    while r > 0 and (r - 1) ** 4 >= N: r -= 1
    return F(r, 2 ** b)
C = 2 ** 20; pred = root4_up((C + 2) * (2 * C + 3) * (3 * C + 4), 64) / 2 ** 384
T = 2 ** 40; L = T * 2 ** 32; B = T * (2 ** 32 - 1); N = L + B
tot = (L * (F(1, 2 ** 128) + F(1, 2 ** 136) + F(1, 2 ** 144)) + F(L * (L - 1), 2 ** 257) + F(N * (N - 1), 2 * M)
       + (sqrt_up(T * (QP * sqrt_up(10) / 2 ** 160 + F(1, 2 ** 160)) ** 2) + 2 * QP * sqrt_up(L * pred + F(2 * B, M * M))) ** 2)
check("exact: Adv_A1-R(2^128) <= 6e-7 at worst cell (C<=2^20, T=2^40, d=32, K=L)", tot <= F(6, 10 ** 7), f"{float(tot):.8e} display")
check("exact: <= 1/8 and < 1/2", tot <= F(1, 8) and tot < F(1, 2))
src = open(f"{R}/crates/bqs-native/src/lib.rs").read()
check("C1: dispatch (42,0x28) -> verify_input_320 from spent[idx].script", re.search(r"let s = &spent\[idx\]\.script;.*?\(42, 0x28\) => verify_input_320\(", src, re.S) is not None)
check("C1: verify_input_320 calls core", "verify_input_320_core(cfg, tx, spent, idx, None)" in src)
core = src[src.index("pub fn verify_input_320_core"):]; core = core[:core.index("\n}\n")]
check("C2: spk = &spent[idx].script in core", "let spk = &spent[idx].script;" in core)
iv, im, ip, iq = (core.index(s) for s in ("ctrl[0] != LEAF_VERSION_320", "CommitmentMismatch", "parse_leaf(leaf)", "pq::verify("))
check("C3: leaf-version and commitment check precede parse_leaf and pq::verify", iv < im < ip < iq)
check("C3: commitment compares path result with spk[2..]", "if cur[..] != spk[2..] { return Err(NativeError::CommitmentMismatch); }" in core)
for f in ("research/mathematics/A1-SECURITY-GAME-V0.1.md", "research/mathematics/SECURITY-DEFINITIONS-V0.7.md", "research/v0.2/BQS-SECURITY-OBJECTIVE-V0.2.md", "crates/bqs-native/src/lib.rs"):
    print("source", hashlib.sha256(open(f"{R}/{f}", "rb").read()).hexdigest(), f)
n = len(res); p = sum(res); print(f"CHECKS: {n} run, {p} passed, {n - p} failed"); sys.exit(0 if p == n else 1)
