"""BQS CP1: PQB forger-cost model (whitepaper eq. sec) recomputed, plus 128-bit Grover feasibility sweep.
Model: SEC = sum_i (log2(1/p) - log2 m_i); Grover = SEC/2 (idealised oracle-query count)."""
import math, sys
sys.path.insert(0, __file__.rsplit('/', 1)[0]); from der_probability import p_der
P = -math.log2(float(p_der()[0]))
def sec(ms): return sum(P - math.log2(m) for m in ms)
print(f"log2(1/p)={P:.4f}")
s = sec([6, 12, 4]); print(f"PQB cfg m=(6,12,4): SEC={s:.3f} Grover={s/2:.3f}")
print("upstream-stated per-stage max with recoverable-key DER p=2^-46.011 and m>=2 minimum: 46.840-1 per stage (whitepaper figure, not re-derived)")
per = 46.840 - 1
for g in (64, 80, 96, 112, 128):
    k = math.ceil(2 * g / per); print(f"Grover>={g}: SEC>={2*g} -> stages>={k} (at best-case {per:.2f} SEC/stage)")
# opcode budget: legacy MAX_OPS_PER_SCRIPT=201; upstream ~90 counted ops/round, co-sig 4 ops
for rounds in range(2, 7):
    print(f"pin+{rounds} rounds: stages={rounds+1} SEC<={(rounds+1)*per:.1f} Grover<={(rounds+1)*per/2:.1f} est_ops~{4+rounds*90+20} (limit 201)")
# HORS commitment ceiling: 160-bit HASH160, multi-target over n=109 entries
print(f"HASH160 commitment Grover preimage ceiling ~{(160-math.log2(109))/2:.1f} bits (multi-target, n=109); 256-bit commitment -> ~{(256-math.log2(109))/2:.1f}")
