# SPHINCS+ / SLH-DSA Proof Applicability (F-54)

| Question | Finding | Class |
|---|---|---|
| Does a tight EUF-CMA proof exist for the SPHINCS+ construction? | The 2022/346 abstract states one was recovered after the 2020 flaw, with a factor-w loss (w = 16 → about 4 bits on the bound) | UPSTREAM CLAIM (abstract only) |
| Exact theorem, assumptions (PRF, TCR/SM-TCR, SM-DT-SPR, undetectability …), coefficients | **Not read** (PDF unreachable) | UNVERIFIED |
| Does it cover quantum adversaries / QROM? | Not stated on the abstract page. The paper also gives "quantum query complexity lower bounds for generic attacks" on hash properties, which suggests a quantum generic analysis but does not establish a full QROM EUF-CMA theorem for the SHA2 instantiation | UNVERIFIED |
| Quantum signing queries | Not covered by our model (classical signing oracle only) | definition |
| 2024/910 (EasyCrypt) | Formalises the 2022 proof. The page does not state quantum or QROM coverage, so we **do not** treat it as a QROM theorem. EasyCrypt reasoning is classical unless a quantum extension is stated | UNVERIFIED / not assumed |
| Applicability to the FIPS 205 SHA2 cat-5 instantiation | The proof is stated for tweakable hash functions. Whether the FIPS 205 SHA2 constructions (F/PRF on SHA-256 with seed padding; H/T on SHA-512) satisfy the required properties at the claimed level is a separate assumption. FIPS changed H, T, H_msg and PRF_msg to SHA-512 after cat-5 weaknesses (App. A) | STATIC + UNVERIFIED |
| Domain separation | FIPS context M′ framing, BQS context string, BQSAM magic/version/domain | STATIC |

**Consequence.** No concrete, verified quantum lower bound (G) for SLH-DSA-SHA2-256s EUF-CMA is available to this checkpoint. The signature term of every composition is **NE**.
