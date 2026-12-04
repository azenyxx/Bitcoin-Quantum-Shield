# Architectural Decision Matrix (CP8D-A-R2)

| Candidate | Security assumption | Supported threat scope | Best applicable security result | QSEC128 proof status | Quantum attack-model status | Signature overhead | Owner computation | Implementation complexity | Consensus implications | Remaining blockers | Disposition |
|---|---|---|---|---|---|---|---|---|---|---|---|
| **A Native 320** (SLH-DSA-SHA2-256s + H320, BQSAM v2) | H320 as QROM random oracle; SLH-DSA hash properties (ITSR/DSPR conj.) | single owner, honest trees, A1–A4 | **A1 conditional QSEC-50 ≥ 128** (pre-disclosure; QROM constant c ≤ 2^23 at T = 2^40; key entropy ≥ 259 bits); A2–A4 limited by the signature reduction (2^119.4) | A1 CONDITIONAL; A2–A4 NOT ESTABLISHED | query model defined; reduction below target after disclosure | 29,792 B sig; witness ≤ 33,000 B [M] | sign 595 ms, verify 0.67 ms [M] | implemented and frozen | experimental v3 witness (CONSENSUS-DELTA-V0.1) | signature quantum proof, QROM constant, key-entropy check, OTHER, CP8B-R1 | **RETAIN** |
| B Wider hash parameters | hypothetical width-n hash properties | — | isolated term ≥ 128 at n ≥ 288 / 384 (U = 1 / 2^40) | NOT ESTABLISHED (isolated term only) | unanalysed construction | 37–113 kB | unmeasured, higher | custom crypto (not authorized) | witness cap change | standardization, full proof | REJECT UNDER STATED REQUIREMENTS |
| C1 SLH-DSA-SHAKE-256s | same, with SHAKE256 | same as A | same as A; removes SHA-256 MD residual | as A | as A | same as A | unmeasured | dependency swap | none beyond A | same as A | DEFER |
| C2 ML-DSA-87 | MLWE/MSIS [G] | general | Category 5 claim (not QSEC) | NOT EXPRESSIBLE in query metric | lattice estimates | ~4.6 kB sig [G] | unmeasured (fast [G]) | new dependency | new verifier | metric, sizes unread | DEFER |
| D Composite SLH + ML-DSA | either component unforgeable | as A | Adv ≤ min(components) | NOT ESTABLISHED | inherits components | ~37 kB witness | ≈ A + ML-DSA | two schemes, two keys | witness cap change | both components' proofs | DEFER |

**Primary recommendation (exactly one): RETAIN Candidate A (BQS-320-HIGH) and direct the next phase to proof qualification of its pre-disclosure security (A1).** The next phase should:
- obtain the exact QROM preimage bound for H320 with constants;
- verify the min-entropy of Native key derivation;
- define an exposure-minimizing authorization lifecycle: one key per UTXO, no reuse, signing count bounded.

**Basis for the recommendation.**
- A1 is the only stage with a conditional argument reaching QSEC-50 ≥ 128, and that argument rests on the 320-bit commitment, which is the BQS design's own contribution.
- No standardized alternative improves the post-disclosure proof margin: every FIPS 205 profile is capped at n = 256, and ML-DSA cannot be expressed in the query metric.
- The wider and composite options need consensus-cap changes and offer no established gain.

**Explicitly not claimed.** No complete-system QSEC128. Post-disclosure authorization (mempool exposure) stays NOT ESTABLISHED under every candidate. No architecture change without Owner authorization.
