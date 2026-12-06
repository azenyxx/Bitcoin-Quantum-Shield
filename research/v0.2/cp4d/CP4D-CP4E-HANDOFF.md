# CP4D → CP4E (A4 multi-user and shared-key) conditional handoff
- **A3 specification status:** documented with 16 ambiguities. L-COV-A3 and P-REL PROPOSED. A-SIG-A3 UNRESOLVED.
- **Multi-user dependencies:** no published multi-user signature theorem (CP4B). Population counts U, T, L, trees, roots and UTXOs are separate (F-V02-053). Any-target versus fixed-target variants (OBJ 1.5).
- **Shared-key / shared-root assumptions:** OBJ A4 = A2/A3 with keys or roots shared across UTXOs. DEF S5 requires separate counting of keys, UTXOs, roots, revealed nodes and signatures. AMB-1 and AMB-12 must be fixed for shared keys.
- **Signing-budget accounting:** per-key q_s is canonical. Per-leaf, target and UTXO scopes are undefined (AMB-12). No global count is defined.
- **Unresolved authorization semantics:** AMB-2, AMB-5, AMB-8, AMB-10, AMB-11, AMB-16 (CP6).
- **Required evidence:** a multi-key A-SIG statement; adaptive binding with shared roots; hidden-leaf conditions under shared roots; R-QA overhead inventory.
- **Independent work possible:** A4 formal specification and population model; CP5 (entropy, T2-DUP); CP6 (binding semantics); CP7 (counter enforcement, A-ENT realization).
- **Numerical blockers:** A-SIG unresolved; every A2/A3 component term symbolic.
- **CP4E readiness: CONDITIONAL**, on the same specification-only scope as CP4C and CP4D.
