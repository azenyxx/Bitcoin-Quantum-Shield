# BQS-001 / CP8D-A-R2 — CHECKPOINT REPORT

**STATUS: RESEARCH PASS** (gate decided; QSEC128 not required).

**QSEC VERDICT: QSEC128-NOT-ESTABLISHED** (system level).

1. **Resources.** The percentage cannot be measured. Wall time about 339 s of commands. Tool calls: 2 web reads + 4 shell + 1 delivery = 7 of 8. No subagents, no spend.
2. **Baseline.** Archive ad87247e…34af OK; HEAD 0aa6078; clean tree. Frozen sources 0 diff.
3. **Sources.**
   - FIPS 205 read is PARTIAL: truncated before Table 2 and §11; obtained p. 9 (pk = 2n, RBG ≥ 8n), p. 35 (H_msg inputs), p. 36 (signature length formula) and pp. 37–38.
   - Table 2, §11.2.2, the p. 44 message-bound text, HK22 Lemma 3/Thm 3, 2024/910 Thm 4 and Dubhashi–Ranjan are supervisor-verified.
   - FIPS 204 landing page: final, 13 Aug 2024; ML-DSA-87 sizes NOT PRESENT, so general-knowledge figures are labelled [G].
   - SP 800-230 not accessed. No hashes fabricated.
4. **F-112.** RESOLVED. v4 defect and the supervisor's figures reproduced (5 values, 11 failing selections). v5 certified bounds; q = 2^64: −249.44, 123.37 iterations; q = 2^16: −336.13, 166.72 (CONDITIONAL model).
5. **F-113 / F-114 / F-115.** Addressed. Message-binding is not required for v0.1. The "126.65 floor" and the global multi-user statements are superseded with scoped wording.
6. **Candidate A.**
   - A1 is CONDITIONALLY ≥ 128 (H320 QROM, c ≤ 2^23 at T = 2^40, key entropy ≥ 259 bits).
   - A2, A3 and A4 (reused) are NOT ESTABLISHED.
   - New requirements: F-116 (key entropy), F-117 (QROM constant).
7. **Candidate B.** The isolated term needs n ≥ 288 (U = 1) or n ≥ 384 (U = 2^40). Non-standard, and signatures of 37–113 kB. REJECT UNDER STATED REQUIREMENTS.
8. **Candidates C and D.** SHAKE-256s, ML-DSA-87 and the composite are all DEFER. Composite security is Adv ≤ min(components), with no exponent addition.
9. **Primary recommendation.** RETAIN Native 320; next phase = A1 proof qualification (QROM constant, key-entropy verification, exposure-minimizing lifecycle). See ARCHITECTURAL-DECISION-MATRIX.md.
10. **Remaining obligations.**
    - Quantum EUF-CMA bound reaching ½ at no fewer than 2^128 queries (absent for every n = 256 standard).
    - ITSR/DSPR proofs.
    - QROM constant for H320.
    - Native key-entropy verification.
    - OTHER (implementation, consensus, L4).
    - CP8B-R1 (deferred).
11. **Archive.** BQS-CP8D-A-R2-source.tar.gz; SHA-256 in CP8D-A-R2-ARCHIVE.sha256 and the delivery message.
12. **Interpretation calls.**
    - μ is bounded by the exact (qp)^g/g! union bound instead of summing the binomial tail. This is more conservative and removes remainder numerics.
    - The A1 QROM bound form c·T·q²/2^320 is assumed with its constant unknown.
    - ML-DSA-87 sizes are general knowledge.
