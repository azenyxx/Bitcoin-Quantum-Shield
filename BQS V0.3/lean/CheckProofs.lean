import BQSLifecycle

-- existing eight (ENGINEERING-008, verified)
#print axioms BQS.Lifecycle.apply_head
#print axioms BQS.Lifecycle.apply_error
#print axioms BQS.Lifecycle.canon_states
#print axioms BQS.Lifecycle.table_agreement
#print axioms BQS.Lifecycle.table_cells
#print axioms BQS.Lifecycle.replay_deterministic
#print axioms BQS.Lifecycle.replay_snoc
#print axioms BQS.Lifecycle.wf_empty
-- ENGINEERING-018 candidates (UNCHECKED until this file runs)
#print axioms BQS.Lifecycle.S1_replayHead_holds
#print axioms BQS.Lifecycle.S5_ownerPreserved_holds
#print axioms BQS.Lifecycle.S6_monotone_holds
#print axioms BQS.Lifecycle.S6_contested_holds
#print axioms BQS.Lifecycle.S7_terminal_holds
#print axioms BQS.Lifecycle.S8_wfPreserved_holds
#print axioms BQS.Lifecycle.S8_reachableWF_holds
