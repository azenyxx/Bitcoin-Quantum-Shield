# H08 commitment architecture (CP3)
## SHA-256 hash chain over one shared table (EXPERIMENTALLY VERIFIED for r=2,3; synthetic)
- **Commitment:** C_e = SHA256^r(s_e), with s_e 256-bit random. Round k (0-based) reveals v = SHA256^k(s_e). The script applies SHA256^(r−k), using OP_HASH256 for pairs and OP_SHA256 for an odd count.
- **Rung opcodes per selection, measured:** r=2: [1, 1]; r=3: [2, 1, 1]. Extra ops per selection = ⌈(r−k)/2⌉ − 1.
- **Disclosure lifecycle:** after round k, the public values are SHA256^j(s) for j ≥ k on the revealed entries. Lower rungs (j < k) stay secret (preimage-hard).
- **Forcing argument** [MATHEMATICALLY DERIVED; assumes ROLL consumption + DEPTH guard]:
  - Round 0 needs t_0 rung-0 values, and only the R0-revealed ones exist.
  - Values can only move *up* the chain. A lower-round value hashed up to round k opens an entry whose dummy was already consumed.
  - By induction every round is forced to the honest selection, up to reordering, which gives an identical digest.
- **Tests:** cross-round reuse (N3) INVALID; rung downgrade (N4) INVALID; reordering (N9) VALID with an identical digest.

## Byte accounting (exact pushes)
| Item | Bytes |
|---|---|
| Table entry, 160-bit | 10 (push of 9-byte DER dummy, idx ≤ 127; 11 above) + 21 = 31 |
| Table entry, 256-bit | 10 + 33 = **43** |
| Menu entry | 21 (160) / **33** (256) |
| Measured synthetic scripts (excl. menus, pin, co-sig, puzzles) | A = 3,568; B = 5,077; C = 5,097 |

The v3 byte model gives A = 3,663, B = 5,156, C = 5,181, about 2–3% **conservative**; it is calibrated to PQB's 4,696 exactly.

## Rejected alternatives
- **Separate per-round tables with the same hash:** the forger can reassign revealed secrets across rounds (PICK reaches any depth). CRYPTOGRAPHICALLY UNSOUND [DERIVED; untested].
- **Separate tables with distinct opcodes:** only SHA256, SHA1 and RIPEMD160 are atomic. HASH160 = RIPEMD160∘SHA256 and HASH256 = SHA256∘SHA256 create composition paths that allow cross-round deletions. At most 3 rounds, and two of those hashes are 160-bit. Not preferred.
- **Domain separation:** secrets must be unique per vault and per entry (seed-derived with distinct labels). Iterated SHA-256 needs no labels inside a single table.
