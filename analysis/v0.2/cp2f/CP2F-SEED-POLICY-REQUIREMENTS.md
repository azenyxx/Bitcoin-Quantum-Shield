# CP2F — Seed-policy requirements (specification only; not implemented)

## Normative assumption A-SEED-IND (independent-seed model)
| Rule | Requirement |
|---|---|
| SP-1 | Per key i: SK.seed_i and PK.seed_i are each uniform on {0,1}^256 and mutually independent. |
| SP-2 | Across keys: the family {(SK.seed_i, PK.seed_i)} is mutually independent. The only permitted dependence is uniqueness rejection of PK.seed, which gives without-replacement sampling (CP2E §7, marginals unchanged). No derivation of one key's seeds from another's or from a shared master seed is allowed (model B is excluded). |
| SP-3 | SK.prf is generated separately and is ≥ 256-bit secret under its own requirements (signing-time PRF_msg, A2+). It is **not** counted in leaf entropy and is not needed by the A1 commitment bound. |
| SP-4 | All seed randomness is independent of SHA-256, of SHA-512 (in particular of the commitment oracles H_L and H_B) and of admissible initial auxiliary data r₀. |
| SP-5 | Retry or rejection predicates depend only on fresh seed bits, never on oracle outputs such as roots or leaf hashes. With at most A attempts and per-attempt rejection probability ≤ δ, predictability is multiplied by ≤ 1/(1−δ) and δ^A is added (CP2D addendum, F-V02-022). |
| SP-6 | Lifecycle profile: one key per leaf, no key in two leaves or forests, no shared subtrees, and no disclosure of seeds, public keys, leaves or paths before the spend (R1–R3; pre-disclosure). |

## Four distinct levels
These levels must not be equated.
1. **Mathematical ideal-seed assumption.** A-SEED-IND as above. This is what CP2E and CP2F use.
2. **Computational pseudorandomness.** A DRBG or CSPRNG output is computationally indistinguishable from uniform. That does **not** imply level 1 or level 3.
3. **Information-theoretic conditional entropy.** A DRBG seeded with e bits of entropy yields, across all its outputs, at most e bits of conditional min-entropy. One 256-bit-strength instantiation feeding many keys is therefore model-B-like information-theoretically.
4. **Implementation assurance.** Evidence that the deployed code, entropy source and process meet level 1, 2 or 3. None exists: `keygen_from_seeds` takes caller-supplied seeds and enforces nothing (F-V02-027, F-116, F-125).

An approved RBG, or repeated operating-system RNG calls, does **not** by itself establish A-SEED-IND. OS RNG calls are outputs of one DRBG state.

## Obligations if a real generator replaces ideal seeds
- **O-SEED-DRBG (computational reduction).** Pr_real ≤ Pr_ideal + Adv^{dist}_{DRBG}(D), where D runs the **entire** EXP-H320: adversary, honest keygen, forest and verifier, with ≤ Q + L·C + 33 oracle queries. For seed state of at most 256 bits, bounding Adv^{dist} at Q = 2^128 runs into the same obstruction as model B (CP2E §6; F-126). **Open.**
- **O-SEED-DOM (oracle separation).** If the DRBG is built on SHA-256 or SHA-512 (Hash_DRBG, HMAC_DRBG), its calls share the random oracle. A domain-separation argument (DS3-style) is required before SP-4 can hold. **Open.**
- **O-SEED-STAT (statistical term).** If the source is only δ-close to uniform, add δ_total (summed over the 512·K output bits' joint distance). **Open.**
- **O-ENT-SRC (production entropy source).** A qualified source with an entropy assessment of ≥ 512 bits of fresh conditional min-entropy per key, or a proven computational alternative under O-SEED-DRBG. **Open.**

## Implementation proposal (for separate Owner authorization; not implemented)
1. A wallet-layer function `generate_key_independent(src)` that takes two separate 32-byte draws from a qualified source for SK.seed and PK.seed, plus a third for SK.prf. It would call the unchanged `keygen_from_seeds`, so there is no cryptographic source or format change.
2. Forbid deterministic or master-seed derivation in the qualified profile. Optionally keep a PK.seed uniqueness check, rejecting on duplicate (seed-only predicate).
3. A lifecycle guard that refuses key reuse across leaves or forests and records disclosure state.
4. An entropy-source assessment plan with health tests, and a written O-SEED-DRBG / O-SEED-DOM analysis before any production claim.
