# SPHINCS+ Formal Proof Scope (ePrint 2024/910, FV-SPHINCSPLUS-EC @ a28e4c53)

**Structure.** The proof is assembled as follows:
- Theorem 4: EUF-CMA(SPHINCS+) ≤ PRF(SKG) + PRF(MKG) + EUF-CMA(M-FORS$) + EUF-NAGCMA(FL-SL-XMSSMT$).
- Theorem 1 (M-FORS$): ITSR(MCO) + SM-DT-OpenPRE(F) + TCR-C(TRH) + TCR-C(TRCO), with t_f = s·l′·k·t.
- Theorem 2: OpenPRE ≤ DSPR + 3·TCR.
- Theorem 3 (FL-SL-XMSSMT$): M-EUF-GCMA(WOTS-TW$) + TCR-C(PKCO) + TCR-C(TRH).

| Item | Finding | Class |
|---|---|---|
| Machine-checked | Theorems 1–4 in EasyCrypt (lemmas EUFCMA_SPHINCS_PLUS, EUFCMA_MFORSTWESNPRF, EUFNAGCMA_FLSLXMSSMTTWESNPRF, MEUFGCMA_WOTSTWESNPRF) | Static source review |
| Reused, not re-verified in this paper | WOTS-TW$ M-EUF-GCMA from [BDG+23] | Partial-source statement |
| Hash model | Tweakable-hash functions are abstract (messages {0,1}*, digests {0,1}^(8n)). **No SHA-2 or SHAKE instantiation is modelled**, and simple vs robust is not stated (extract) | Partial source |
| Adversary model | Not stated in the extract. EasyCrypt's program logic reasons about classical probabilistic programs; **no quantum-adversary or QROM statement was found** | OPEN |
| Re-execution here | Not performed (no EasyCrypt; Docker prohibited) | Unverified |

**Requirements for quantum lifting (all OPEN):**
1. A post-quantum restatement in which adversaries may query the tweakable hashes in superposition.
2. QROM or standard-model bounds for every property (ITSR, DSPR, TCR-C, UD-C, PRE-C, PRF) with explicit query dependence.
3. Confirmation that every reduction step is quantum-compatible: no rewinding, no classical recording of the adversary's hash queries.
4. A mapping from abstract THFs to SHA2-256s functions.

HK22 (paper proof) provides elements of 1–2 for its own bound but relies on conjectured ITSR and DSPR.

**Conclusion.** The machine-checked proof qualifies the **classical reduction structure** only. It gives **no quantum security theorem** for SHA2-256s.
