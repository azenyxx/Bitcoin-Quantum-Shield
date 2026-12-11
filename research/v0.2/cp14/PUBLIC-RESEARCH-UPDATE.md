# BQS V0.2 — Native Mathematics and Formal Assurance Update

Research baseline: CP14.4. This update publishes the accumulated native mathematical source, diagnostic context tests, independent C++17 reference and CP14 formal models. It does not establish 128-bit quantum security or mainnet readiness.

## Scope and evidence

- Frozen CP12.5 Rust baseline: 177 workspace tests, including 95 mathematical tests (historical execution evidence).
- CP12.5: 30 shared exact probability fixtures and checked C++ arithmetic; bounded integer intermediate overflow is rejected.
- CP14–CP14.2: 25 new machine-checked declarations in owner-supplied Lean execution logs; cumulative formal inventory 133. The reported axiom inventory contains only standard Lean dependencies (or none).
- The CP14.2 leaf codec test was executed in a scratch workspace (178 total reported tests); it is retained here as research evidence, not installed into the frozen workspace.
- LEAF-RT and L-COV hold in the specified formal models. The cached verifier path, concrete Rust refinement, canonical tree construction, full message representation and authorization semantics remain open.
- CP13–CP14.4: architecture KEEP-CONDITIONAL; quantitative canonical assurance is incomplete. CP14.4's proposed multi-user and quantitative premises are not qualified. No independent human review has occurred. QSEC128-NOT-ESTABLISHED.

## Reproduction

From the repository root (Rust toolchain installed):

```sh
cargo test --workspace --locked
cargo test -p bqs-math --test probability_correspondence -- --nocapture
c++ -std=c++17 -O2 -Wall -Wextra -Wpedantic -Werror research/v0.2/cp12/probability-correspondence-001/cpp/probability_reference.cpp -o /tmp/bqs-probability-reference
/tmp/bqs-probability-reference
```

Lean 4.24.0: compile the existing CP9 dependencies followed by the new modules in an isolated directory:

```sh
VERIFY=$(mktemp -d)
cp analysis/v0.2/cp9/formal/{A1IncR2,BQSAMV2Serialization,AuthorizationHistory}.lean "$VERIFY/"
cp research/v0.2/cp14/canonical-coverage-proof-001/formal/CanonicalCoverage.lean "$VERIFY/"
cp research/v0.2/cp14/canonical-semantic-closure-001/*.lean "$VERIFY/"
cp research/v0.2/cp14/implementation-correspondence-001/*.lean "$VERIFY/"
(cd "$VERIFY" && export LEAN_PATH="$PWD" && lean -o A1IncR2.olean A1IncR2.lean && lean -o BQSAMV2Serialization.olean BQSAMV2Serialization.lean && lean -o AuthorizationHistory.olean AuthorizationHistory.lean && lean -o CanonicalCoverage.olean CanonicalCoverage.lean && lean -o CanonicalSemanticClosure.olean CanonicalSemanticClosure.lean && lean CheckSemanticClosure.lean && lean -o CanonicalImplementationCorrespondence.olean CanonicalImplementationCorrespondence.lean && lean CheckImplementationCorrespondence.lean)
```

The full quantitative security target remains a research objective. No new Python development is included.
