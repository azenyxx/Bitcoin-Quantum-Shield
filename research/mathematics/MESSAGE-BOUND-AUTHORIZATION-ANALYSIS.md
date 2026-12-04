# Message-Bound Authorization Analysis (F-113)

**Sources.**
- FIPS 205's discussion of message-bound signatures (printed p. 44) is **supervisor-verified**. My own read of FIPS 205 was truncated at 100,000 of 130,368 characters, before p. 43, and did not reach it.
- From my read: H_msg takes R, PK.seed, PK.root and M (p. 35, Alg. 19). Key pairs should be used for only one of the pure or pre-hash variants (pp. 37–38).
- BUFF (Cremers et al.) is described **conceptually from general knowledge**.

| Property | Adversary | BQS v0.1 relevance | Verdict |
|---|---|---|---|
| External unauthorized forgery | outsider | The core authorization property: EUF-CMA on the 138-byte BQSAM message | Required. SIGNATURE term NOT ESTABLISHED at QSEC-50 ≥ 128 |
| Malicious signer: one signature valid for two messages (non-message-binding) | the key owner | The owner can authorize both transactions anyway, so there is **no unauthorized spend** in the single-owner model | Not required for v0.1 |
| Exclusive ownership (a signature verifies under a different PK′) | outsider | PK′ is not committed in the honest H320 leaf, so verification under PK′ cannot spend the UTXO. The leaf binds PK, and H_msg already hashes PK.seed and PK.root | Not exploitable without breaking the commitment |
| Distinct bound messages sharing one signature | outsider | Requires a collision in BQSAM/txctx. BQSAM is injective on bound fields (F-95), so this reduces to a SHA-512 txctx collision; generic quantum collision search costs about 2^(512/3) = 2^170.7 | Covered by SHA-512 collision resistance (CONDITIONAL) |
| Ambiguous transaction intent | compromised wallet / UI | Outside cryptography (display integrity) | OTHER term |
| Multi-party authorization (PSBT counterparties) | co-signer | v0.1 is single-key leaves. Multi-party flows where one party supplies messages to another would need message-binding (BUFF-style) and collision resistance | Future requirement (with BQSAM v3) |

**BUFF (conceptual).** Sign H(m ‖ pk) and attach the hash. This adds roughly one hash output (about 32–64 B) to the signature and one hash computation. It is **not implemented** and **not required** for the supported v0.1 threat model.

**Conclusion.** No exploitable BQS vulnerability is established; no unauthorized-spend experiment succeeds without a signature or commitment break. Message-bound signatures are registered as a **conditional future requirement** for multi-party authorization.
