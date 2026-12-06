# CP4B → CP4C (A2 Security Qualification) handoff
- **Established signature-layer guarantee:** none at Q = 2^128. Only conditional ceilings (CP4B theorem doc).
- **Conditional assumptions:** A-RO-SHA256/512, A-TRUNC, A-SEED-IND, A-CLASSICAL-SIGN; ITSR, PRF, PRF_msg; openPRE p′; FIPS 205 transfer (PO-SIG-004).
- **Quantitative limitations:** published-route ceilings 2^119.407 (½) and 2^117.413 (⅛).
- **Post-disclosure binding:** O-CP4B-BIND1 (H320 opening binding with leaf and path disclosed); PO-BIND-001 (CANDIDATE), PO-BIND-002/003 (OPEN).
- **Defensive authorization proofs required:** EUF-CMA → unauthorized-tx win via injective BQSAM_v2 binding; signing-time domain separation O-CP4A-DS1–3; verifier conformance (E_OTHER).
- **Statuses (unchanged; no promotion):** PO-SIG-001 OPEN, 002 OPEN, 003 OPEN (possibly bypassed by the Cor. 10 route; unverified), 004 OPEN, 005 CITED-THEOREM; DS1–3 OPEN; F-126 OPEN.
- **Material blocker:** numerical A2 qualification needs a signature term ε_sig below its allocation, and none exists.
- **Readiness: CONDITIONAL.** CP4C can qualify the non-signature A2 components with the signature term carried as an explicit open assumption A-SIG(ε_sig). Numerical A2 qualification is BLOCKED until ε_sig is established. Proceeding in that form needs Owner confirmation.
