# H4: conditional bound analysis (CP2)

## Family F (formal)
A legacy bare scriptPubKey = Guard(2) ∘ CoSig(4) ∘ Pin(10) ∘ Table(n entries: 10-byte dummy DER push + 21-byte commitment push) ∘ R_1 … R_r.
Each round R_i selects t_i entries by the measured 7-op selection, opens a K-entry SHA-1 menu, gathers t_i+1 recovered keys, solves a 32-byte DER puzzle, and ends in CHECKMULTISIG(VERIFY) with t_i+1 keys.
ops(R_i) = 9t_i + 14 (+2 compressed-only) [EXPERIMENTALLY VERIFIED for t=8,9].

Assumptions:
- **F1** MAX_OPS_PER_SCRIPT = 201 counting executed CHECKMULTISIG keys (Core v32.1 interpreter.cpp:462, :1129)
- **F2** script ≤ 10,000 B, so 31n + 21K(r+1) + 200 ≤ 10,000
- **F3** stack ≤ 1,000, conservatively n ≤ 450
- **F4** A2 independence (HEURISTIC)
- **F5** the forger's best attack is joint Grover over tx'
- **F6** the owner searches stages sequentially and re-pins when a round's space is exhausted
- **F7** uniform m ∈ {12, 4}, K ∈ {16, 64, 256}, t_i ≤ 12, r ≤ 6. The grid is **not exhaustive**
- **F8** 160-bit commitments are not the binding attack (see the cap below)

## Additive/multiplicative lemma (MATHEMATICALLY DERIVED under F4)
Forger SEC = Σ_stages (log2 1/p − log2 m_i). Owner cost ≈ Σ_stages 2^(log2 1/p) candidate tests, inflated by 1/Π(1 − e^−ρ_i) where ρ_i = C(n_i, t_i)·m_i·K_i·p.
So QSEC grows only with the **number of independently dialled stages**. Raising the per-stage entropy raises the owner's cost by the same exponent.

## Computed envelope (`reference/python/family_bound.py`)
```
calibration PQB (t=8,9; n=109; mK=192,64): owner ~2^47.45 tests

[measured(s=9,c=14)] configs=2324
  QSEC>=64: min owner 2^47.0 tests (QSEC=64.85, ops=183, rounds=2, K=16, m=4, t=(7, 8), n=283)
  QSEC>=72: min owner 2^59.2 tests (QSEC=84.18, ops=193, rounds=3, K=16, m=12, t=(5, 5, 5), n=272)
  QSEC>=80: min owner 2^59.2 tests (QSEC=84.18, ops=193, rounds=3, K=16, m=12, t=(5, 5, 5), n=272)
  QSEC>=96: min owner 2^99.3 tests (QSEC=105.10, ops=198, rounds=4, K=16, m=12, t=(3, 3, 4, 4), n=261)
  QSEC>=112: min owner 2^147.5 tests (QSEC=126.02, ops=194, rounds=5, K=16, m=12, t=(2, 2, 2, 3, 3), n=251)
  QSEC>=128: min owner 2^161.8 tests (QSEC=129.99, ops=195, rounds=5, K=16, m=4, t=(2, 2, 2, 2, 3), n=251)
  owner<=2^47.5: max QSEC 64.85
  owner<=2^50: max QSEC 64.85
  owner<=2^55: max QSEC 64.85
  owner<=2^60: max QSEC 84.18

[no_key_roll(s=8,c=13)] configs=3732
  QSEC>=64: min owner 2^47.0 tests (QSEC=64.85, ops=166, rounds=2, K=16, m=4, t=(7, 8), n=283)
  QSEC>=72: min owner 2^48.1 tests (QSEC=84.18, ops=199, rounds=3, K=16, m=12, t=(6, 6, 6), n=272)
  QSEC>=80: min owner 2^48.1 tests (QSEC=84.18, ops=199, rounds=3, K=16, m=12, t=(6, 6, 6), n=272)
  QSEC>=96: min owner 2^87.4 tests (QSEC=105.10, ops=196, rounds=4, K=16, m=12, t=(4, 4, 4, 4), n=261)
  QSEC>=112: min owner 2^128.6 tests (QSEC=126.02, ops=201, rounds=5, K=16, m=12, t=(3, 3, 3, 3, 3), n=251)
  QSEC>=128: min owner 2^149.1 tests (QSEC=129.99, ops=195, rounds=5, K=16, m=4, t=(2, 2, 3, 3, 3), n=251)
  owner<=2^47.5: max QSEC 64.85
  owner<=2^50: max QSEC 84.18
  owner<=2^55: max QSEC 86.56
  owner<=2^60: max QSEC 86.56

[compact(s=4,c=8)] configs=48772
  QSEC>=64: min owner 2^47.0 tests (QSEC=64.85, ops=96, rounds=2, K=16, m=4, t=(7, 8), n=283)
  QSEC>=72: min owner 2^47.4 tests (QSEC=84.18, ops=124, rounds=3, K=16, m=12, t=(7, 7, 7), n=272)
  QSEC>=80: min owner 2^47.4 tests (QSEC=84.18, ops=124, rounds=3, K=16, m=12, t=(7, 7, 7), n=272)
  QSEC>=96: min owner 2^47.7 tests (QSEC=105.10, ops=160, rounds=4, K=16, m=12, t=(7, 7, 7, 7), n=261)
  QSEC>=112: min owner 2^48.0 tests (QSEC=126.02, ops=200, rounds=5, K=16, m=12, t=(7, 7, 7, 7, 8), n=251)
  QSEC>=128: min owner 2^50.8 tests (QSEC=129.99, ops=198, rounds=5, K=16, m=4, t=(6, 6, 7, 7, 7), n=251)
  owner<=2^47.5: max QSEC 86.56
  owner<=2^50: max QSEC 126.02
  owner<=2^55: max QSEC 129.99
  owner<=2^60: max QSEC 129.99

[hypothetical(s=2,c=6)] configs=98813
  QSEC>=64: min owner 2^47.0 tests (QSEC=64.85, ops=62, rounds=2, K=16, m=4, t=(7, 8), n=283)
  QSEC>=72: min owner 2^47.4 tests (QSEC=84.18, ops=76, rounds=3, K=16, m=12, t=(7, 7, 7), n=272)
  QSEC>=80: min owner 2^47.4 tests (QSEC=84.18, ops=76, rounds=3, K=16, m=12, t=(7, 7, 7), n=272)
  QSEC>=96: min owner 2^47.7 tests (QSEC=105.10, ops=96, rounds=4, K=16, m=12, t=(7, 7, 7, 7), n=261)
  QSEC>=112: min owner 2^48.0 tests (QSEC=126.02, ops=122, rounds=5, K=16, m=12, t=(7, 7, 8, 8, 8), n=251)
  QSEC>=128: min owner 2^48.0 tests (QSEC=129.99, ops=136, rounds=5, K=16, m=4, t=(8, 8, 8, 8, 8), n=251)
  owner<=2^47.5: max QSEC 86.56
  owner<=2^50: max QSEC 151.70
  owner<=2^55: max QSEC 151.70
  owner<=2^60: max QSEC 151.70
```

## Classification of 68.76
It is a **limit of the currently analysed parameter space**: three stages, the 20-byte verify-form predicate, m=2. That is upstream arithmetic for two-round configurations.
- It is **not** a proven limit of a formally specified family.
- It is **not** the QSEC limit of F. Within F, measured opcode costs allow three rounds (t=5,5,5, 193 ops) reaching **QSEC 84.18**, at an owner cost of ~2^59.2 tests (~2^12 × PQB).
- Under the measured costs, QSEC ≥ 128 is feasible in opcodes (5 rounds, 195 ops) but needs owner ≈ **2^161.8**. With owner ≤ 2^55, max QSEC = 64.85.

## Sensitivity (decisive finding)
Selection cost per entry (s) and round overhead (c) determine everything:
- s=8, c=13 (key-gather ROLL removed): QSEC 84.18 at owner 2^48.1.
- s=4, c=8: QSEC ≥ 128 at owner **2^50.8** (QSEC 129.99, 5 rounds, m=4).
- s=2, c=6: QSEC up to 151.7 at owner ≤ 2^50.

None of these reduced costs has been shown achievable [HEURISTIC targets]. Whether s can fall below 9 **while keeping one-witness selection binding and distinctness** is the open research question (H05).

## Commitment cap (must hold before any claim above ~77)
- HASH160 commitments: a multi-target Grover preimage costs ≈ 2^((160 − log2 n)/2) ≈ 2^76.6. Each preimage gives the forger ~6.5 SEC bits (upstream figure for one extra secret).
- For a SEC-168 design, attack ≈ min_k(2^(76.6 + log2 k) + 2^((168 − 6.5k)/2)) ≈ 2^78.5 at k≈2 [HEURISTIC].
- SHA-1 menu commitments have the same cap at smaller impact.
- **So any QSEC > ~77 design must use 256-bit commitments (H08)**, which shrinks n by about 12 B per entry. The envelope has not yet been recomputed for that (CP3).

## Scope of the negative result
Conditional on F1–F8 and the measured 9t+14 cost, QSEC ≥ 128 at practical owner cost (≤ 2^55) is **not attainable within F**.
This is not a universal impossibility result for Bitcoin Script. **The global 128-bit objective remains OPEN.**
