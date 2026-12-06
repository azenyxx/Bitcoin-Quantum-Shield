# Threat model v0.6 (earlier versions unchanged)
| Threat | Status |
|---|---|
| Weaker path inside a high-security tree | BQS-320-HIGH rejects 128s even when the signature is cryptographically valid (W4/W5; Core job) |
| Cross-profile replay | different message version, domain and FIPS 205 context; rejected both ways through Core |
| Commitment multi-target | 320-bit: ≥ 140 at T = 2^40 (model); root reuse raises T_eff |
| Multi-party trees | collisions ≈ 2^106.7 (320-bit): out of scope |
| Parser ambiguity | canonical CompactSize; Core differential 9/9 agree; Core-serialised bytes cross the FFI |
| FFI | null/length checks, bounded allocation, catch_unwind, stable codes (F1–F9) |
| Unmodified nodes | **v3 outputs are anyone-can-spend** (stock Core accepted every tampered spend): never fund |
| DoS | invalid signatures cost a full verification (~0.7 ms); one verification per input; weight-proportional; no network claim |
| Key lifecycle | deterministic fixture keys only; production requirements in NATIVE-ARCHITECTURE-V0.2 |
| Classical-only credit | none; no ECDSA/Schnorr path exists in either profile |
