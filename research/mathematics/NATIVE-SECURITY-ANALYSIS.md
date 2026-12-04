# Native security analysis (CP5)
**QSEC** (attack-cost estimates; never proven bounds):
- **SLH-DSA-SHA2-256s:** generic forgery estimate ≈ 2^128 Grover queries, taken from its n = 256-bit hash outputs and the NIST Cat 5 design target [UPSTREAM CLAIM + generic MATHEMATICALLY DERIVED reasoning]. No reduction was checked in CP5.
- **Commitment layer:** single-target second preimage ≈ 2^128.
- **⇒ S1 QSEC ≈ 128** (single UTXO, best-known generic attacks). **S4 QSEC ≈ 128 − ½·log2 T** (see MULTI-TARGET-ANALYSIS). **128s ≈ 64.**

**QRES** (symbolic; QRES-REFERENCES):
- Generic SHA-256 preimage: Amy et al. (arXiv:1603.09383) ≈ 2^166.4 logical-qubit-cycles.
- SLH-DSA forgery would need comparable Grover machinery.
- QRES never substitutes for QSEC.

**F-29 correction (scoped):** in current Bitcoin Script, transaction data reaches scripts through
- **(i)** signature checks over sighash-defined digests, which scriptCode, OP_CODESEPARATOR, the hashtype byte and FindAndDelete (legacy) influence, and
- **(ii)** CLTV and CSV, which compare nLockTime / nSequence against script constants.

Neither gives arbitrary digest access; (ii) gives only threshold checks on public fields. CP4's lemma is restated in this scoped form. **No universal no-fork impossibility is claimed.**
- **F-30:** s ≲ 2 applies only to the CP4 puzzle-family model and parameters (an engineering constraint within that scope).
- **F-31:** the CP4 QSEC_eff 128.32 configuration used 256-bit table + **160-bit menu** commitments, a restricted attack model and **hypothetical** selection costs. **Not qualified security.**
- **F-32:** OP_CAT alone neither introspects nor authorises. Any WOTS/Lamport design must put a transaction-bound message on the stack (requires TXHASH/CTV/CSFS-class introspection). BQS Native instead has consensus compute BQSAM (explicit binding).
- **F-35:** PQB whitepaper Table "two different witnesses" = **44.94 Grover bits (resulting QSEC)**; "a second witness costs about 19" = 64.05 − 44.94 = **19.11 bits lost**. Same metric, consistent. Both are UPSTREAM CLAIMs.
