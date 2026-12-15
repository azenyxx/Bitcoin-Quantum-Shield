# Induction on admitted history length
In the empty state all maps and event sets are empty, so each universal statement is vacuous and the head agrees with its empty prefix. For the successor step use the frame rule in the specification: only the transitions named below can write the relevant projection. Persist, backup and coordination may change references or authority but never replace H. Failed preconditions leave all projections unchanged; quarantine can only restrict eligibility. These arguments require atomicity, permanent tombstones, authentic identity and a nonforking head. I4 describes physical exposure only if observation is complete. I6 relies on authentic owner evidence and faithful message projection.
I1 Generation allocates unused identifiers in both sorts. Existing bindings are immutable. Thus the event-to-object map stays injective.

I2 The allocation ledger is a partial function from key to occurrence and an injection into occupied positions. Allocation checks both domains before atomic insertion. Retirement preserves reservations; thus it cannot enable a second allocation.

I3 Rehydration looks up the snapshot binding in the authoritative history. Restore never calls Generate or alters that map. Hence each restored object retains its original generation.

I4 Disclosure is existential over exposure events in the authoritative prefix. Append preserves every witness. Restoration cannot replace this prefix. Reorg and abandonment do not delete events.

I5 An accepted equal-head restore reconstructs the same projections under authentication and faithful decoding. Verified replay of a prefix reconstructs the current projections by deterministic folding. A stale or unverifiable prefix cannot become controlling. An untrusted local counter cannot distinguish two cloned histories.

I6 For every signature there is an earlier request at its exact key and tuple and an earlier owner approval at that tuple. The sole insertion rules check these predecessors, and append preserves their order. Approval alone inserts no signature.

I7 Qualification requires absence of unresolved conditions on the object and its dependencies. Insertions only accumulate uncertainty in this conservative model. No transition clears it, including retirement, restore and fresh generation of a different object.
