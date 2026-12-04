# QRES Model v0.2 (parameterized; no new numeric gate counts)

**Inputs.**
- O_f: oracle cost in logical gates, T-count, depth and qubits for f ∈ {SHA-256 compression, SHA-512 compression, F, H_msg, H320}
- Q: Grover iterations (from the QSEC tables)
- P: parallel instances
- M_T: membership-oracle cost for T targets

**Formulas (MATHEMATICALLY DERIVED, standard Grover accounting).**
- Iterations per instance with P-way parallel search: Q_P ≈ Q/√P. Total queries ≈ Q·√P, so **parallelism raises total work.**
- Depth ≈ Q_P · (depth(O_f) + depth(M_T) + depth(diffusion)).
- Gates ≈ P · Q_P · (gates(O_f)·2 [compute + uncompute] + gates(M_T) + O(n)).
- Logical qubits ≈ P · (qubits(O_f) + n_in + ancillae) + the QRAM size, if a multi-target membership oracle is QRAM-based.

**Status.**
- Numeric O_f for SHA-256 and SHA-512 requires primary circuit-resource papers, which were **not retrieved**. All QRES numbers are **NOT ESTABLISHED** in CP8D-A.
- The previous symbolic CP6 models are carried forward unchanged.
- No physical-hardware or fault-tolerance claims are made.
