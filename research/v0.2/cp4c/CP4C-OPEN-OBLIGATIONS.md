# CP4C-local obligation register (the canonical registry is unchanged)
| ID | Statement (short) | Status | Needed for | Roadmap |
|---|---|---|---|---|
| L-COV | Win ⊆ E_OPEN ∪ E_HID ∪ E_SIG ∪ E_MSG (CP4C §2) | PROPOSED | A2 composition | CP4C follow-up / CP10 |
| O-CP4B-BIND1 | Post-disclosure binding of the H320 opening with leaf/path disclosed | OPEN | Pr[E_OPEN] | A2 |
| O-CP4C-HID1 | Re-establish hidden-leaf entropy and independence under A2 disclosures before reusing A1-R | OPEN (new) | Pr[E_HID] | A2 / CP5 |
| PO-H320-003/004/005 | Hidden-input preimage, depth-32 extension, any-target combination | OPEN | E_OPEN, E_HID | A2 |
| O-CP4A-DS1 | Disjointness/independence of H_msg/MGF1, ADRS-tweaked and H320 input sets under the shared H_512 | OPEN | δ_SIM | A2 |
| O-CP4A-DS2 | HMAC-SHA-512 PRF security with a shared compression oracle | OPEN | δ_SIM, A-SIG | A2 / A3 |
| O-CP4A-DS3 | Adaptive ITSR for H_msg | OPEN | A-SIG(q_s) | CP4D |
| PO-A2-001 | Adv_A2(2^128) < ½ | OPEN | Profile A2 | CP4C+ |
| PO-BIND-001 | BQSAM v2 serialization injectivity | CANDIDATE | E_MSG | CP6 |
| PO-BIND-002 | Digest-level binding of txctx at 2^128 | OPEN | E_MSG | CP6 |
| PO-BIND-003 | Chain / consensus-domain binding | OPEN | AMB-9 | CP6 |
| PO-SIG-001…004 | SLH-DSA quantum EUF-CMA; ITSR; DSPR; SHA-2 instantiation | OPEN | A-SIG | — |
| PO-SIG-005 | Classical machine-checked SPHINCS+ reduction | CITED-THEOREM | A-SIG (structure) | — |
| A-SIG | Signature assumption (CP4C §4) | UNRESOLVED | E_SIG | — |
| F-126 | Iterations versus queries versus reversible evaluations | OPEN | All quantitative terms | — |
| F-V02-047 | Primitive-oracle query conversion unproved | OPEN, carried | U3 | — |
| F-V02-048 | Proof-expression bounds ≠ actual adversarial success | Acknowledged; CP4C assigns no values | All | — |
| F-V02-049 | Public-parameter space |P| = 2^256 (CP4B) needs justification | OPEN, carried | A-SIG evidence | — |
| F-V02-050 | Numerical tests must compute criteria, not assert outcomes (CP4B E2 hard-coded acceptance flags) | OPEN, carried; no numerical test in CP4C | Future scripts | — |
| F-V02-051 | Serialization injectivity ≠ hash-level injectivity | Documented (spec §9); OPEN | E_MSG | CP6 |
| AMB-1…9 | Specification ambiguities (spec §8) | OPEN | L-COV | Owner / supervisor |
