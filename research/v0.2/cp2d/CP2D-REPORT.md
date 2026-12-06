# BQS-V0.2-CP2D-001 — Report

**Overall: PASS (candidate pending independent review). QSEC128-NOT-ESTABLISHED (unchanged).**

**G1.** Base ae4c24a verified. CP2C delta sha256 7efe2e9d…77a0 matches. CP1, CP2A, CP2B, CP2B-R1 and CP2C manifests OK. All earlier artifacts are byte-identical.

**G2 inventory.** Prefixes verified mechanically from source: leaf 128 bits, branch 144 bits, txctx 136 bits. They are pairwise disjoint. Every SLH-DSA-SHA2-256s keygen SHA-512 message (H, T_l) begins with the 32-byte PK.seed, while F and PRF use SHA-256 (pinned slh-dsa 0.1.0). FIPS 205 was not re-fetched; the earlier supervisor verification is relied on.

## Verdicts
| Item | Verdict |
|---|---|
| BQS leaf/branch domain separation | **Established**: exact decomposition (DS1) into independent H_L, H_B, 192-bit tails g, and the remainder h_O |
| Full-width SHA-512 quantum simulation | **Established**: exact simulation with Q+1 queries (one dummy classical query), including superposition across domain boundaries and full 512-bit outputs (DS2) |
| SLH-DSA keygen interaction | **Bounded**: one per-key event covers all keygen calls; Pr ≤ 2^-128 + 2^-144 (+2^-136 txctx, conservative) under A-PKSEED. Signing-time SHA-512 (H_msg, MGF1, PRF_msg) is outside A1 and noted for A2+ |
| PO-H320-006 | **Resolved within the random-oracle idealization** (candidate). Status not promoted |
| CP2C applicability | **Transfer established** (candidate): Pr[Win_REAL] ≤ Bound_CP2C(Q+34) + K·(2^-128 + 2^-136 + 2^-144). Still subject to CP2C restrictions R1–R3 and T2-DUP |
| Remaining entropy obligation | **T1-ENT**: leaf predictability conditional on (r₀, SHA-256, SHA-512 outside the commitment domains, tails, h*). Deferred; no value assumed |

**G7 numbers.** The domain term is ≤ 2^-55.99 at 2^72 keys. The sufficient thresholds are unchanged (260/262; 300/302; 332/334 at T = 2^40, d = 32). The script exits nonzero on failure.

**G8.** F-V02-015 to F-V02-020 are recorded in CP2D-CP2C-TRANSFER.md.

**G9.** No BQS security claim and no status promotion.

## Remaining obligations
- Independent review.
- T1-ENT.
- T2-DUP.
- Signing-time domain separation (A2+).
- Hash-pinned FIPS 205 and CFHL.
- F-126 keygen units.
- Real-world SHA-512 versus random-oracle idealization (not addressed).

## Resources
- Percentage consumption is unavailable.
- About 133 s of commands.
- 3 shell calls + 1 delivery = 4 of 8. $0 spend.

## Interpretation calls
1. Messages are the random-oracle domain; padding and compression are internal.
2. K counts distinct keys; in a one-key-per-leaf design K = L.
3. r includes full non-commitment functions. This is conservative for T1-ENT.
