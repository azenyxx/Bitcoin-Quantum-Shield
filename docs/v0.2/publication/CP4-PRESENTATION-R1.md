# BQS V0.2 CP4 — Presentation revision R1

*Historical path note: original snapshot commands and evidence references use the layout at [R1](https://github.com/azenyxx/Bitcoin-Quantum-Shield/tree/f5dfa7a77b8917d72b873947d343516db4eb9e94); see [current layout and reproduction](../../REPOSITORY-LAYOUT.md).*

Presentation-only update. No cryptographic source, mathematical models, checkpoint evidence, numerical outputs, proof status, security assumptions, or research conclusions are changed. The original Support section is unchanged.

The root README replaces rejected math macros with conventional notation, splits the aligned display into separate equations, and centers tables and figures with HTML alignment. The V0.2 technical report uses the same new figure variants. The original six V0.2 SVGs and their generators remain in `docs/v0.2/figures/` as historical artifacts; the readable presentation versions and their generator are in `docs/v0.2/figures/polished/`. The V0.1 charts remain untouched.

New figures use the V0.1 Matplotlib visual vocabulary, a transposed lifecycle matrix, and an orthogonal verification diagram. Data are parsed from the existing frozen V7, CP2E and CP4B outputs. Figure captions and the full research report retain the conditional-model and proof-status limitations. No new proof is claimed.

Reproduce the six presentation SVGs from the repository root using Python 3 and Matplotlib 3.10.8:

```sh
python3 -B docs/v0.2/figures/polished/generate_polished_figures.py
```

Matplotlib versions, fonts and platforms can affect SVG serialization; the distributed SVGs are the authoritative publication assets. No new runtime dependency is required to view them on GitHub.

The current complete-tree manifest is `PUBLIC-RELEASE-MANIFEST-V0.2-CP4-R1.sha256` (excludes itself). Earlier manifests remain unchanged and describe their original snapshots; the earlier CP4 manifest differs at `README.md` and `docs/v0.2/BQS-TECHNICAL-RESEARCH-REPORT-V0.2.md`. Original charts, code and frozen research files retain their hashes. Verify the older manifests in their original snapshots, not by rewriting them.

Full-system status: **QSEC128-NOT-ESTABLISHED**. Machine-checked BQS cryptographic proofs: **0**.
