# BQS Shield — Limitations v0.3

All v0.2 limitations still apply (see BQS-SHIELD-LIMITATIONS-V0.2.md). Additions:

1. **Policy vs consensus.**
   - Consensus: redeemScript ≤ 520 bytes.
   - Relay policy only: compressed keys in SegWit v0, witnessScript ≤ 3,600 bytes, P2SH scriptSig ≤ 1,650 bytes.
   - Shield is deliberately conservative (standard-policy profile). A rejection is not a claim of consensus invalidity unless it is labelled so.
2. **Recognized templates only.** Keys are indexed from P2PK, P2TR, bare and wrapped single-key or CHECKMULTISIG scripts, and revealed pubkeys. Pushes in other scripts are flagged for review, not counted as exposure. Miniscript, timelocks and Taproot script paths are not parsed.
3. **Typed-API bounds are post-allocation.** `Fixture::validate` rejects oversized aggregates but cannot prevent a caller from allocating them. Only the JSON loader bounds input before parsing.
4. **Privacy is scoped.** Public transaction metadata is reproduced by design. Free-form source text is hashed. Secret detection is not exhaustive.
5. **Historical CP7 suite** is archival (`historical/cp7_tests.rs`) and is not part of the active release gate.
