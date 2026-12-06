# CP4 integrated assessment (CP4A–CP4E)
| Area | Status |
|---|---|
| Signature feasibility (SLH-DSA-SHA2-256s) | **KEEP-CONDITIONAL** (CP4B; supersedes the CP4A change-candidate recommendation). Proof insufficiency, not a proven limitation |
| Quantitative proof limitations | Every evaluated published bound is vacuous at 2^128. Ceilings: 2^119.407 (½) and 2^117.413 (⅛) for the published explicit terms; limiting term w·SM-UD. 2026/632 removes SM-DSPR but keeps w·SM-UD, ITSR and PRF |
| A2 formal specification | Documented (CP4C); AMB-1…9; L-COV PROPOSED |
| A3 formal specification | Documented (CP4D); AMB-10…16; L-COV-A3 and P-REL PROPOSED |
| A4 formal specification | Documented (CP4E); AMB-17…22; L-COV-A4 PROPOSED; population and reuse model |
| Unresolved cryptographic assumptions | A-SIG(-A3/-A4); ITSR; PRF/PRF_msg; DS1–3; BIND1/BIND2; HID1; RO1; T2-DUP; F-126 |
| Unresolved canonical ambiguities | AMB-1…22; the key item is AMB-2 (W-OBJ versus W-DEF) |
| Architecture decision | KEEP-CONDITIONAL; Owner decision pending; no change authorized |
| Final qualification blockers | (1) No signature-term bound at 2^128 (A-SIG). (2) Post-disclosure binding and hidden-leaf theorems (BIND1/2, HID1). (3) Authorization-semantics decisions (AMB-2/10/11, CP6). (4) T2-DUP and A-ENT generality (CP5). (5) Machine-checked proofs: 0 |

**Statuses:** A2–A4 cryptographic and numerical qualification **NOT ESTABLISHED**. Documentation acceptance is not qualification. **QSEC128-NOT-ESTABLISHED.**
