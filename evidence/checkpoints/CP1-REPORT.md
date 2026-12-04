# BQS-001 / CP1 — CHECKPOINT REPORT

**STATUS: PARTIAL.** Every CP1 acceptance criterion is met except one: Bitcoin-Core-backed reproduction of the lock/spend fixtures. No bitcoind or docker was available, so the regtest/interop/end-to-end suites were skipped. One upstream unit test also errors during temp-directory teardown, and its root cause was not investigated.

## 1. Resource consumption
- Resource %: not directly measurable in this sandbox. Conservative bounds applied: 2 vCPU / 7.8 GiB container, one foreground job at a time, no background processes.
- Wall time: ~14 min (upstream suite 588 s of that). Tool calls: 7 of 8. Subagents: 0. External expenditure: $0 (PyPI and GitHub only, no paid APIs, no cloud GPUs).
- Mainnet/real BTC: none.

## 2. Environment
Ubuntu 24.04.5, Linux 6.18 x86_64, 2 vCPU, 7.8 GiB RAM; Python 3.13.18, numpy 2.5.3, scipy 1.18.1, pytest 9.1.1 (system); Rust/Cargo 1.97.0; Node 22; Go.
Missing: Bitcoin Core (bitcoind/bitcoin-cli), docker daemon, NVIDIA GPU/CUDA, macOS ARM64 host. pqb was installed only into `BQS/.venv` (no system-wide installs).

## 3. Upstream baseline
fireblocks-labs/pqb @ `e99da3d2ed5d7e248bfdadb6f935ca837214572d`, MIT, unmodified (clean tree). Whitepaper sha256 `986cc43d…4170399`.
Reproduced: p = 2^-45.4259 (exact count), SEC 128.108 / Grover 64.054 (arithmetic), lock 4,696 B, spend 1,508 vB, 180 static counted ops (+2 CHECKMULTISIG).
Not reproduced: GPU cost and hours, Core consensus acceptance, m = 6/12/4 multiplicities, A2 independence. See research/baseline/BASELINE.md.

## 4. Mathematical findings
Security is a product over 3 independently dialled stages, each ~45.4 bits minus log2(m). Grover halves it. Limiting mechanisms: the fixed DER-puzzle entropy, the 201-op legacy budget (measured 180 static), and m ≥ 2.
Unverified assumptions: A2 random-oracle independence, completeness of the forger-dial argument, the 2^-40 commitment-DER bound, no reliance on collision resistance, and that "Grover query" is the right cost metric.

## 5. Candidate evaluation
See research/candidates/CANDIDATE-MATRIX.md. Summary: H1a ≤ 68.76 Grover (feasible, small gain). H1b reaches ~128 on paper but is consensus-invalid (opcode limit). H1c has no asymmetry. H1d fails per-UTXO. H2a/H2b need a soft fork. H3a is open but still op-bound. H3b (P2TR) gives zero security against Shor via the key path. H3c needs covenants.
H4: ≥128 Grover bits is infeasible under the stated assumptions for the known no-fork mechanism. This is not a universal theorem.

## 6. Test results
481 run / 447 passed / 0 failed / 1 error (test_cloud teardown OSError, ENOTEMPTY on temp dir) / 33 skipped (docker, GPU env, slow flag, Electrum). All executed tests are unit/fixture level. No full-strength or reduced-difficulty grind was executed.

## 7. Artifacts
See CP1-MANIFEST.sha256. The BQS git repository was initialised with nothing committed (no commit authorisation). third_party/pqb is excluded via .gitignore and pinned by commit.

## 8. Risks and limitations
- Fixture consensus validity is unverified locally.
- Feasibility conclusion depends on the Grover-query metric and on the absence of a better per-stage primitive.
- The 90-ops-per-round figure is an upstream estimate; the measured total supports it but was not broken down per stage.
- Upstream prebuilt binaries are untrusted and were not audited.
- Multi-target pricing with 256-bit commitments is unresolved.

## 9. Recommended CP2 scope
(a) Install Bitcoin Core locally (regtest, no broadcast) and verify fixtures + m multiplicities. (b) Per-stage opcode accounting from the real script. (c) Formalise the H4 bound (opcode-cost lemma) and a depth-bounded quantum cost model for C0/H1a. (d) Evaluate H3a codeseparator selection. (e) Write a separate soft-fork-track note (BIP-360) as out-of-scope context. No implementation.

## 10. Owner decision required
Recommended: **CONDITIONAL GO.** Condition: the Owner chooses the metric. Option (i) is 128 Grover-query bits: CP1 indicates this is infeasible without a fork, so CP2 becomes a bound-proof plus best-achievable (~68.8) design. Option (ii) is a depth- or circuit-cost metric, under which PQB-family security must be re-priced.
