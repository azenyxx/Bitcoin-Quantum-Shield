# Lean 4.37.0 structural status

Eight primary theorems have archived axiom reports: apply_head, apply_error, canon_states, table_agreement, table_cells, replay_deterministic, replay_snoc, wf_empty. The ninth, S1_replayHead_holds, compiled in the corrected Replay module; the owner reported propext, Classical.choice and Quot.sound. No separate archived axiom log for S1.

Six primary candidates remain open: S5_ownerPreserved_holds, S6_monotone_holds, S6_contested_holds, S7_terminal_holds, S8_wfPreserved_holds, S8_reachableWF_holds. Corrected Replay and Common compile; Frame and WF fail. Full project build and checker fail. S4, serialization S9 and S10–S13 remain deferred. Lean Nat / Rust u64 correspondence remains a separate obligation.

The source tree is preserved unchanged; these results apply to abstract structural models, not a cryptographic proof.
