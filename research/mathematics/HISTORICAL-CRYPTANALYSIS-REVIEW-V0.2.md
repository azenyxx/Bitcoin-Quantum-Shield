# Historical Cryptanalysis Review v0.2 (ePrint 2022/1061)

**Attack** (Perlner–Kelsey–Cooper; PARTIAL source):
- Merkle–Damgård herding (diamond structure) against the round-3 WOTS+ public-key compression T_l. Under SHA-256 that function is a 35-compression multi-block input.
- Affects category-5 SHA-256 parameter sets, 256s and 256f, simple and robust. Category 3 is open per the paper.
- Cost about 2^217.4 classical compression calls, roughly 40 bits below the claimed 256.
- No quantum figure is given.
- The paper notes that the attacks would fail against a random oracle.

| Function in frozen 256s | Hash used | Classification | Conditions / reason |
|---|---|---|---|
| T_l (WOTS pk, FORS roots) | SHA-512 (fix of 2022/1061 §6, FIPS 205) | **NOT APPLICABLE UNDER STATED CONDITIONS** | The attack needs a 256-bit MD chaining value across many blocks. T_l now uses SHA-512 (512-bit chaining state) truncated to 256 bits. The paper only says the tweak "appears to block" the attack; no proof is given |
| H, H_msg, PRF_msg | SHA-512 / HMAC-SHA-512 | NOT APPLICABLE UNDER STATED CONDITIONS | Same reasoning; not the attacked function |
| F, PRF | **SHA-256** | **OPEN** (residual) | The paper (§6) flags SHA-256 use in F and PRF at category 5 as an open question. Derived: each call is 1 compression after a key-fixed PK.seed block, so there is no multi-block herding surface; the fixed-prefix midstate is shared per key |
| Overall attack against frozen SLH-DSA-SHA2-256s | n/a | **NOT APPLICABLE UNDER STATED CONDITIONS** (attack as published) | Implementation conforms to FIPS 205 SHA2-L35 (source review plus 56 ACVP vectors) |

**BQS relevance.** The attack is classical at about 2^217, far above the 128 target. Its implication for BQS is that **SHA-256 in F and PRF is an un-idealized dependency**. The F and PRF terms in the HK22/2024/910 bounds rest on the assumption that one-block SHA-256 behaves ideally under tweaks. That assumption is not proven.
