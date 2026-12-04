# PQ Alternative Comparison (Candidate C)

Labels: **[S]** standard text read this checkpoint; **[SV]** supervisor-verified; **[I]** frozen implementation source; **[M]** BQS measurement; **[G]** general knowledge, not verified this checkpoint.

| | SLH-DSA-SHA2-256s (current) | SLH-DSA-SHAKE-256s | ML-DSA-87 | SP 800-230 |
|---|---|---|---|---|
| Status | FIPS 205 final [SV] | FIPS 205 final [SV] | FIPS 204 final, 13 Aug 2024 [S] | not accessed |
| Assumptions | hash properties: PRF, ITSR (conj.), DSPR (conj.), TCR, UD [partial HK22] | same, with SHAKE256 for all functions | Module-LWE / Module-SIS / SelfTargetMSIS [G] | — |
| pk / sig | 64 B [S: 2n] / 29,792 B [I, M; S: Alg. 20] | 64 B / 29,792 B (same parameters) [I] | 2,592 B / 4,627 B [G — **not read**; the FIPS 204 landing page lacks sizes] | — |
| Proof scope | HK22 Thm 3 (quantum adversary, classical signing queries; conjectured terms); 2024/910 classical machine-checked | same structure; no SHA-256 MD surface (2022/1061 residual removed) | QROM proofs exist, non-tight [G]; security rests on lattice-cryptanalysis estimates | — |
| QSEC-50 (query metric) | reduction term reaches ½ at 2^119.4 → NOT ESTABLISHED | same 2^119.4 → NOT ESTABLISHED | the query-model metric does not capture lattice attacks (not search-bounded) → **NOT EXPRESSIBLE** under the F-107 metric without a new model | — |
| Multi-user | no MU theorem in the retrieved sources; keyed/tweaked domains | same | no MU result reviewed | — |
| Repeated signing | stateless; FORS few-time (certified covering bound) | same | no per-key limit [G] | 2^24 limit (spec claim, not read) |
| Owner compute | **[M]** keygen 37.9 ms, sign 594.7 ms, verify 0.666 ms (median) | literature: SHAKE generally slower than SHA-2 on CPUs [G]; not measured | literature: far faster signing [G]; not measured | — |
| Bitcoin integration | in place (v3 witness, ≤ 33,000 B) | same witness; dependency change only (the pinned crate already contains Shake256s [I]) | witness about 7.3 kB; new verifier dependency | — |
| Gaps | ITSR/DSPR, quantum lifting, SHA-256 F/PRF (OPEN) | ITSR/DSPR, quantum lifting | metric incompatibility; sizes not read | everything |

**Category 5 (NIST) is not QSEC-50.** Literature figures are not BQS benchmarks.
