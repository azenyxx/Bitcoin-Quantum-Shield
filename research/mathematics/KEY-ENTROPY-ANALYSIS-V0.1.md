# Key-Entropy Analysis v0.1 (F-116, F-120)

## Implementation fact (supervisor-verified; reconfirmed at crates/bqs-pqcrypto/src/lib.rs:66–70)
`keygen_from_seeds` takes SK.seed, SK.prf and PK.seed, checks their lengths, and generates **no** randomness. Fixture keys come from public synthetic labels. That is appropriate for fixtures and **not** a production vulnerability. **No production entropy source exists.**

## Seed roles
| Seed | Public-key construction | Secret signing material | Signature randomization | In the commitment | Key recovery | A1 relevance |
|---|---|---|---|---|---|---|
| SK.seed | determines PK.root (with PK.seed) | all WOTS+/FORS secrets | — | via PK.root | the secret to recover | **yes** |
| PK.seed | public half of pk; tweak for all hashes | — | — | directly (leaf contains pk) | public after disclosure (A2) | **yes** (hidden in A1) |
| SK.prf | — | — | R = PRF_msg(SK.prf, opt_rand, M) | no | not needed to forge | **no** (A1 has no signatures). Matters in A2+ |

The A1 key-search event E_KEY needs a candidate (SK.seed, PK.seed) whose derived root matches. The relevant quantity is the **joint conditional min-entropy** s = H∞(SK.seed, PK.seed | public info, metadata). It is **not** the sum of output lengths (768 bits), and SK.prf does not count.

Kinds of strength that must not be conflated:
- **Output length:** 256 bits per seed.
- **Min-entropy:** information-theoretic unpredictability.
- **Computational pseudorandomness:** DRBG output under its own assumption.
- **RBG security strength:** at most 256 bits for approved DRBGs. FIPS 205 requires ≥ 8n = 256 (p. 9). This is a claim about the generator, not about joint min-entropy.
- **Secret-key recovery vs public-key recovery:** pk recovery in A1 is an E_OPEN-type event.

## Seed search (idealized Grover, success ½): log2 iterations = (s − log2 T_c)/2 + log2(π/8)
| s | T_c = 1 | 2^10 | 2^20 | 2^30 | 2^40 |
|---|---|---|---|---|---|
| 256 | **126.65** | 121.65 | 116.65 | 111.65 | **106.65** |
| 259 | 128.15 | 123.15 | 118.15 | 113.15 | 108.15 |
| 288 | 142.65 | 137.65 | 132.65 | 127.65 | 122.65 |
| 320 | 158.65 | 153.65 | 148.65 | 143.65 | 138.65 |
| 384 | 190.65 | 185.65 | 180.65 | 175.65 | 170.65 |
| 512 | 254.65 | 249.65 | 244.65 | 239.65 | 234.65 |

**Requirement.** For ≥ 128 iterations: s ≥ 258.697 + log2 T_c (success ½), or s ≥ 260.937 + log2 T_c (success ⅛, budget allocation). At T_c = 2^40 that is 298.697 and 300.937.

**When T_c > 1 (a common searchable domain).**
- It applies when one candidate seed can be checked against all targets at once: a public derivation function, no unpredictable per-target input, shared or reused master seeds, or a predictable wallet-wide derivation.
- It does **not** apply to independent derivation domains, where each target carries its own unpredictable input. There a query tests one (candidate, target) pair and the single-target figure holds per target (idealized).
- Related keys and predictable metadata lower s through conditioning.
- Quantum-accessible side information is **not covered**.

## Generation policies
| Policy | Joint H∞(SK.seed, PK.seed) | A1 seed-search status |
|---|---|---|
| 1. One 256-bit master seed, all three derived | ≤ 256 | **BELOW REQUIREMENTS**: 126.65 single target; 106.65 at T_c = 2^40 |
| 2. A wider independent master seed (s bits, domain-separated derivation) | s | Meets the requirement if s ≥ 258.7 + log2 T_c, e.g. s ≥ 299 at T_c = 2^40 (320 → 138.65) |
| 3. Independently generated SK.seed and PK.seed (≥ 256 bits each) | up to 512, if truly independent sources | Meets it, if the sources are independent. If both come from one 256-bit-strength DRBG instantiation, s is effectively bounded by that instantiation's entropy input |
| 4. Domain-separated deterministic derivation from a master M with per-key labels | H∞(M \| labels) | Labels give separation, not entropy. Common domain over every key derived from M (and across wallets if the labels are predictable) |
| 5. Production RBG (SP 800-90 family) with entropy input of e bits of min-entropy | computational | Needs e ≥ 258.7 + log2 T_c **and** the assumption that DRBG output is indistinguishable from uniform against 2^128 quantum queries. The 256-bit RBG strength alone does not establish this: **OPEN** |

## Future entropy-source and lifecycle specification (conceptual; not implemented)
- Fresh, independent key generation per UTXO commitment.
- Joint min-entropy H∞(SK.seed, PK.seed | public, metadata) ≥ 299 bits for the T_c ≤ 2^40 regime (≥ 301 if the ⅛ budget is used). Wider master seeds (≥ 320 bits) are recommended.
- No reuse of master seeds across wallets.
- Per-key derivation labels kept secret or unpredictable when a shared master is used.
- SK.prf generated independently (it matters only from A2 on).
- Entropy-source health tests and documented min-entropy (SP 800-90B-style). Backups encrypted and never exposing leaf data.

**Verdict, A1 entropy model: CONDITIONALLY QUALIFIED as a specification** (policies 2, 3 and 5 under the stated min-entropy, independence and DRBG assumptions; idealized search model). Policy 1 is **BELOW REQUIREMENTS**. The **implementation evidence is OPEN** (no production generator).
