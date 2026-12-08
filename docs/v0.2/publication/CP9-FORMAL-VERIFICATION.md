# Bitcoin Quantum Shield V0.2 — Machine-Checked Formal Verification

**Cyberdyne Systems | CP9.1–CP9.5 | Research milestone | 9 December 2026**

**Status: LIMITED FORMAL VERIFICATION FREEZE.** This release adds five frozen Lean 4.24.0 modules, recorded checker outputs, axiom inventories, and reproducibility tooling. It extends the [CP8 experimental native node-level PoC](CP8-NATIVE-INTEGRATION.md) without changing production Rust/C++ sources, consensus parameters, or the root README.

## 1. Formal results

| Checkpoint | Frozen module | Checked declarations | Result scope |
|---|---|---:|---|
| CP9.1-R2 | [A1IncR2](../../../analysis/v0.2/cp9/formal/A1IncR2.lean) | 8 | A1-INC logical inclusion in an abstract model |
| CP9.2 | [RustCommit](../../../analysis/v0.2/cp9/formal/RustCommit.lean) | 20 | Source-derived commitment-path model refinement |
| CP9.3 | [BQSAMV2Serialization](../../../analysis/v0.2/cp9/formal/BQSAMV2Serialization.lean) | 22 | Serialization injectivity on an admissible domain |
| CP9.4 | [AuthorizationHistory](../../../analysis/v0.2/cp9/formal/AuthorizationHistory.lean) | 34 | Conditional history implications and countermodels |
| CP9.5 | [ScopedAuthorizationBinding](../../../analysis/v0.2/cp9/formal/ScopedAuthorizationBinding.lean) | 24 | Scoped message correspondence and conditional authorization relations |
| **Total** | | **108** | Theorems, supporting lemmas and checked examples; not independent cryptographic proofs |

![Cumulative checked declarations](../figures/cp9-formal-declarations.svg)

The [formal inventory](../../../analysis/v0.2/cp9/formal/inventory.json) records exact source digests and historical axiom counts. The archived final checker outputs and exit statuses are under [evidence](../../../analysis/v0.2/cp9/evidence/). All 108 declarations have recorded axiom audits; only standard Lean logical axioms or no axioms appear. No new kernel execution is claimed by this publication assembly.

## 2. Mathematical statements and boundaries

- **A1-INC:** `PO_A1_001_A1_INC` relates the abstract winning predicate to an extracted H320 opening. This is deterministic logical inclusion, not a quantitative QROM theorem.
- **Commitment correspondence:** `RustCommitmentPath_refines_spec` establishes acceptance inclusion from a manually translated Rust operational model to the commitment specification. `RustAccept_canonical_implies_H320_opening` composes that result with A1-INC for a designated input. Actual Rust semantics, cryptographic primitives and transaction-wide consensus acceptance are not fully verified.
- **Serialization:** `decode_ser` proves a left inverse on the admissible domain, giving `ser_injective`. The model accounts for finite-width fields and explicit bounds. `authMsg_injective` establishes unique decomposition of encoded authorization fields, not injectivity of SHA-512 or the full transaction-to-message mapping.

$$\operatorname{Decode}(\operatorname{Ser}(x))=\operatorname{some}(x)\quad(x\in\mathcal D_{\rm adm})$$

- **History:** `wobj_imp_wdef` proves a one-way implication under explicit request provenance, prior authorization and acceptance hypotheses. Without those hypotheses the two win predicates need not coincide. Recorded approval is not itself proof of authentic owner intent.
- **Message binding:** `signer_eq_verifier_uncached` proves equality in the source-derived models. `verifier_cached_eq_uncached` is conditional on a correct cached digest. Signer-side history enforcement, key/leaf/target identity and implementation correspondence remain open.

The frozen modules include synthetic positive/negative examples and logical countermodels. These are not live-network experiments or full-system security tests.

## 3. Reproduction

From the repository root, using Python 3:

```sh
python3 analysis/v0.2/cp9/tests/verify_release.py
```

For a fresh Lean 4.24.0 check (existing toolchain, core only):

```sh
python3 analysis/v0.2/cp9/tests/verify_release.py --lean
```

The runner copies the exact sources to a temporary directory, builds dependencies in order, checks the reported declarations and axiom inventory, and removes generated artifacts on exit. The published checker outputs are historical evidence; the optional run is a new independent check. If Lean is unavailable, the optional check must not be reported as passed.

The frozen source files remain byte-identical to the accepted CP9 modules. The public release adds a dedicated manifest; it does not regenerate historical manifests or the original CP8 release. See [quantitative research and limitations](CP9-QUANTITATIVE-SECURITY.md).

## 4. Open formal obligations

The full source-to-model refinement, FFI/consensus correspondence, cache correctness, signer-policy enforcement, authentic authorization provenance, exact key/target/leaf identity, and complete canonical game composition remain unresolved. PO-IMPL-001/002 remain open/empirical. PO-BIND-001 remains a candidate with scoped machine-checked evidence; PO-BIND-002/003 remain open. D7/AMB-2 remains blocking; AMB-22 remains unresolved. No change to the canonical security objective is adopted.

**Research software, not production-ready Bitcoin protection. No claim of established full-system 128-bit quantum security.**
