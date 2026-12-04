# Historical Cryptanalysis Review: ePrint 2022/1061

- **Claim (abstract).** The SHA-256 instantiation of SPHINCS+ lacked DM-SPR at category 5 for several submitted parameter sets. An attack through WOTS+ public keys gives complete forgeries about 40 bits below the claimed classical security.
- **Relevant change in FIPS 205** (App. A, tool-extracted): SHA-256 was replaced by SHA-512 in H_msg, PRF_msg, H and T_ℓ for categories 3/5, explicitly because of weaknesses found when using SHA-256 for category 5.
- **Equivalence not established.**
  - We did not read the attack details, so we **cannot** state precisely which function(s) the attack used, nor prove that the remaining SHA-256 uses (F, PRF) are unaffected.
  - F has a fixed short input (64-byte padded seed block + ADRSc + n-byte message), which differs structurally from multi-block T_ℓ compression. That observation is STATIC and not a proof.
- **Verdict.** The historical attack is **not shown to apply** to the FIPS 205 SHA2-256s instantiation, and residual applicability is **NOT EXCLUDED** by this checkpoint (OPEN).
