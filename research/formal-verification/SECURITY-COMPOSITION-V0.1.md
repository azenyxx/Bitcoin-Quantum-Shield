# Security Composition v0.1

All terms are upper bounds on success probability at Q = 2^128, in the same oracle accounting. Acceptance requires the sum to be **strictly below ½**.

- **A1:** ε_OPEN (PO-H320-005) + ε_DS (PO-H320-006; candidate ≤ 3T·2^-128) + ε_KEY (PO-KEY-001) + ε_LEAK (PO-LEAK-001) + ε_OTHER (PO-IMPL-*).
- **A2:** ε_SIG(Q, q_s) (PO-SIG-001) + ε_BIND (PO-BIND-002) + ε_OPEN′ (the commitment after disclosure is no longer protective, so this term is not used) + ε_OTHER.
- **A3:** A2 with q_s per key. The FORS covering term (PO-FORS-001) is a component, not the whole of ε_SIG.
- **A4:** A2/A3 summed over the shared keys or roots.

Unknown terms are **UNKNOWN**, never zero. Implementation deviation (ε_OTHER) is reported separately from cryptographic terms and is not assumed negligible.
