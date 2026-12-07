# BQS V0.2 — CP5–CP8.5 native integration and evidence

**Cyberdyne Systems · December 2026 · Research-only · Limited engineering freeze**

This consolidated report accompanies the additive public CP8 update. The complete research corpus is maintained separately for scientific review and the future Whitepaper. This update retains the original R2 presentation and historical text. It is not a production release or a claim of full Level 4 qualification.

## 1. Scope and provenance

- Public base commit: `dc4e9f6ce09704487c4b0ff9db1ed07785a952e5` (CP4-R2).
- Cumulative internal source SHA-256: `7d9cba217e9bdd701fb9d290db65a64839ca2d3526f1ef787c72100cda85ce4f`; 1,325 regular files, 1,324 manifest entries verified during publication preparation.
- Separate A1-R review packet: `55df0844978ce4e94ac4a07944e2b63c1b8a32f2afd08d358f116d28133cdda6`; 49/49 verified. Its 48 source/evidence files shared with the cumulative archive are byte-identical. The remaining two files are its independent review instructions and manifest, retained in the separate internal packet. The cumulative archive itself is unmodified and retains its original PARTIAL classification.
- Public provenance index: [publication-provenance.json](../../../evidence/v0.2/cp8/publication-provenance.json). Copied source, tests and selected evidence retain original bytes. `research/` paths from the internal archive are mapped to the public `analysis/` layout. Existing `Cargo.lock`, CP8B patch, crypto sources, historical data, charts and manifests are not rewritten. Only `crates/bqs-shield/src/lib.rs` is superseded by the accepted CP7 one-line module declaration; the old version remains in Git history.
- MIT applies to BQS-authored material only. Bitcoin Core and other third-party material retain their original licenses and notices; see [third-party notices](../../THIRD_PARTY_NOTICES.md). No upstream endorsement is claimed.

## 2. Recorded CP5–CP7 results

| Evidence | Recorded outcome | Scope |
|---|---|---|
| CP5 Rust reference evidence validator | 9/9 | Historical standalone regression, not crypto proof |
| CP5 C++ evidence-state reference | 18/18 | Synthetic evidence graph and policy |
| CP5 numerical C++ implementation | 10/10 assertions, 50/50 grid rows, 107/107 predicates | Conservative rational reproduction of frozen V7 |
| CP6 C++ context reference | 17/17 | Synthetic context encoding; ASan/UBSan recorded, leak detection disabled |
| CP6 native qualification | PARTIAL | Historical attribution; dynamic cross-language/refinement claims open |
| CP7 standalone lifecycle metadata | 15/15 | Synthetic logs, standalone |
| CP7 integrated workspace | 82/82 | 57 historical Shield tests + 15 carried-forward and 10 new lifecycle checks |
| CP7 locked release build | PASS (recorded) | Not an operational lifecycle/key manager; release binaries not runtime-tested at CP7 |

Source locations: [CP5 C++ reference](../../../analysis/v0.2/cp5/cpp-implementation-001/), [CP5 numerical](../../../analysis/v0.2/cp5/cpp-numerical-qualification-001/), [CP6 C++ context](../../../analysis/v0.2/cp6/cpp-implementation-001/), [CP7 standalone](../../../analysis/v0.2/cp7/rust-key-lifecycle-001/rust/), [integrated Rust module](../../../crates/bqs-shield/src/lifecycle_metadata.rs). The CP5 Astra reference revisions are preserved as distinct historical sources; do not substitute them for the qualified C++ numeric implementation.

## 3. CP8 build and execution history

| Checkpoint | Observed evidence | Limit |
|---|---|---|
| CP8.1 | Patched C++ compilation (293/293 build steps), link failed because the Rust archive was absent from the link line | No node binary in that attempt |
| CP8.2 | Separate CMake linkage amendment, original ELF executable produced | No runtime then |
| CP8.3 | Isolated ordinary regtest: 110 blocks, restart, invalidate/reconsider, clean shutdown | BQS counters zero; session 1 invalid, session 2 guard refusal |
| CP8.4 | Actual BQS block-level path; six mixed-profile synthetic funding outputs, valid S1, rejected negatives, restart and controlled branch replacement | Generic node error; no standard relay |
| CP8.5 | Separate diagnostic-only build with two added logging lines, matched detail codes, repeated bounded lifecycle | Empirical equivalence only; full Level 4 remains open |

Pinned recorded upstream revision: `f0de87f040621468b956f01f526a43a010310501` (v32.1, tag signature not verified). Frozen artifact identities (not bundled binaries) are in [artifact-identities.json](../../../evidence/v0.2/cp8/artifact-identities.json). Original `bitcoind` SHA-256 `ca578875754707e2fa425ee52b97e497d9e0319ad5415c3ed74d383d1c708aca`, 20,473,656 bytes. Diagnostic `bitcoind-diag` SHA-256 `463d615850a0a6fdaefed90eb9f35dd63bc46873ca210c47f5af23997578fd8f`, 20,478,080 bytes; separate research build. No independent binary reproducibility is asserted.

The original [CP8B patch](../../../scripts/l4/bitcoin-core-v32.1-bqs-cp8b.patch), [CMake linkage amendment](../../../analysis/v0.2/cp8/native-linkage-finalization-001/patch/bitcoin-core-v32.1-bqs-cp8-cmake-linkage.patch) and [diagnostic logging patch](../../../analysis/v0.2/cp8/diagnostic-qualification-001/patch/bitcoin-core-v32.1-bqs-cp8-diagnostic.patch) are distinct. The logging patch leaves source validation predicates unchanged; timing/resource effects are not formally excluded. Build records and identity logs establish recorded provenance, not an independently reproduced build. libevent was not required by the qualified configuration.

## 4. Functional evidence and qualification limits

> **Bitcoin Quantum Shield V0.2 — Experimental Native Node-Level Proof of Concept**
>
> For the first time in BQS research, the recorded CP8.4–CP8.5 experiments demonstrate successful experimental block-level processing of a BQS post-quantum-authorized transaction through a native Rust/C++ integration with Bitcoin Core, with demonstrated UTXO-state consistency across restart and controlled chain reorganization (forced invalidation and alternative-branch replacement).
>
> **Evidence:** isolated regtest block confirmation; native verification `rc=0, detail=0` in the diagnostic build; exact restart UTXO-set digest match; restoration and re-inclusion of the authorized spend. Full Level 4 and full-system 128-bit security remain unestablished.

| Observation | CP8.4 | CP8.5 |
|---|---:|---:|
| Recorded requirements | 34 | 36 |
| Executor PASS / PARTIAL / FAIL | 22 / 12 / 0 | 32 / 4 / 0 |
| Rejected BQS negative observations | 11 | 11 |
| Matching observed native detail codes | 0/11 | 11/11 |
| Ordinary negative checks | 6/6 | 6/6 |
| Runner accounting self-tests | 9/9 | 14/14 |
| Rust transaction parses | 17 | 19 |
| H320 context digest calls | 16 | 18 |
| Signature verification calls | 13 | 15 |
| Context creation / destruction | 17 / 17 | 19 / 19 |
| Parsed bytes | 487,971 | 547,977 |

Direct evidence: [CP8.3 session log](../../../analysis/v0.2/cp8/level4-functional-qualification-001/logs/session3.log), [CP8.4 structured results](../../../analysis/v0.2/cp8/level4-functional-completion-001/logs/results.json), [CP8.5 structured results](../../../analysis/v0.2/cp8/diagnostic-qualification-001/logs/results.json), [diagnostic lines](../../../analysis/v0.2/cp8/diagnostic-qualification-001/logs/debug-bqs-lines.log), [comparison](../../../analysis/v0.2/cp8/diagnostic-qualification-001/logs/verdict-comparison.json). All are historical executor-produced records; archive integrity and documentary consistency have been checked, but the node experiments were not independently rerun during release preparation. Full uncurated RPC/debug logs and invalidated attempts remain in the internal cumulative archive.

The CP8.5 results show detail codes 15 (invalid signature / altered recipient, amount, spent context, wrong input association and invalid block signature), 104 (cross-profile), 13 (unknown algorithm), 17 (weaker profile), 6 (missing witness), 8 (invalid proof). The wrong-association case records code 15 for both inputs; parallel check order affects which index appears in the generic node error. The comparison is scoped to recorded observations, not universal equivalence. F-75 is a standard input/output-value rejection; it must not be counted as a successful BQS authorization.

The 32/36 executor PASS count is not a completeness percentage. Four recorded PARTIAL rows concern mempool and cache observations. Two historical native vector files were not run. Node-level concurrency, automatic competing-branch reorganization, broader guard coverage and proof obligations are not represented by these denominators. The historical runners have residual accounting limitations (e.g. exact per-input comparison, RPC success checks and a vacuous diagnostic-count condition); passing self-tests do not qualify the runner universally.

The ordinary original and diagnostic executions demonstrate a bounded experimental BQS block-validation path. They do not demonstrate production key generation, operational key lifecycle, standard mempool acceptance, script-cache safety, comprehensive consensus conformance or an automatic network reorg. Do not fund experimental outputs. All fixtures are synthetic and require an isolated disposable research environment. The archived CP8.4/CP8.5 runners are historical evidence code, **not** supported launch instructions; no node launch is part of this publication procedure. The superseded CP8.3 launcher scripts (unquoted destructive paths, incomplete accounting) remain in the internal archive, not the public update.

## 5. Reproduction (offline, no node execution)

From repository root, after reviewing source and with locked dependencies already available:

```sh
shasum -a 256 -c docs/manifests/PUBLIC-RELEASE-MANIFEST-V0.2-CP8.sha256
cargo test --workspace --locked --offline
cargo build --workspace --release --locked --offline
python3 -B -I analysis/v0.2/cp2f/bqs_qsec_models_v7.py
```

For the C++ reference and numerical suites, use C++17 and GMP/GMPXX (for CP5 numeric) already installed. The following commands build only offline reference checks into a temporary directory, never Bitcoin Core. On macOS, supply your local GMP include/library search paths if needed (`CPPFLAGS`/`LDFLAGS` or compiler flags). The exact historical numeric commands use `g++ -std=c++17 -O2 -Wall -Wextra -Wpedantic -Werror` and `-lgmpxx -lgmp`.

```sh
T=$(mktemp -d)
P=analysis/v0.2/cp5/cpp-implementation-001
c++ -std=c++17 -O2 -I"$P/include" "$P/src/evidence.cpp" "$P/tests/regression.cpp" -o "$T/cp5-reg"
"$T/cp5-reg"
P=analysis/v0.2/cp6/cpp-implementation-001
c++ -std=c++17 -O2 -I"$P/include" "$P/src/context.cpp" "$P/tests/context_regression.cpp" -o "$T/cp6-reg"
"$T/cp6-reg"
P=analysis/v0.2/cp5/cpp-numerical-qualification-001
c++ -std=c++17 -O2 -I"$P/include" "$P/tests/numeric_regression.cpp" -lgmpxx -lgmp -o "$T/numeric-reg"
"$T/numeric-reg"
c++ -std=c++17 -O2 -I"$P/include" "$P/src/reproduce.cpp" -lgmpxx -lgmp -o "$T/v7"
"$T/v7" "$P/fixtures/grid.txt" > "$T/v7-output.txt"
tail -n 3 "$T/v7-output.txt"
```

Reproduce the presentation figures using `python3 docs/v0.2/figures/polished/generate_cp8_figures.py` with matplotlib installed. Regeneration can differ in SVG serialization across toolchain versions; do it in a scratch copy, not while verifying the frozen manifest. Prior R2 manifest verification applies at the original R2 commit. No historical manifest is rewritten.

## 6. Engineering findings and remaining obligations

| ID | Supervisor scope |
|---|---|
| F-V02-084 / 085 / 087 | Resolved within recorded linkage/traceability/documentation scope |
| F-V02-086 | OPEN — upstream tag signature |
| F-V02-088 | NOT REQUIRED — libevent in tested configuration |
| F-V02-089 | OPEN — independent binary reproducibility |
| F-V02-090 | RESOLVED — documentation erratum: `-nolisten -noconnect` in isolated environment |
| F-V02-091 | PARTIAL — residual test accounting gaps |
| F-V02-092 | RESOLVED within observed isolation scope |
| F-V02-093 | PARTIAL — untested guard chain selection |
| F-V02-094 | RESOLVED — two CP8.3 shutdown snapshots, all-zero counters |
| F-V02-095 | RESOLVED for separate diagnostic build only |
| F-V02-096 | OPEN — script-cache qualification |
| F-V02-097 | OPEN — witness-v3 standardness and mempool compatibility |
| F-V02-098 | OPEN — automatic reorganization qualification |

**Decision:** limited engineering freeze, full Level 4 NOT ESTABLISHED. CP9 specification work is the next phase; full proof readiness is not established. [Scientific boundaries and obligations](CP8-SCIENTIFIC-BOUNDARIES.md).
