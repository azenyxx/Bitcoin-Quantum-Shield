# CP2D — Hash Domain Inventory (A1 experiment; mechanically checked by cp2d_eval.py)

**Model.** SHA-512 is idealized as a random oracle on **messages** (byte strings). Merkle–Damgård padding and compression are internal to the primitive and outside the idealization.

## BQS SHA-512 domains (crates/bqs-native/src/lib.rs)
| Domain | Message encoding | Prefix (hex) | Prefix bits |
|---|---|---|---|
| Leaf | 0x0f ‖ "BQS-320/leaf/v1" ‖ ver ‖ compactsize(len) ‖ script; output truncated to 320 bits | 0f4251532d3332302f6c6561662f7631 | 128 |
| Branch | 0x11 ‖ "BQS-320/branch/v1" ‖ min(a,b) ‖ max(a,b) (80 bytes); truncated to 320 | 114251532d3332302f6272616e63682f7631 | 144 |
| txctx | 0x10 ‖ "BQS-320/txctx/v1" ‖ txctx_ser(tx, spent); full 512 bits; spend-time only | 104251532d3332302f74786374782f7631 | 136 |

- The three prefixes are pairwise non-prefix (they differ in their first byte), so the message sets are disjoint.
- The test-only fixture tag "BQS-CP8A/sibling" (cp8a.rs) is not part of A1.

## SLH-DSA-SHA2-256s (pinned slh-dsa 0.1.0, `Sha2L35`; layouts match the FIPS 205 §11.2.2 description recorded earlier)
| Function | Hash | Message begins with | Used in keygen? |
|---|---|---|---|
| PRF (prf_sk) | SHA-256 | PK.seed ‖ 0^32 | yes (separate oracle, A-RO-SHA256) |
| F | SHA-256 | PK.seed ‖ 0^32 | yes (separate oracle) |
| H | **SHA-512** | **PK.seed (32 B)** ‖ 0^96 ‖ ADRSc ‖ m1 ‖ m2 | **yes** (XMSS nodes) |
| T_l | **SHA-512** | **PK.seed (32 B)** ‖ 0^96 ‖ ADRSc ‖ … | **yes** (WOTS public-key compression) |
| H_msg, MGF1 | SHA-512 | R (randomizer) | no (signing only) |
| PRF_msg | HMAC-SHA-512 | SK.prf ⊕ ipad / opad | no (signing only) |

Keygen (`slh_keygen_internal` → `xmss_node` → `wots_pk_gen`, H) issues only H and T_l SHA-512 messages. **Every one of them begins with the 32-byte PK.seed.** Each BQS prefix (≤ 18 bytes) lies entirely within that PK.seed.
