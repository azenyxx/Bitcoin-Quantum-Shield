# Research Limitations (RC1)

1. **No production use.**
   - Never fund witness-v3 outputs on a stock network; stock nodes do not enforce BQS.
   - No real-fund workflow, wallet or address generation.
2. **L4 not qualified.** No experimental node was built (CP8B BLOCKED; CP8B-R1 deferred). Node-path code is uncompiled. Cache isolation, the regtest guard, UTXO and block acceptance, reorg and restart are all untested.
3. **Cryptography.**
   - QSEC128-NOT-ESTABLISHED.
   - Signature quantum reduction margin is 2^119.4 for the isolated term, with conjectured ITSR/DSPR.
   - A1 commitment transfer is OPEN.
   - Entropy specification is illustrative.
   - No chain-domain separation (BQSAM v2).
   - Message-binding is not analysed for multi-party flows.
4. **Implementation.**
   - slh-dsa 0.1.0 is unaudited and depends on pre-release `signature 2.3.0-pre.4`.
   - ACVP coverage is 56 sigVer vectors only (no keyGen/sigGen ACVP).
   - No RNG / key generator.
   - No side-channel evaluation.
5. **Shield.** Synthetic fixtures only; recognized templates only; typed-API bounds apply after allocation; privacy scoped; evidence completeness is the user's responsibility.
6. **Sources.** Several papers were read through model-mediated extracts or supervisor verification and are not hash-pinned. EasyCrypt proofs were not re-executed.
7. **Benchmarks.** Isolated single-machine measurements; not representative of full nodes or networks.
