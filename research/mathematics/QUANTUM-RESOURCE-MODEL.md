# Quantum resource model v0.1 (QRES; symbolic; never substitutes for QSEC)

## Oracle for C0 (one Grover iteration = compute predicate, phase flip, uncompute ⇒ ≈ 2× forward cost)
The forger varies only outputs and nLockTime, which sit at the **end** of each legacy sighash preimage. The ~4.7 kB prefix (version, inputs incl. scriptCode) is constant, so its SHA-256 midstate is classical and hard-wired [MATHEMATICALLY DERIVED from the BIP-143-predecessor legacy serialisation].

Per stage j (3 stages):
1. **c_t** SHA-256 compressions for the variable tail, plus 1 for the outer SHA256d.
2. ECDSA recovery P = A_j + u·G with u = −r^−1·z mod n: one modular multiplication plus one fixed-base scalar mult.
3. Encode P (parity bit, coordinates), then SHA-256 of 33 or 65 bytes: 1–2 compressions.
4. DER predicate: O(1) byte comparisons.
5. m forms: evaluate SHA-256 over the m_j encodings (±y share x), then OR them.

Forward T-count ≈ Σ_j [ (c_t + 1)·G_SHA + G_EC + m_j·1.5·G_SHA + G_mod ]. QRES_T(C0) ≈ (π/4)·2^64.05 · 2 · forward_T.

## Symbols and status
| Symbol | Meaning | Status |
|---|---|---|
| G_SHA, D_SHA | T-count/depth per reversible SHA-256 compression | UNVERIFIED: literature (Amy et al. 2016) to be pinned in CP3 |
| G_EC, D_EC, Q_EC | fixed-base 256-bit EC scalar mult, T-count/depth/qubits | UNVERIFIED: anchor Roetteler et al. 2017 (Shor ECDLP-256 ≈ 1.26·10^11 Toffoli, ≈ 2,330 logical qubits for a *double* scalar mult) ⇒ G_EC ≈ 2^35–2^36 Toffoli |
| c_t | tail compressions (outputs + locktime + hashtype) | MATHEMATICALLY DERIVED ≈ 2–3 for 1 output |
| m_j | 6, 12, 4 | EXPERIMENTALLY VERIFIED |

## MAXDEPTH accounting (symbolic)
Let d be the oracle depth and g the oracle gates.
- If sqrt(2^SEC)·d > MAXDEPTH, then k = 2^SEC·d²/MAXDEPTH² machines are needed, and total gates ≈ 2^SEC·d·g/MAXDEPTH.
- Compare NIST Cat 1: 2^170/MAXDEPTH. C0 exceeds the Cat 1 gate cost iff log2 d + log2 g > 170 − 128.1 = 41.9.
- With G_EC-dominated g ≈ 2^37–2^38 and d ≥ 2^20 (both HEURISTIC), C0 would plausibly exceed the Cat 1 gate cost by roughly 2^15–2^20.
- H1a (SEC 137.5) adds 2^9.4 on top.

**This is circuit-cost comparison, not QSEC. It does not establish ≥ 128-bit query security, and it is not claimed.**

## Unknowns carried to CP3
Pinned G_SHA/G_EC values; qubit count of the 3-stage oracle including the m-form OR; QRAM-free assumption (no QRAM needed: the oracle is pure computation); error-correction overhead.
