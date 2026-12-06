# CP2B-R1 Review Addendum v1 (CP2C)

The CP2B-R1 artifacts are unchanged; this addendum corrects them.

- **F-V02-011.** The statement that independence of the world-0 state from U holds "iff K is determined by r" is **withdrawn**. "K is a function of r" is a **sufficient** condition. A weaker sufficient condition also suffices: K conditionally independent of the identities U given r, since then Π_K = Π. No necessary condition is claimed.
- **F-V02-012.** The strict counterexample inequality 1 − 1/(2M) > ½ holds for **M > 1**, not M ≥ 1. At M = 1 the two are equal (½ = ½). Verified by exact enumeration (cp2c_eval.py).
- **F-V02-013.** CP2B-R1 regression case 7 used a hardcoded `True`. It is **replaced** by a computed check: for T = 1 distributions, exact Q = 0 enumeration gives Π_K = Π = optimal recovery, and (1+2Q)²Π_K = (1+2Q)²Pred at Q ∈ {0, 1, 5, 2^128}. PASS.
- **F-V02-014.** For **iid uniform** hidden inputs over a support of size N (N in this addendum only), Π_K = E[|U|]/N ≤ T/N. Checked by exact enumeration at (N, T) = (3,2), (4,2), (4,3). By symmetry, Pr[u ∈ U | K] = |K|/N for every u. This is **not** extended to non-uniform BQS key distributions.
