# CP14.10 — Numerical reproducibility

This standalone Rust research utility evaluates combinatorial quantities and historical conditional probability-bound expressions for BQS V0.2. It uses exact `u128` arithmetic for Stirling numbers and floating-point `f64` arithmetic for the numerical bound expressions. It does not modify the Cargo workspace or implement a Bitcoin consensus rule.

## Reproduce

From the repository root, with an existing Rust toolchain:

```sh
rustc --edition=2021 -O research/v0.2/cp14/canonical-history-and-commitment-qualification-001/gamma-and-opening-bounds.rs -o /tmp/bqs-cp14-10-bounds
/tmp/bqs-cp14-10-bounds
```

The program prints JSON. Its numerical output is not a machine-checked proof; floating-point values are illustrative rather than certified interval bounds. This is a historical research snapshot, not the controlling current security theorem. Subsequent checkpoints refine the proof assumptions and identify open correspondence obligations. Publication does not establish canonical 128-bit quantum security, production readiness, or independent scientific validation.

## Provenance

The Rust source is byte-identical to the CP14.10 research delta. Source SHA-256:

`5cf5cd06975c65530bfe1832ad20a2f6b3eabdc3f51109f736c8f8d899c7c970`

This public note was prepared for the source-only publication. The historical executor reported a `rustc -O` run; the publication packaging environment did not have a Rust toolchain and did not rerun it.

**Status:** Research only — QSEC128-NOT-ESTABLISHED.
