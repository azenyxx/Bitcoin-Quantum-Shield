# BQS Shield — Architecture v0.2 (BQS-001 CP8C)

RESEARCH PROTOTYPE. Offline; synthetic fixtures only; never signs, broadcasts, accepts private keys, or opens network connections. Current-consensus only; it provides no post-quantum spending protection.

## Changes from v0.1
| Area | v0.2 |
|---|---|
| Key validation (F-63) | `secp256k1 =0.29.1` (libsecp256k1 bindings; `secp256k1-sys 0.10.1`). Only 02/03 compressed and 04 uncompressed encodings are accepted, and each must be a real curve point. Hybrid, malformed and off-curve keys are rejected. |
| Key identity (F-59/F-61) | The identity is the x-coordinate of the validated point. It covers both encodings and the negation (dlog(−P) = −dlog(P)). For a hash whose preimage key is in the evidence, the identity is resolved to x; otherwise it stays an unresolved hash. |
| Exposure index (F-59) | Sources, each with provenance: `revealed_pubkey`, `revealed_script` (every valid key pushed by a disclosed script), `p2pk_output`, `p2tr_output_key`. `known_scripts` and descriptors are **private metadata** and are never treated as exposure. |
| Validated input boundary (F-66) | `Fixture` has private fields. It is built only by `Fixture::validate` / `load_fixture`. `scan`, `plan` and `policy_check` accept only `&Fixture`. The raw schema is `FixtureInput` (`deny_unknown_fields`). |
| Bounded parsing (F-69) | Size is checked before parsing (16 MiB, and the file size is checked before it is read). Limits: 20,000 UTXOs; 20,000 entries per evidence list; scripts of 10,000 bytes; 1,000 descriptors of 1,024 characters; source of 256 characters. |
| Destination policy (F-60/F-61) | Restricted allowlist with a verified inner script and validated keys; reuse is checked by identity across script types and encodings. |
| Weights (F-62), enforcement (F-64), money (F-68) | Conservative input templates (see the migration safety analysis). Plans above 400,000 WU are rejected with `PLAN_OVERWEIGHT`. MoneyRange applies to every amount and every aggregate. |
| Private material (F-65) | Strict descriptor allowlist. Recognised private formats are refused. Error messages give position and category only, never input content. |
| Multisig (F-67) | `MultisigInfo` reports m, n, exposed slots, distinct exposed keys, duplicate slots and `threshold_reachable_under_a_q`. |

## Schema versions and backward compatibility
- Input: `bqs-shield-fixture/v2`. Legacy `v1` is still accepted.
- New optional fields:
  - `destination|change.script`: the inner script, required for P2SH/P2WSH destinations.
  - `destination|change.pubkey`: optional, for key-hash destinations.
- Unknown fields are now rejected.
- Outputs:
  - `report/v2` adds `exposure_provenance` and `multisig`.
  - `plan/v2` adds `plan_status`, `weight_kind`, `destination_policy`, `change_policy`, `relay_policy_limit_wu` and per-input `estimate_basis`.
  - `policy/v2` adds `MULTISIG_PARTIAL_EXPOSURE`, `MULTISIG_THRESHOLD_EXPOSED`, `INVALID_PUBLIC_KEY` and `UNSUPPORTED_DESCRIPTOR_FORM`.
- Risk-category meanings are unchanged. Corrected classifications (for example, keys inside a revealed script are now exposed) are F-59 corrections, listed in the remediation register.
- Behaviour changes for v1 inputs:
  - P2SH/P2WSH destinations without `script` are rejected.
  - Invalid synthetic keys are rejected.
  - Overweight plans are rejected.
- The CP7 fixture `fixtures/classification.json` (invalid placeholder keys) is preserved unchanged and is now rejected with `INVALID_KEY`. Valid v0.2 fixtures are in `fixtures/v0.2/`.
