# Third-Party Notices

The MIT [LICENSE](../LICENSE) applies **only** to BQS-owned material, per the [Owner attestation](public/OWNER-ATTESTATION-B2.md). Third-party material keeps its original terms and is **not** relicensed.

## 1. NIST ACVP test vectors
- **File:** [tests/native/acvp/sigver_sha2_128s_256s.json](../tests/native/acvp/sigver_sha2_128s_256s.json) (sha256 d496422a…656e).
- **Source:** the National Institute of Standards and Technology (NIST), ACVP-Server repository (https://github.com/usnistgov/ACVP-Server), commit c719d09ba78c58c8a2083f0967c23fafb2e088bc, file `gen-val/json-files/SLH-DSA-sigVer-FIPS205/internalProjection.json` (sha256 fc63f0985992bad1e68d24a74b3eec2b82199b4a94b06ba7195b61c44ec092d0, re-verified against a fetch of that commit in CP8E-R2: [evidence](../evidence/checkpoints/cp8e-r2/acvp_verification.txt)).
- **Modification notice:** BQS **changed** the material. It extracted the subset of 56 sigVer test cases for SLH-DSA-SHA2-128s and SLH-DSA-SHA2-256s (pure and none pre-hash, as stated in the file's `provenance` field), re-serialized it as JSON, and added a `provenance` object. Done during BQS checkpoint CP5 (first committed: 037fb13 2026-12-03). Test values are otherwise unaltered.
- **Endorsement:** NIST is acknowledged as the source of the original data. **No NIST certification, validation or endorsement of BQS is claimed.**
- **Upstream notice, reproduced in full from the README "License" section at the pinned commit:**

> ## License 
> 
> NIST-developed software is provided by NIST as a public service. You may use, copy, and distribute copies of the software in any medium, provided that you keep intact this entire notice. You may improve, modify, and create derivative works of the software or any portion of the software, and you may copy and distribute such modifications or works. Modified works should carry a notice stating that you changed the software and should note the date and nature of any such change. Please explicitly acknowledge the National Institute of Standards and Technology as the source of the software. 
> 
> NIST-developed software is expressly provided "AS IS." NIST MAKES NO WARRANTY OF ANY KIND, EXPRESS, IMPLIED, IN FACT, OR ARISING BY OPERATION OF LAW, INCLUDING, WITHOUT LIMITATION, THE IMPLIED WARRANTY OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE, NON-INFRINGEMENT, AND DATA ACCURACY. NIST NEITHER REPRESENTS NOR WARRANTS THAT THE OPERATION OF THE SOFTWARE WILL BE UNINTERRUPTED OR ERROR-FREE, OR THAT ANY DEFECTS WILL BE CORRECTED. NIST DOES NOT WARRANT OR MAKE ANY REPRESENTATIONS REGARDING THE USE OF THE SOFTWARE OR THE RESULTS THEREOF, INCLUDING BUT NOT LIMITED TO THE CORRECTNESS, ACCURACY, RELIABILITY, OR USEFULNESS OF THE SOFTWARE.
> 
> You are solely responsible for determining the appropriateness of using and distributing the software and you assume all risks associated with its use, including but not limited to the risks and costs of program errors, compliance with applicable laws, damage to or loss of data, programs or equipment, and the unavailability or interruption of operation. This software is not intended to be used in any situation where a failure could cause risk of injury or damage to property. The software developed by NIST employees is not subject to copyright protection within the United States.

## 2. Bitcoin Core
Covers the three distributed patch files below, which contain Bitcoin Core source context and modifications of it:
- [scripts/native_harness/interpreter-bqs-cp6.patch](../scripts/native_harness/interpreter-bqs-cp6.patch)
- [scripts/native_harness/interpreter-bqs-cp8a.patch](../scripts/native_harness/interpreter-bqs-cp8a.patch)
- [scripts/l4/bitcoin-core-v32.1-bqs-cp8b.patch](../scripts/l4/bitcoin-core-v32.1-bqs-cp8b.patch)

Source: Bitcoin Core v32.1, commit f0de87f040621468b956f01f526a43a010310501. The notice below is the complete `COPYING` file of that checkout (sha256 b028769f3852a9368ab10bd754ff01ebb741f84a2fa658c9aff82a631bc6ecfc), reproduced verbatim:

```
The MIT License (MIT)

Copyright (c) 2009-2026 The Bitcoin Core developers
Copyright (c) 2009-2026 Bitcoin Developers

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in
all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN
THE SOFTWARE.
```

## 3. Fireblocks PQB (referenced, not included)
- The BQS baseline research references fireblocks-labs/pqb at commit e99da3d2ed5d7e248bfdadb6f935ca837214572d.
- No PQB source is included in this package. `reference/python/` contains independent recomputations, and mainnet transaction data is public blockchain data.
- Attribution: PQB is the work of Fireblocks Ltd. Its license notice from the pinned checkout is reproduced verbatim:

```
MIT License

Copyright (c) 2026 Fireblocks Ltd.

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.

---

Third-party components keep their own licences; see THIRD_PARTY_NOTICES.md. In particular,
pqb/src/pqb/_research/_vendor/test_framework/ is copied verbatim from Bitcoin Core
(https://github.com/bitcoin/bitcoin) and is distributed under Bitcoin Core's MIT licence.
```

## 4. Other
- **Rust crates (79 in Cargo.lock):** not redistributed. Licenses are listed in [docs/release/DEPENDENCY-INVENTORY.md](release/DEPENDENCY-INVENTORY.md).
- **FIPS 204/205 and the cited papers:** referenced by citation only.
- **[docs/report/](https://github.com/azenyxx/Bitcoin-Quantum-Shield/tree/f5dfa7a77b8917d72b873947d343516db4eb9e94/docs/report):** supplied by the Owner's supervisor package. It is BQS material covered by the [Owner attestation](public/OWNER-ATTESTATION-B2.md).
