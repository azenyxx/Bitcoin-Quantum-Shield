# Script-Cache Safety (F-73)

Pinned v32.1 facts (STATIC SOURCE REVIEW):
- `ValidationCache` seeds the script-execution-cache hasher with a fresh `GetRandHash()` nonce, written twice, for each process.
- `CheckInputScripts` derives each entry from `ScriptExecutionCacheHasher()` and then hashes transaction identity and flags. The cache is in memory only.

Implications and design:
1. **Experimental vs stock semantics.**
   - Entries never cross processes or binaries: the nonce is per process and nothing is persisted.
   - The experimental binary contains exactly one rule configuration (compile-time `BQS_NODE_MODE = 1`), so within one process every entry was produced under the same rule.
2. **Explicit rule identity.**
   - `BQS_RULE_ID` is written into the cache-key hasher. Any future build with a different rule string or profile yields disjoint keys, even if the nonce handling changes.
   - The historical reference profile is never enabled in the node, so there is no profile mixing.
3. **Cold vs warm equivalence.** NOT EXECUTED at node level (no binary). CP8A harness determinism results do not substitute for it. A cold/warm test is part of the Level-4 procedure.
