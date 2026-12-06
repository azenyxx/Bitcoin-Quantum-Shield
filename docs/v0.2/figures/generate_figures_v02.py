#!/usr/bin/env python3
"""Reproducible SVG figures for the BQS V0.2 research report. Standard library only; deterministic output.
Data come only from frozen, manifest-covered artifacts:
  research/v0.2/cp2f/V7-OUTPUT.txt          (Mathematical Model V7 output)
  research/v0.2/cp2e/cp2e_eval_output.txt   (CP2E certified entropy and threshold output)
  research/v0.2/BQS-SECURITY-OBJECTIVE-V0.2.md (lifecycle profile definitions)
Run from anywhere:  python3 -B docs/v0.2/figures/generate_figures_v02.py
Logarithms shown are display values; acceptance decisions were made in exact rational arithmetic by V7 and CP2E."""
import re
from pathlib import Path
ROOT = Path(__file__).resolve().parents[3]; OUT = Path(__file__).resolve().parent
V7 = (ROOT / "research/v0.2/cp2f/V7-OUTPUT.txt").read_text(encoding="utf-8")
E = (ROOT / "research/v0.2/cp2e/cp2e_eval_output.txt").read_text(encoding="utf-8")
OBJ = (ROOT / "research/v0.2/BQS-SECURITY-OBJECTIVE-V0.2.md").read_text(encoding="utf-8")
COL = ["#1f4e79", "#c55a11", "#548235", "#7030a0", "#7f7f7f"]
def esc(s): return str(s).replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;")
class SVG:
    def __init__(s, w, h): s.w, s.h, s.el = w, h, []
    def text(s, x, y, t, size=11, anchor="start", weight="normal", fill="#222222", rotate=None, italic=False):
        tr = f' transform="rotate({rotate} {x:.1f} {y:.1f})"' if rotate is not None else ""
        st = ' font-style="italic"' if italic else ""
        s.el.append(f'<text x="{x:.1f}" y="{y:.1f}" font-size="{size}" text-anchor="{anchor}" font-weight="{weight}" fill="{fill}"{st}{tr}>{esc(t)}</text>')
    def line(s, x1, y1, x2, y2, stroke="#444444", width=1, dash=None):
        d = f' stroke-dasharray="{dash}"' if dash else ""
        s.el.append(f'<line x1="{x1:.1f}" y1="{y1:.1f}" x2="{x2:.1f}" y2="{y2:.1f}" stroke="{stroke}" stroke-width="{width}"{d}/>')
    def rect(s, x, y, w, h, fill="none", stroke="#444444", width=1, rx=0):
        s.el.append(f'<rect x="{x:.1f}" y="{y:.1f}" width="{w:.1f}" height="{h:.1f}" fill="{fill}" stroke="{stroke}" stroke-width="{width}" rx="{rx}"/>')
    def poly(s, pts, stroke, width=2):
        s.el.append(f'<polyline points="{" ".join(f"{x:.1f},{y:.1f}" for x, y in pts)}" fill="none" stroke="{stroke}" stroke-width="{width}"/>')
    def dot(s, x, y, fill, r=3.5): s.el.append(f'<circle cx="{x:.1f}" cy="{y:.1f}" r="{r}" fill="{fill}"/>')
    def arrow(s, x1, y1, x2, y2):
        s.line(x1, y1, x2, y2, "#555555", 1.4)
        import math
        a = math.atan2(y2 - y1, x2 - x1); L = 8
        p = [(x2, y2), (x2 - L * math.cos(a - 0.4), y2 - L * math.sin(a - 0.4)), (x2 - L * math.cos(a + 0.4), y2 - L * math.sin(a + 0.4))]
        s.el.append(f'<polygon points="{" ".join(f"{x:.1f},{y:.1f}" for x, y in p)}" fill="#555555"/>')
    def save(s, name):
        body = "\n".join(s.el)
        (OUT / name).write_text(f'<svg xmlns="http://www.w3.org/2000/svg" width="{s.w}" height="{s.h}" viewBox="0 0 {s.w} {s.h}" font-family="Helvetica, Arial, sans-serif">\n'
                                f'<rect width="100%" height="100%" fill="white"/>\n{body}\n</svg>\n', encoding="utf-8")
def axes(s, title, xl, yl, x0, x1, y0, y1, xt, yt, L=80, R=600, T=60, B=360):
    X = lambda v: L + (v - x0) / (x1 - x0) * (R - L); Y = lambda v: B - (v - y0) / (y1 - y0) * (B - T)
    s.text(L, 32, title, 15, weight="bold")
    s.line(L, B, R, B); s.line(L, T, L, B)
    for v in xt: s.line(X(v), B, X(v), B + 4); s.text(X(v), B + 18, f"{v}", 10, "middle"); s.line(X(v), T, X(v), B, "#eeeeee")
    for v in yt: s.line(L - 4, Y(v), L, Y(v)); s.text(L - 8, Y(v) + 4, f"{v}", 10, "end"); s.line(L, Y(v), R, Y(v), "#eeeeee")
    s.text((L + R) / 2, B + 38, xl, 11, "middle"); s.text(24, (T + B) / 2, yl, 11, "middle", rotate=-90)
    return X, Y
def wrap(t, n):
    out, cur = [], ""
    for wd in t.split(" "):
        if cur and len(cur) + 1 + len(wd) > n: out.append(cur); cur = wd
        else: cur = (cur + " " + wd).strip()
    return out + [cur]
def footer(s, lines, y0):
    k = 0
    for i, t in enumerate(lines):
        for part in wrap(t, int((s.w - 40) / 5.3)):
            s.text(20, y0 + 14 * k, part, 9.5, fill="#444444", italic=(i == 0)); k += 1
    s.h = max(s.h, int(y0 + 14 * k + 12))
# ---------------- Figure 1 ----------------
block = V7.split("== actual C=274943 ==")[1].split("== conservative")[0]
rows = {}
for m in re.finditer(r"^2\^(\d+)\s+(\d+)\s+2\^\d+\s+\|\s+(.*?)\s+\|\s+(True|False)", block, re.M):
    vals = m.group(3).split(); rows[(int(m.group(1)), int(m.group(2)))] = float(vals[-1])
assert len(rows) == 25 and all(re.search(r"\| True\s+\| True", l) for l in block.splitlines() if l.startswith("2^"))
s = SVG(860, 500)
X, Y = axes(s, "Figure 1. Integrated H320 success upper bound vs. number of designated roots", "log2 T (designated target roots)",
            "log2 Pr[Win] upper bound (display)", 0, 40, -64, 0, [0, 10, 20, 30, 40], [-60, -50, -40, -30, -20, -10, 0])
for i, d in enumerate([0, 8, 16, 32]):
    pts = [(X(t), Y(rows[(t, d)])) for t in (0, 10, 20, 30, 40)]; s.poly(pts, COL[i])
    for p in pts: s.dot(*p, COL[i])
    s.line(620, 110 + 20 * i, 645, 110 + 20 * i, COL[i], 2); s.text(652, 114 + 20 * i, f"tree depth d = {d} (L = T·2^{d})", 10.5)
for v, lab, c in ((-3, "commitment budget 1/8", "#a50021"), (-1, "acceptance 1/2", "#555555")):
    s.line(X(0), Y(v), X(40), Y(v), c, 1.3, "6,4"); s.text(X(40) + 4, Y(v) + 4, lab, 10, fill=c)
s.text(620, 210, "Curves for different d nearly coincide:", 10); s.text(620, 224, "the reference term ε_ref dominates.", 10)
s.text(620, 244, "Max (T = 2^40, d = 32): ≈ 2^-20.67", 10); s.text(620, 258, "≈ 5.976 × 10^-7 (C = 274,943).", 10)
s.text(620, 278, "Exact rational check: 50/50 scenarios", 10, weight="bold"); s.text(620, 292, "≤ 1/8 (both C variants).", 10, weight="bold")
footer(s, ["Model: Mathematical Model V7 (research/v0.2/cp2f), frozen output V7-OUTPUT.txt; integrated CP2F theorem; Q = 2^128 total queries, M = 2^320, Q′ = Q + 34, K = L.",
           "Assumptions: random-oracle SHA-512/SHA-256, A-SEED-IND (independent uniform seeds, one preassigned key per leaf), R1–R3, pre-disclosure, no oracle-dependent advice.",
           "Units: log2 of a probability upper bound (displayed); acceptance decided in exact rational arithmetic, not from these logarithms.",
           "Limitations: theoretical stress envelope (up to 2^72 leaves), not actual Bitcoin usage; not a physical attack-cost estimate; QSEC128-NOT-ESTABLISHED for full BQS."], 420)
s.save("fig1-integrated-h320-bound.svg")
# ---------------- Figure 2 ----------------
d32 = [(int(m.group(2)), int(m.group(3))) for m in re.finditer(r"^2\^(\d+), 32, 2\^(\d+) \| (\d+) \|", E, re.M)]
thr = re.search(r"\[\((\d+), (\d+), (\d+)\)\]", V7); d0 = [(0, int(thr.group(1))), (40, int(thr.group(2)))]
slb = int(re.search(r"s_lb=(\d+)", E).group(1)); assert len(d32) == 5 and d32[-1] == (72, int(thr.group(3)))
s = SVG(860, 500)
X, Y = axes(s, "Figure 2. Sufficient leaf min-entropy vs. forest size (commitment budget 1/8)", "log2 L (honest committed leaves)",
            "required −log2 Pred_avg (bits)", 0, 80, 240, 380, [0, 10, 20, 30, 40, 50, 60, 70, 80], [240, 260, 280, 300, 320, 340, 360, 380])
for i, (pts, lab) in enumerate(((d0, "single-level forests (d = 0, L = T)"), (d32, "depth-32 forests (L = T·2^32)"))):
    q = [(X(a), Y(b)) for a, b in pts]; s.poly(q, COL[i])
    for (a, b), p in zip(pts, q): s.dot(*p, COL[i]); s.text(p[0] + (5 if i or a == 0 else -6), p[1] + (-6 if i or a == 0 else 14), str(b), 9.5, "start" if i or a == 0 else "end", fill=COL[i])
    s.line(620, 80 + 20 * i, 645, 80 + 20 * i, COL[i], 2); s.text(652, 84 + 20 * i, lab, 10.5)
s.line(X(0), Y(slb), X(80), Y(slb), COL[2], 1.6, "6,4"); s.text(620, 124, f"certified bound (CP2E, model A): ≥ {slb}", 10.5, fill=COL[2])
s.line(X(0), Y(256), X(80), Y(256), "#a50021", 1.3, "2,3"); s.text(620, 144, "worst-case pointwise: exactly 256", 10.5, fill="#a50021")
s.text(620, 170, "Each point: smallest integer s with total", 10); s.text(620, 184, "bound ≤ 1/8 (exact rational search).", 10)
s.text(620, 204, "Pointwise min-entropy (256) cannot meet", 10); s.text(620, 218, "even one leaf (262); the averaged", 10); s.text(620, 232, "transfer (CP2E T2-avg) is required.", 10)
footer(s, ["Model: CP2C/CP2E sufficient-threshold search with all CP2F coupling terms (V7 threshold check; cp2e_eval_output.txt); Q = 2^128, M = 2^320.",
           "Assumptions: random-oracle SHA-512/SHA-256, R1–R4, pre-disclosure; the certified line additionally assumes A-SEED-IND (independent uniform 256-bit SK.seed and PK.seed per key).",
           "Units: bits of average conditional leaf min-entropy, −log2 Pred_avg. These are NOT quantum-security bits and NOT the 320-bit commitment width.",
           "Limitations: sufficient (not necessary) thresholds for one proof route; theoretical envelope, not actual network usage; production seed sources are not qualified."], 420)
s.save("fig2-leaf-entropy-thresholds.svg")
# ---------------- Figure 3 ----------------
m = re.search(r"actual C ([\d.]+); C=2\^20 \(Lemma K\) ([\d.]+); supervisor form C=2\^20 ([\d.]+)", E)
bars = [("Worst-case pointwise min-entropy of actual leaves (proof route unattainable)", 256.0, "#a50021"),
        ("Required for ≤ 1/8 at T = 2^40, d = 32, L = 2^72", float(d32[-1][1]), "#7f7f7f"),
        ("Fourth-moment bound, supervisor form 6(1+C²)³, C = 2^20", float(m.group(3)), COL[3]),
        ("Fourth-moment bound, Lemma K, conservative C ≤ 2^20", float(m.group(2)), COL[0]),
        (f"Fourth-moment bound, Lemma K, C = 274,943 (certified ≥ {slb})", float(m.group(1)), COL[2])]
s = SVG(860, 470); L0, R0 = 380, 760; X = lambda v: L0 + (v - 240) / (380 - 240) * (R0 - L0)
s.text(20, 32, "Figure 3. CP2E leaf min-entropy bounds vs. sufficient threshold", 15, weight="bold")
for i, (lab, v, c) in enumerate(bars):
    y = 70 + 46 * i; s.rect(X(240), y, X(v) - X(240), 26, fill=c, stroke=c); s.text(L0 - 8, y + 17, lab, 10, "end"); s.text(X(v) + 6, y + 17, f"{v:.2f}", 10.5, weight="bold")
for v in (240, 260, 280, 300, 320, 340, 360, 380): s.line(X(v), 300, X(v), 305); s.text(X(v), 318, str(v), 10, "middle")
s.line(X(240), 300, X(380), 300); s.text((L0 + R0) / 2, 340, "−log2 Pred_avg(leaf | R)  (bits; displayed to 2 decimals)", 11, "middle")
footer(s, ["Model: CP2E Lemma K (k-wise root collision) and Theorem E (fourth moment + Jensen); C = 274,943 key-generation oracle evaluations (static inventory, not instrumented).",
           "Assumptions: A-SEED-IND, random-oracle SHA-256/SHA-512, conditioning on all non-commitment oracle realizations R (conservative).",
           "Units: bits of average conditional min-entropy. NOT quantum-security bits; NOT related to physical attack cost. Integer certification by exact arithmetic.",
           "Limitations: a single 256-bit master seed is NOT qualified by this route (bound vacuous); no production entropy source exists; independent review pending."], 385)
s.save("fig3-certified-entropy-vs-threshold.svg")
# ---------------- Figure 4 ----------------
def short(t):
    if len(t) <= 58: return t
    return t.split(" (")[0] if " (" in t[:58] else t[:57].rsplit(" ", 1)[0] + "…"
prof = {mm.group(1): mm.group(2) for mm in re.finditer(r"^\s*\|\s*(A[1-4])\s*\|\s*(.*?)\s*\|", OBJ, re.M)}
rowsM = [("A1-R", "restricted canonical class under set A (pre-disclosure)", ["Conditional ≤ 6×10^-7", "50/50 ≤ 1/8 (exact)", "L2 harness tests only", "0", "CONDITIONAL"]),
         ("A1", "canonical, all entropy policies / topologies", ["Partial (A1-R class only)", "—", "L2 harness tests only", "0", "OPEN GAPS"])] + \
        [(k, short(prof.get(k, "lifecycle profile")), ["Not established", "—", "L2 harness tests only", "0", "NOT QUALIFIED"]) for k in ("A2", "A3", "A4")]
cols = ["Analytical bound", "Numerical (V7)", "Implementation", "Machine-checked", "Qualification"]
s = SVG(980, 430); s.text(20, 32, "Figure 4. Security lifecycle qualification matrix (V0.2)", 15, weight="bold")
x0, cw, rh, y0 = 330, 128, 44, 60
for j, c in enumerate(cols): s.rect(x0 + j * cw, y0, cw, 30, fill="#e8eef5"); s.text(x0 + j * cw + cw / 2, y0 + 19, c, 10.5, "middle", "bold")
fills = {"CONDITIONAL": "#e2f0d9", "OPEN GAPS": "#fff2cc", "NOT QUALIFIED": "#f4dcdc"}
for i, (k, desc, cells) in enumerate(rowsM):
    y = y0 + 30 + i * rh; s.rect(20, y, x0 - 20, rh, fill="#f7f7f7"); s.text(28, y + 18, k, 11.5, weight="bold"); s.text(28, y + 34, desc, 9)
    for j, cell in enumerate(cells):
        s.rect(x0 + j * cw, y, cw, rh, fill=fills.get(cell, "white")); s.text(x0 + j * cw + cw / 2, y + 26, cell, 9.8, "middle")
footer(s, ["Sources: CP3A conditional A1 theorem; CP2F integrated theorem; V7; FV-001-R1 preview. A1-R covers only G_A1 under the assumption set A (A-SEED-IND, K = L preassigned, no key/subtree reuse,",
           "seed-independent public data except root-derived data, no advice, random-oracle SHA-2, specification verifier). Profile descriptions are taken from BQS-SECURITY-OBJECTIVE-V0.2.md.",
           "Machine-checked BQS cryptographic proofs: 0. Implementation evidence is empirical (experimental L2 harness), not proof. Real Bitcoin consensus does not define witness v3.",
           "Full BQS objective: QSEC128-NOT-ESTABLISHED. No post-disclosure (A2–A4) qualification."], 370)
s.save("fig4-lifecycle-qualification-matrix.svg")
# ---------------- Figure 5 ----------------
s = SVG(980, 520); s.text(20, 32, "Figure 5. Formal Verification Architecture V0.2-R1 and Proof Context Digest binding", 15, weight="bold")
def box(x, y, w, h, t1, t2="", fill="#f7f7f7"):
    s.rect(x, y, w, h, fill=fill, rx=4); s.text(x + w / 2, y + (h / 2 if not t2 else h / 2 - 4), t1, 10.5, "middle", "bold")
    if t2: s.text(x + w / 2, y + h / 2 + 12, t2, 9, "middle")
box(20, 70, 230, 56, "Pinned V0.1 registries (SHA-256)", "27 obligations · 14 assumptions · 12 TCB", "#e8eef5")
box(20, 150, 230, 56, "Evidence (repository-confined)", "allowlisted types · digests · legacy = pinned only", "#e8eef5")
box(20, 230, 230, 56, "Operator trust policy", "outside repository · pinned · fail-closed", "#fff2cc")
box(330, 110, 250, 70, "fvmap_v02r1.py (strict JSON)", "schema · cycles · governance · no command execution", "#e2f0d9")
box(660, 60, 300, 44, "1. Proof Context Digest  pcd1:", "statement · assumptions · TCB · deps · gaps · evidence")
box(660, 116, 300, 44, "2. Review record  (context_digest)", "")
box(660, 172, 300, 44, "3. Review / promotion authorization", "bound to PCD (+ review SHA-256)")
box(660, 228, 300, 44, "4. Checker context digest  ccd1:", "PCD · checker · version · provenance · invocation · log")
box(660, 284, 300, 44, "5. Machine-check authorization", "bound to PCD + CCD; BQS frozen")
box(330, 300, 250, 56, "Verification Map V0.2-R1 preview", "canonical statuses · proposals not merged", "#e8eef5")
for y in (98, 178): s.arrow(250, y, 330, 145)
s.arrow(250, 258, 330, 160); s.arrow(580, 130, 660, 82); s.arrow(455, 180, 455, 300)
for y in (104, 160, 216, 272): s.arrow(810, y, 810, y + 12)
s.text(330, 400, "Machine-checked BQS proofs: 0.   Real-BQS authorizations: disabled.   Regression: FV-001 87/87, FV-001-R1 74/74.", 11, weight="bold")
footer(s, ["Model: research/formal-verification/v0.2-r1 (validator, PCD specification, policies). Arrows show data flow and binding layers; no layer binds a later layer (no circular digests).",
           "Assumptions: residual trust in the operator, execution environment, reviewer competence and checker soundness (not verified by the tool).",
           "Units: none (architecture). A digest identifies a context; it does not establish mathematical correctness. Validator acceptance does not constitute mathematical proof.",
           "Limitations: proposed CP2F/CP3A dispositions are not merged; canonical statuses unchanged."], 440)
s.save("fig5-fv-architecture-pcd.svg")
print("generated 5 figures")
