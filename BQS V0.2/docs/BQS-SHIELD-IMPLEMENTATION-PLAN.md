# BQS Shield implementation plan (for CP6 or a separately authorised checkpoint; NOT implemented)
Current-consensus defence. **Not 128-bit post-quantum spending protection.**
1. `bqs-scanner`: classify the user's own UTXOs (P2PK, reused P2PKH/P2WPKH, P2TR exposed output keys, xpub exposure, hidden-key never-spent).
2. `bqs-risk`: risk levels per the EMERGENCY-PROTECTION-TRACK phases.
3. `bqs-migration`: dry-run plans moving exposed funds to fresh hash-hidden outputs; one-spend hygiene; fee estimation; explicit confirmation; no broadcast in the first release.
4. `bqs-prevent`: descriptor/wallet checks blocking key reuse and key-path-exposed types.
5. Optional PQB-compatible vault interface (≈ 64 QSEC during publication; one-witness rule enforced).
6. Recovery and monitoring: alerting on unexpected spends.

**Interfaces:** Bitcoin Core RPC (regtest first), JSON reports. **Tests:** synthetic regtest fixtures.
