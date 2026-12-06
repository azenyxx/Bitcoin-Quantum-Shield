# V0.2 extended public research snapshot — through CP4E

*Historical path note: original snapshot commands and evidence references use the layout at [R1](https://github.com/azenyxx/Bitcoin-Quantum-Shield/tree/f5dfa7a77b8917d72b873947d343516db4eb9e94); see [current layout and reproduction](../../REPOSITORY-LAYOUT.md).*

This snapshot overlays the previously reviewed H320 publication package and the complete CP4A–CP4E delta files on public main `526a477436e6c1b8caa73888b52addb43e4aa320`. It includes the complete tracked research source as of the pre-CP4 baseline and all delivered CP4 artifacts. CP5 is not included: no result has been delivered. The existing V0.1 sections, license, notices and Support section are preserved. No private Git history, cumulative archive, historical bytecode, credentials, or build caches belong in the public tree. This is not a release tag or a deployed consensus implementation.

## Interpretation and corrections

- The restricted A1-R 128-bit milestone is a conditional analytical candidate, not a full authorization proof. The canonical A1 result is partial; A2–A4 remain unqualified.
- CP4B supersedes CP4A's stronger architecture/impossibility language: read `research/v0.2/cp4b/CP4A-REVIEW-ADDENDUM.md` with CP4A. CP4B's expressions use assumed parameter space and unresolved primitive-query conversion; partial sums are not adversarial success probabilities or established security levels. The CP4E assessment limits literature claims to evaluated sources.
- The CP4C–E documents preserve ambiguity AMB-2; no authorization-equivalence rule has been adopted. No-reuse is not statistical independence; independent keys/roots do not imply one key per UTXO, and repeated key references imply no general ordering of total keys versus UTXOs. Distinguish duplicate leaf inputs, equal root values and shared subtrees. Grouped proof obligations require individual tracking before machine qualification. These review clarifications supplement, not edit, the frozen checkpoint evidence.
- CP5 is planned with T2-DUP first, A-ENT secondary, and the master-seed model retained as unqualified. No numerical CP5 result is claimed.

## Current reproduction

From the repository root, use Python 3.10+:

```sh
shasum -a 256 -c PUBLIC-RELEASE-MANIFEST-V0.2-CP4.sha256
python3 -B -I research/v0.2/cp2f/bqs_qsec_models_v7.py
python3 -B -I research/v0.2/cp2e/cp2e_eval.py
python3 -B -I research/v0.2/cp3a/cp3a_evidence.py .
python3 -B -I research/formal-verification/v0.2/test_fvmap_v02.py .
python3 -B -I research/formal-verification/v0.2-r1/fvmap_v02r1.py validate --root . --mode legacy
python3 -B -I research/v0.2/cp4a/cp4a_feasibility.py
python3 -B -I research/v0.2/cp4b/cp4b_bounds.py
for d in cp4a cp4b cp4c cp4d cp4e; do shasum -a 256 -c "research/v0.2/$d/DELTA-MANIFEST.sha256"; done
python3 -B docs/v0.2/figures/generate_figures_v02.py
python3 -B docs/v0.2/figures/generate_cp4_figure.py
shasum -a 256 -c PUBLIC-RELEASE-MANIFEST-V0.2-CP4.sha256
```

For FV-001-R1, use the separately preserved original FV-001 archive (do not commit or execute historical bytecode):

```sh
python3 -B -I research/formal-verification/v0.2-r1/test_fvmap_v02r1.py . /path/to/BQS-V0.2-FV-001-DELTA.tar.gz
```

The current preparation reran V7 (107/107), CP2E (25/25), CP3A (10/10), FV-001 (87/87), FV-001-R1 (74/74 new checks plus historical checks), CP4A (17/17) and CP4B (22/22); the CP2E/CP4A/CP4B outputs and five H320 SVGs matched the frozen artifacts. Strict validator exit 1 remains expected. No Rust/C++ or full-node build was rerun. These are reproducibility results, not cryptographic proofs. CP4C–E are documentation only.

## Manifest history

`PUBLIC-RELEASE-MANIFEST-V0.2-CP4.sha256` is the authoritative current full-tree manifest. The older V0.1 and H320 V0.2 manifests, original allowlist, clearance report, PR description and publication instructions are frozen historical documents. The older manifests differ at README only among their listed files; they do not cover the added CP4 files. Do not follow the old CANDIDATE archive commands. Use the separately delivered current Owner publication runbook. Historical FV-001 excludes its generated `.pyc` from public distribution, as previously documented.

## Safety and release gates

No real funds, keys or broadcasts. Experimental witness-v3 is not enforced by stock Bitcoin. A dedicated secret scan and final remote baseline/tag check are required before push; never force-push, publish private branches or overwrite the V0.1 tag. The snapshot is prepared for owner-controlled feature branch, Pull Request and regular merge.
