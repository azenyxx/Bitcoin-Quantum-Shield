# BQS V0.2 Mathematical Baseline (reconciliation)

**Classes:**
- AE = attack estimate
- HE = heuristic estimate
- CB = conditional bound
- RG = reduction-based guarantee
- MC = machine-checked proof (re-executed)
- EX = experimental implementation evidence

| Subject | Current result | Class | Status (verification map) |
|---|---|---|---|
| H320 construction | Trunc320(SHA-512(len‖tag‖data)); tagged leaf / branch / txctx; sorted branches; depth ≤ 32 (crates/bqs-native/src/lib.rs l.220–305) | EX (spec + tests) | — |
| CFHL fixed-target bound | p ≤ (q√(10k/M) + 1/√M)², with M = 2^320, k queries per round, q rounds, a fixed relation and an empty initial database | RG (cited; for the idealized fixed-target experiment only) | PO-H320-001 CITED-THEOREM |
| Hidden-input target transfer | not established | — | PO-H320-003 OPEN |
| Multi-target, dependent Merkle roots | not established | — | PO-H320-004/005 OPEN |
| Domain separation | prefix argument: ≤ 3·2^-128 per key (derived here) | CB candidate | PO-H320-006 CANDIDATE |
| SLH-DSA quantum EUF-CMA | not established. The isolated SM-UD term of HK22 Thm 3 reaches ½ at 2^119.415 (supervisor-verified); ITSR and DSPR are conjectured | RG limitation | PO-SIG-001..004 OPEN |
| 2024/910 | classical reduction, machine-checked by its authors; **not re-executed by BQS** | RG (classical, cited) | PO-SIG-005 CITED-THEOREM (not MC) |
| FORS covering | certified numerics: ≤ 2^-336.13063 at q = 2^16 and ≤ 2^-249.44242 at q = 2^64 | CB (numerics certified; model conditional) | PO-FORS-001 |
| Seed entropy | idealized search: s ≥ 258.697 + log2 T_c | HE | PO-KEY-001 OPEN |
| Leakage / lifecycle | policy only (A1→A2 transition is irreversible) | — | PO-LEAK-001 OPEN |
| BQSAM v2 binding | serialization injectivity (paper, F-95); txctx collision resistance assumed; no chain domain | CB candidate / OPEN | PO-BIND-001..003 |
| A1–A4 composition | A1 event lemma (qualitative); quantitative bounds open | — | PO-A1-001 CANDIDATE; others OPEN |
| Implementation | CP5 118, CP6 64, CP8A 24, CP8B 10, Shield 57 (CP8E) | EX | PO-IMPL-001/002 EMPIRICAL; PO-IMPL-003 BLOCKED |

## CFHL reconciliation
1. **CP8D-A-R3** (abstract only): constant UNKNOWN, F-117 OPEN.
2. **CP8E:** the supervisor verified CFHL Thm 5.7, Thm 5.17 and Example 5.18 (F-123), giving p ≤ (√10·q + 1)²/2^320 for k = 1, M = 2^320.
3. **V0.2-CP1:** the PDF text was read through the web reader (an extract of the first 100,000 of 163,548 characters; not hash-pinned). It confirms that:
   - k is the number of **queries per parallel round** and q the number of rounds (total Q = kq), not a number of targets;
   - the relation is **fixed in advance**;
   - the database starts empty, and **neither prior challenger queries nor oracle programming are covered**.

The fixed-target bound is therefore applicable **only** to the idealized fixed-target experiment, and the honest-commitment transfer remains **OPEN**. The two historical statements are consistent: the constant was unknown in R3 and is now known for the fixed-target case, and the transfer was open in both.

**No proof obligation is closed by this baseline.**
