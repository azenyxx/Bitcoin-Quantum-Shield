# Candidate ideal generation contract
SP-1. For each eligible generation, draw fresh uniform 256-bit candidate PK.seed values and an independent uniform 256-bit SK.seed. The latter can be drawn once after admission, since admission ignores it.

SP-2. All proposal tapes across events are mutually independent before admission. Use only the historical PK.seed uniqueness exception; admitted PK.seed values are dependent. No common deterministic master is part of this ideal law.

SP-3. Generate SK.prf separately under its own >=256-bit secrecy requirement. Its signing role contributes no leaf entropy.

SP-4. Require the joint raw randomness independent of initial auxiliary data and keygen/commitment oracles. Later public observations require separate conditioning or simulation. Never expose registry entries or rejected values in auxiliary data without accounting for leakage.

SP-5. In the profile below the sole rejection predicate is membership of proposed PK.seed in the authoritative reservation set. It never tests oracle outputs. Stop at the first success or at the fixed positive cap A. Keep the abort outcome. Any further seed-only filter requires its own acceptance law and CP2F predictability inflation (at most 1/(1−δ) under the stated conditional rejection bound).

SP-6. Use FINALIZATION-004 I1–I7 and additionally disjoint subtree ownership, complete exposure observation, authenticated durable global registry and unique immutable object-to-position assignment. Retain reservations after retirement and across all devices, restores and forests in scope.
 
Let N=2^256, fix 0≤K≤N generations and A≥1 attempts per generation. Fix their schedule independently of seed values and oracle outputs. The authority serializes claims against its current head. Admission commits object ID, occurrence ID and seed reservation together, before external visibility. Conflicts, malformed inputs and uncertain provenance cannot publish a leaf. Restore requires authenticated agreement with the authoritative journal; stale or ambiguous heads block progress. An exhausted event terminates this experiment. A caller cannot discard an abort and restart within the same budget.
 
At j occupied values, each independent proposal hits the set with probability j/N. Hence failure is f_j=(j/N)^A. For each unused x the unconditional probability of admitting x at this stage is the sum from t=0 to A−1 of (j/N)^t/N, equal to (1−f_j)/(N−j). This law is identical for all prefixes of length j up to relabeling. Multiplying conditional transition probabilities gives completion C=product over j=0..K−1 of (1−f_j). Each ordered distinct K-tuple has mass C/(N)_K; the failure mass is 1−C, at most sum f_j. For K=0 the empty product is one. On completion the tuple is uniform without replacement. This conditional law uses the fact that future completion depends only on registry size. A value-dependent schedule or public transcript requires a new proof. Independent SK.seed values keep their product law because the completion indicator depends only on PK.seed proposals.
 
Distinct admitted PK.seed values occupy distinct fixed 32-byte fields in the historical leaf encoding. Equality of serialized leaves implies equality of that field, contradicting the registry invariant. The empty registry is unique initially; atomic insertion checks absence and no transition releases or rewinds reservations. This proves uniqueness on every admitted prefix, including prefixes before abort, under the trusted registry hypothesis.
 
Source replacement requires joint statistical distance ε on the entire tape and auxiliary view, yielding additive ε for any unconditioned event by data processing. For quantum side information a suitable joint trace-distance bound is needed. A computational source needs a budgeted distinguisher reduction including oracle access; deterministic expansion and health tests prove neither condition. Conditional entropy alone does not imply a uniform tape.
