# BQS Shield — Limitations (CP7)

1. **No post-quantum protection.** Hash-hidden outputs reduce long-exposure risk only. Every classical spend reveals the key before confirmation, including the migration spend.
2. **Evidence is fixture-bounded.** NOT_OBSERVED_EXPOSED and CONDITIONAL never prove non-exposure. Shield has no blockchain-complete history, no mempool view and no knowledge of off-chain key disclosure (backups, signing services, PSBT sharing).
3. **No chain retrieval.** The regtest/RPC adapter is not implemented. Fixtures are synthetic and SHA-256-recorded.
4. **Script coverage.**
   - Recognised inner scripts: single-key, bare m-of-n CHECKMULTISIG, and P2SH-P2WPKH.
   - Not analysed: Miniscript, timelocks, hashlocks and Taproot script paths. Anything else is UNSUPPORTED.
   - P2SH-P2WSH is not analysed.
5. **Key serialisation.** Uncompressed and compressed forms of one key hash differently. Shield cross-references only the serialisations that are supplied.
6. **Fee and weight are estimates.**
   - They are upper bounds under stated assumptions. They are not signed sizes.
   - Fee rate is an integer in sat/vB; there is no fee-market model.
   - Dust and standard weight are relay policy, not consensus.
7. **Descriptors.**
   - No xpubs, derivation paths or checksums are handled.
   - Private material is rejected heuristically (`prv`, WIF-like prefixes); this is not a complete detector.
   - The policy check redacts refused descriptor content.
8. **Risk categories are classifications, not probabilities.** There is no CRQC timeline model and no market data.
9. **Coin selection.** Shield selects all eligible inputs. It does not optimise for privacy, does not split above the 400,000 WU standard limit (it only warns), and does not handle RBF/CPFP.
10. **Unaudited research code.** Shield is not reviewed for production. It runs single-threaded and in memory: the 10,000-UTXO report is about 12.5 MB, with a peak RSS of about 66 MiB.
