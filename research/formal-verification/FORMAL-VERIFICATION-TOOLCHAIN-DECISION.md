# Formal Verification Toolchain Decision (CP1: decision record; nothing installed)

Tool characterizations are **general knowledge**, not verified in this checkpoint.

| Need | Candidates | CP1 decision |
|---|---|---|
| QROM lemmas (T1–T3) | qRHL tool (quantum relational Hoare logic); EasyPQC (post-quantum EasyCrypt extension); written proofs first | **Paper proofs in CP2**, reviewed. Evaluate qRHL / EasyPQC for statement encoding as an optional pilot |
| Classical SPHINCS+ structure | EasyCrypt (FV-SPHINCSPLUS-EC @ a28e4c53) | Re-execute in a later checkpoint if an environment is authorized (no Docker) |
| Numerical bounds | Python with exact rationals or outward-rounded Decimal (current); optionally Lean/mathlib or interval libraries | Keep Python with exact and outward arithmetic |
| Rust verifier and parsing invariants | Kani (bounded model checking), Creusot or Prusti (deductive), hax | Defer. Specify the verifier first (PO-IMPL-001) |
| C ABI / FFI | Hand-written contracts plus sanitizer testing | Defer until L4 |

**Rules.**
- No status may become MACHINE-CHECKED without a recorded reproducible checker run, including the tool version and the proof artifact hash.
- The proof kernel joins the TCB (T-PROOF-KERNEL) once used.
