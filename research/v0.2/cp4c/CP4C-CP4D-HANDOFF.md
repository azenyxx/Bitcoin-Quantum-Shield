# CP4C → CP4D (A3 adaptive signing) conditional handoff
**Proceed independently** (no established A2 result needed):
- CP5: A1 entropy policy, T2-DUP, O-CP4C-HID1 groundwork.
- CP6: transaction binding (PO-BIND-001…003, AMB-5/8/9, F-V02-051).
- CP7: key-generation implementation enforcing A-SEED-IND.
- CP9: formalization of this specification and L-COV.

**Require established A2 results:** CP10 (end-to-end composition) and the numerical parts of CP4D and CP4E.

**CP4D can do conditionally:**
- Specify the A3 experiment (resolving AMB-7: the A2/A3 boundary).
- Extend A-SIG to A-SIG(ε_sig, Q, q_s, U).
- Document ITSR/PRF_msg dependencies (O-CP4A-DS2/DS3) and FORS signing-budget conditions (PO-FORS-001, conditional).

**Blocked in CP4D:** numerical A3 qualification (A-SIG unresolved; A2 composition terms symbolic).

**Readiness: CONDITIONAL.** It is recommended that CP4D be scoped like this checkpoint: formal specification and an assumption register, with no new quantitative bounds.
