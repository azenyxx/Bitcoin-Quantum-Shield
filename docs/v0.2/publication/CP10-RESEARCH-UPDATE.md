# BQS V0.2 — CP10 diagnostic research update

December 2026 · Cyberdyne Systems

## Scope

This publication is a source and evidence update, not the final CP10 independent qualification, production security clearance or a deployment release. Architecture: KEEP-CONDITIONAL. Security: QSEC128-NOT-ESTABLISHED. D1 remains diagnostic-only; D2–D6 OPEN; D7 BLOCKING.

## Accepted recorded results

| Stage | Result | Scope |
|---|---|---|
| CP9 | 108 declarations, five modules | Structural model theorems and counterexamples; historical Lean execution |
| FINALIZATION-008 | 21 register entries, 142 C++ assertions | Mathematical reference models; not full cryptographic proof |
| CP10 Session 1 | 94 Rust workspace tests | B2, diagnostic mathematical foundation |
| CP10 Session 2 | 108 Rust workspace tests | B2, lifecycle and admission models |
| CP10 Session 3 + R1 | 112 Rust workspace tests | PB1, preliminary build |
| CP10 R2 | 121 workspace tests; 39 bqs-math tests | CB1, codec-scoped qualification |

The 39 diagnostic tests are included in 121. The final archived workspace run contains zero failures or ignored tests. A first boundary-test harness and an initial formatting check failed, then passed after corrections. Historical unrelated workspace formatting failures remain. A separate final workspace-check log is absent. Rust and Lean were not independently rerun for this publication. The five C++20/GMP reference programs were freshly compiled and executed from the selected publication tree; 142/142 assertions passed. This reproduction does not establish case-level Rust equivalence.

## Mathematical evidence and qualifications

The restricted A1-R conditional upper bound is 6 × 10^-7 at Q=2^128 in the registered experiment; it is not a canonical A1–A4 bound. The V7 exact conservative enclosure remains unchanged. The 21-entry register identifies precise scopes and source hashes; its [public path map](../../../analysis/v0.2/math-finalization-008/public-theorem-path-map.json) resolves historical source labels. The original frozen register is unchanged.

## Diagnostic software scope

`bqs-math` isolates the mathematical data types, exact rational arithmetic, uncertainty, lifecycle model, synthetic admission, journal, recovery and diagnostic fixture codec. Decoding is structural, not proof of provenance or authority. Recovery requires supplied trusted model history. The ABI contract describes a future boundary; no new native FFI is exported. Simulated failures are not actual power-loss or process-restart evidence. The original C++ terminal-exhaustion discrepancy and distinct lifecycle traversal projections remain visible.

## Outstanding acceptance requirements

- Complete individual reference-case correspondence and reconcile the 25-requirement matrix. The initial 16/3/5/1 readiness classes are not a completion percentage.
- Qualify physical storage, restart, fencing, authority, implementation trace and production integration separately.
- Resolve concrete Lemma K / shared-oracle applicability, sufficient signature bounds, and canonical event coverage.
- Obtain independent cryptographic and implementation review. Do not protect real funds with experimental code.

## Publication selection and provenance

The package includes the four current Rust crates, standalone archived Rust and C/C++ sources and source patches, mathematical reference build companions, five frozen Lean source copies, selected primary proof documents, compact evidence and reproducible academic figures. Existing public historical files are retained. Nested archives, private operational reports, build products and the complete third-party upstream checkout are not copied. The source map records original paths and digests. `analysis/` is the public research-path convention; historical archive paths inside frozen evidence are not rewritten. The new manifest covers the update overlay, not the entire existing repository.

See the [README](../../../README.md), [reference build guide](../../../analysis/v0.2/math-finalization-008/cpp/BUILD.md), [codec contract](CP10-DIAGNOSTIC-CODEC-CONTRACT.md), and [final recorded test log](../../../analysis/v0.2/cp10/evidence/workspace-test.log).
