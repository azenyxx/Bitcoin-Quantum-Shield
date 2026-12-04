# Joint security envelope (CP3, `reference/python/family_bound_v3.py`)
Grid: r = 1..6; t_k ∈ 2..10 (both orders); w_t, w_m ∈ {160, 256}; K ∈ {16, 64}; m ∈ {12, 4}; n maximised under 10,000 B (calibrated byte model); stack ≤ 1,000; ops ≤ 201 including CMS key increments.
Scenarios: measured (s=9, c=14) vs HYPOTHETICAL (s=8, c=13; s=4, c=8). Owner = v3 renewal expectation (tests). QSEC_eff per COMMITMENT-SECURITY-ANALYSIS.

## Findings
- **Measured costs** [model on EXPERIMENTALLY VERIFIED op costs; A2 HEURISTIC]:
  - No configuration improves effective QSEC beyond **64.85** within **100× baseline** owner work.
  - Effective QSEC ≥ 80 costs 2^67.2 (~10^6× PQB).
  - Effective QSEC ≥ 128: **no configuration** fits 201 ops.
- **s=8** (unreachable in L): ≥ 80 at 2^57.9 (~1,650×).
- **s=4** (HYPOTHETICAL):
  - 2× baseline gives effective QSEC **108.27** (r=4, t=8×4, 256/256, est. $5.2).
  - Effective QSEC ≥ 128 needs 2^107.1. The CP2 claim (2^50.8 at 128) is **superseded**: it used 160-bit commitments and no multi-target accounting.
- **Best practical measured point:** r=2, t=(8,8), n=268, m=4 gives QSEC 64.85 at 0.9× PQB owner work. That is +0.8 bits, with a script of ~9,994 B instead of 4,696.

## Raw output
```
X_CAL=-76 B; model PQB spk=4696 (4696) scriptSig=1424 (1424)
synthetic byte-model check (no menus/pin/cosig): A=3663 B=5156 C=5181
PQB baseline v3: E=2^47.198 tests (CP2 formula 2^47.65 w/ mixed mK approx; CP2 report 2^47.45) digests=2^40.78 P(attempt ok)=0.740 MC: mean 2^47.193 p50 2^46.88 p95 2^48.49 p99 2^49.03  $est=3.06
  old-vs-new t=(5, 5, 5) n=272 mK=192: CP2 2^59.20 vs v3 2^59.09
  old-vs-new t=(5, 5, 5) n=178 mK=192: CP2 2^68.44 vs v3 2^68.43
  old-vs-new t=(6, 6, 7, 7, 7) n=154 mK=64: CP2 2^65.11 vs v3 2^64.45

configs evaluated=36454

=== scenario measured (MEASURED s,c) ===
  Qeff>=64: Qeff=64.85 (nom 64.85) E=2^47.01 [0.9x PQB, $2.7 est] r=2 t=(8, 8) n=268 K=16 m=4 w=160/160 ops=192 spk=9994B ss~1355B wt~5756 p95=2^48.09 p99=2^48.50
  Qeff>=72: Qeff=79.20 (nom 84.18) E=2^65.84 [408166.9x PQB, $1247634.3 est] r=3 t=(4, 5, 5) n=257 K=16 m=12 w=160/160 ops=197 spk=10000B ss~1295B wt~5516 p95: n/a (restart prob too high for MC)
  Qeff>=80: Qeff=82.33 (nom 84.18) E=2^67.20 [1052425.9x PQB, $3216926.0 est] r=3 t=(5, 5, 5) n=188 K=16 m=12 w=256/160 ops=198 spk=9986B ss~1364B wt~5792 p95: n/a (restart prob too high for MC)
  Qeff>=96: Qeff=102.60 (nom 105.10) E=2^112.38 [41735703078084042752.0x PQB, $127572564182999695360.0 est] r=4 t=(3, 3, 3, 4) n=180 K=16 m=12 w=256/160 ops=195 spk=9983B ss~1304B wt~5552 p95: n/a (restart prob too high for MC)
  Qeff>=112: Qeff=123.02 (nom 126.02) E=2^160.00 [9039307118736103273088157241835520.0x PQB, $27630242275236781081335420615131136.0 est] r=5 t=(2, 2, 2, 2, 3) n=172 K=16 m=12 w=256/160 ops=193 spk=9981B ss~1244B wt~5312 p95: n/a (restart prob too high for MC)
  Qeff>=128: none
  envelope   1x baseline: max Qeff=64.85 (nom 64.85) E=2^47.01 [0.9x PQB, $2.7 est] r=2 t=(8, 8) n=268 K=16 m=4 w=160/160 ops=192 spk=9994B ss~1355B wt~5756
  envelope   2x baseline: max Qeff=64.85 (nom 64.85) E=2^47.01 [0.9x PQB, $2.7 est] r=2 t=(8, 8) n=268 K=16 m=4 w=160/160 ops=192 spk=9994B ss~1355B wt~5756
  envelope   5x baseline: max Qeff=64.85 (nom 64.85) E=2^47.01 [0.9x PQB, $2.7 est] r=2 t=(8, 8) n=268 K=16 m=4 w=160/160 ops=192 spk=9994B ss~1355B wt~5756
  envelope  10x baseline: max Qeff=64.85 (nom 64.85) E=2^47.01 [0.9x PQB, $2.7 est] r=2 t=(8, 8) n=268 K=16 m=4 w=160/160 ops=192 spk=9994B ss~1355B wt~5756
  envelope 100x baseline: max Qeff=64.85 (nom 64.85) E=2^47.01 [0.9x PQB, $2.7 est] r=2 t=(8, 8) n=268 K=16 m=4 w=160/160 ops=192 spk=9994B ss~1355B wt~5756
  Pareto (Qeff vs owner E), w=160: Q114.4@2^174.9; Q114.4@2^161.1; Q98.0@2^147.1; Q98.0@2^143.7; Q97.3@2^142.4; Q97.3@2^137.4; Q96.6@2^131.1; Q96.1@2^124.8; Q95.4@2^119.7; Q92.9@2^118.5; Q92.3@2^112.2; Q80.5@2^107.4; Q80.4@2^105.9; Q80.4@2^102.0
  Pareto (Qeff vs owner E), w=256: Q127.4@2^176.0; Q125.9@2^168.1; Q125.7@2^162.7; Q108.3@2^122.3; Q105.1@2^114.8; Q86.6@2^76.7; Q84.2@2^69.3; Q64.8@2^47.0; Q43.1@2^46.4

=== scenario hyp_s8 (HYPOTHETICAL s,c) ===
  Qeff>=64: Qeff=64.85 (nom 64.85) E=2^47.01 [0.9x PQB, $2.7 est] r=2 t=(8, 8) n=268 K=16 m=4 w=160/160 ops=174 spk=9994B ss~1355B wt~5756 p95=2^48.09 p99=2^48.50
  Qeff>=72: Qeff=79.09 (nom 84.18) E=2^55.81 [391.9x PQB, $1198.0 est] r=3 t=(5, 5, 6) n=256 K=16 m=12 w=160/160 ops=198 spk=9999B ss~1433B wt~6068 p95=2^57.40 p99=2^58.03
  Qeff>=80: Qeff=82.33 (nom 84.18) E=2^57.88 [1648.9x PQB, $5040.1 est] r=3 t=(5, 6, 6) n=187 K=16 m=12 w=256/160 ops=196 spk=9971B ss~1502B wt~6344 p95: n/a (restart prob too high for MC)
  Qeff>=96: Qeff=102.60 (nom 105.10) E=2^98.12 [2130894792782366.2x PQB, $6513457128321313.0 est] r=4 t=(2, 3, 5, 6) n=179 K=16 m=12 w=256/160 ops=201 spk=9982B ss~1511B wt~6380 p95: n/a (restart prob too high for MC)
  Qeff>=112: Qeff=123.02 (nom 126.02) E=2^143.74 [115333149893793705214120820736.0x PQB, $352536188014517772761222348800.0 est] r=5 t=(2, 2, 2, 4, 4) n=171 K=16 m=12 w=256/160 ops=201 spk=9981B ss~1451B wt~6140 p95: n/a (restart prob too high for MC)
  Qeff>=128: none
  envelope   1x baseline: max Qeff=64.85 (nom 64.85) E=2^47.01 [0.9x PQB, $2.7 est] r=2 t=(8, 8) n=268 K=16 m=4 w=160/160 ops=174 spk=9994B ss~1355B wt~5756
  envelope   2x baseline: max Qeff=64.85 (nom 64.85) E=2^47.01 [0.9x PQB, $2.7 est] r=2 t=(8, 8) n=268 K=16 m=4 w=160/160 ops=174 spk=9994B ss~1355B wt~5756
  envelope   5x baseline: max Qeff=64.85 (nom 64.85) E=2^47.01 [0.9x PQB, $2.7 est] r=2 t=(8, 8) n=268 K=16 m=4 w=160/160 ops=174 spk=9994B ss~1355B wt~5756
  envelope  10x baseline: max Qeff=64.85 (nom 64.85) E=2^47.01 [0.9x PQB, $2.7 est] r=2 t=(8, 8) n=268 K=16 m=4 w=160/160 ops=174 spk=9994B ss~1355B wt~5756
  envelope 100x baseline: max Qeff=64.85 (nom 64.85) E=2^47.01 [0.9x PQB, $2.7 est] r=2 t=(8, 8) n=268 K=16 m=4 w=160/160 ops=174 spk=9994B ss~1355B wt~5756
  Pareto (Qeff vs owner E), w=160: Q118.4@2^182.8; Q118.4@2^169.1; Q117.8@2^162.9; Q114.4@2^161.1; Q113.8@2^155.0; Q113.3@2^148.8; Q98.0@2^147.1; Q98.0@2^143.7; Q97.3@2^142.4; Q97.3@2^137.4; Q96.6@2^131.1; Q96.1@2^124.8; Q95.5@2^118.6; Q95.0@2^112.8
  Pareto (Qeff vs owner E), w=256: Q127.4@2^176.0; Q127.3@2^170.6; Q127.3@2^165.5; Q127.3@2^165.1; Q125.7@2^151.7; Q125.7@2^147.2; Q108.3@2^112.0; Q105.1@2^101.1; Q86.6@2^65.8; Q84.2@2^60.2; Q64.8@2^47.0; Q43.1@2^46.4

=== scenario hyp_s4 (HYPOTHETICAL s,c) ===
  Qeff>=64: Qeff=64.85 (nom 64.85) E=2^47.01 [0.9x PQB, $2.7 est] r=2 t=(8, 8) n=268 K=16 m=4 w=160/160 ops=100 spk=9994B ss~1355B wt~5756 p95=2^48.09 p99=2^48.50
  Qeff>=72: Qeff=78.86 (nom 84.18) E=2^47.43 [1.2x PQB, $3.6 est] r=3 t=(7, 7, 8) n=253 K=16 m=12 w=160/160 ops=149 spk=9996B ss~1847B wt~7724 p95=2^48.39 p99=2^48.75
  Qeff>=80: Qeff=82.33 (nom 84.18) E=2^47.43 [1.2x PQB, $3.6 est] r=3 t=(8, 8, 8) n=185 K=16 m=12 w=256/160 ops=144 spk=9989B ss~1985B wt~8276 p95=2^48.39 p99=2^48.75
  Qeff>=96: Qeff=102.60 (nom 105.10) E=2^47.75 [1.5x PQB, $4.5 est] r=4 t=(8, 8, 9, 9) n=173 K=16 m=12 w=256/160 ops=200 spk=9993B ss~2753B wt~11348 p95=2^48.63 p99=2^48.97
  Qeff>=112: Qeff=123.02 (nom 126.02) E=2^63.84 [102404.8x PQB, $313018.4 est] r=5 t=(4, 6, 7, 7, 7) n=165 K=16 m=12 w=256/160 ops=201 spk=9979B ss~2624B wt~10832 p95: n/a (restart prob too high for MC)
  Qeff>=128: Qeff=129.01 (nom 146.94) E=2^107.10 [1076614634728292096.0x PQB, $3290863204874443264.0 est] r=6 t=(3, 3, 4, 5, 7, 7) n=157 K=16 m=12 w=256/160 ops=201 spk=9975B ss~2564B wt~10592 p95: n/a (restart prob too high for MC)
  envelope   1x baseline: max Qeff=64.85 (nom 64.85) E=2^47.01 [0.9x PQB, $2.7 est] r=2 t=(8, 8) n=268 K=16 m=4 w=160/160 ops=100 spk=9994B ss~1355B wt~5756
  envelope   2x baseline: max Qeff=108.27 (nom 108.27) E=2^47.97 [1.7x PQB, $5.2 est] r=4 t=(8, 8, 8, 8) n=152 K=16 m=4 w=256/256 ops=200 spk=9978B ss~2615B wt~10796
  envelope   5x baseline: max Qeff=108.27 (nom 108.27) E=2^47.97 [1.7x PQB, $5.2 est] r=4 t=(8, 8, 8, 8) n=152 K=16 m=4 w=256/256 ops=200 spk=9978B ss~2615B wt~10796
  envelope  10x baseline: max Qeff=108.27 (nom 108.27) E=2^47.97 [1.7x PQB, $5.2 est] r=4 t=(8, 8, 8, 8) n=152 K=16 m=4 w=256/256 ops=200 spk=9978B ss~2615B wt~10796
  envelope 100x baseline: max Qeff=108.27 (nom 108.27) E=2^47.97 [1.7x PQB, $5.2 est] r=4 t=(8, 8, 8, 8) n=152 K=16 m=4 w=256/256 ops=200 spk=9978B ss~2615B wt~10796
  Pareto (Qeff vs owner E), w=160: Q139.0@2^194.9; Q138.4@2^188.8; Q137.9@2^182.7; Q137.4@2^176.7; Q137.0@2^170.6; Q136.6@2^164.7; Q136.2@2^158.6; Q135.8@2^153.1; Q135.4@2^147.7; Q134.9@2^143.3; Q134.4@2^141.4; Q130.7@2^137.9; Q130.3@2^132.4; Q129.8@2^127.1
  Pareto (Qeff vs owner E), w=256: Q139.0@2^204.1; Q138.4@2^198.7; Q137.9@2^193.6; Q137.4@2^188.3; Q137.0@2^183.0; Q136.6@2^177.9; Q136.2@2^172.7; Q135.8@2^167.8; Q135.4@2^163.3; Q135.0@2^158.5; Q134.6@2^154.0; Q134.6@2^153.7; Q134.4@2^149.2; Q134.1@2^144.5

setup work (all configs): n*r SHA-256 + (r+1)*K EC mults  <= 2^13 operations (negligible) [MATHEMATICALLY DERIVED]
```
