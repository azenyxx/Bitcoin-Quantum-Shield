# Bitcoin Core consensus verification (CP2)

## Provenance
- **Official binary: BLOCKED.** bitcoincore.org returns 403 through the sandbox proxy, so no official binary or SHA256SUMS could be obtained.
- **Substitute:** Bitcoin Core **v32.1** source (latest non-rc tag found; commit `f0de87f040621468b956f01f526a43a010310501`). `git verify-tag`: Good signature from fanquake, RSA key CFB16E21C950F67FA95E558F2EEB9F5CC09526C1. The key came from bitcoin-core/guix.sigs and is not web-of-trust certified.
- **Harness:** `scripts/core_harness/` links Core's own unmodified `script/interpreter.cpp`, `script.cpp`, `primitives/transaction.cpp`, `pubkey.cpp`, crypto and libsecp256k1 (recovery module). It calls `VerifyScript` with `MutableTransactionSignatureChecker`.
- **Build hashes (this environment):** bqs_harness `a07597f7…4c7b`, bqs_harness_trace `b3eba807…b459`.
- No bitcoind, regtest node or peers were started, so there is nothing to terminate (`pgrep bitcoind`: none).

## Pinned consensus references
```
Bitcoin Core v32.1 tag f0de87f040621468b956f01f526a43a010310501 (git verify-tag: Good signature, RSA key CFB16E21C950F67FA95E558F2EEB9F5CC09526C1, fanquake; key from bitcoin-core/guix.sigs builder-keys, not web-of-trust certified)
script.h:29:inline constexpr unsigned int MAX_SCRIPT_ELEMENT_SIZE = 520;
script.h:32:inline constexpr int MAX_OPS_PER_SCRIPT = 201;
script.h:35:inline constexpr int MAX_PUBKEYS_PER_MULTISIG = 20;
script.h:41:inline constexpr int MAX_SCRIPT_SIZE{10'000};
script.h:44:inline constexpr int MAX_STACK_SIZE = 1000;
script.h:566:        return (size() > 0 && *begin() == OP_RETURN) || (size() > MAX_SCRIPT_SIZE);
interpreter.cpp:239:int FindAndDelete(CScript& script, const CScript& b)
interpreter.cpp:333:    assert(sigversion == SigVersion::BASE || sigversion == SigVersion::WITNESS_V0);
interpreter.cpp:339:    if (sigversion == SigVersion::BASE) {
interpreter.cpp:340:        int found = FindAndDelete(scriptCode, CScript() << vchSig);
interpreter.cpp:341:        if (found > 0 && (flags & SCRIPT_VERIFY_CONST_SCRIPTCODE))
interpreter.cpp:428:    assert(sigversion == SigVersion::BASE || sigversion == SigVersion::WITNESS_V0 || sigversion == SigVersion::TAPSCRIPT);
interpreter.cpp:438:    if ((sigversion == SigVersion::BASE || sigversion == SigVersion::WITNESS_V0) && script.size() > MAX_SCRIPT_SIZE) {
interpreter.cpp:441:    int nOpCount = 0;
interpreter.cpp:460:            if (sigversion == SigVersion::BASE || sigversion == SigVersion::WITNESS_V0) {
interpreter.cpp:462:                if (opcode > OP_16 && ++nOpCount > MAX_OPS_PER_SCRIPT) {
interpreter.cpp:484:            // With SCRIPT_VERIFY_CONST_SCRIPTCODE, OP_CODESEPARATOR in non-segwit script is rejected even in an unexecuted branch
interpreter.cpp:485:            if (opcode == OP_CODESEPARATOR && sigversion == SigVersion::BASE && (flags & SCRIPT_VERIFY_CONST_SCRIPTCODE))
interpreter.cpp:486:                return set_error(serror, SCRIPT_ERR_OP_CODESEPARATOR);
interpreter.cpp:1058:                case OP_CODESEPARATOR:
interpreter.cpp:1060:                    // If SCRIPT_VERIFY_CONST_SCRIPTCODE flag is set, use of OP_CODESEPARATOR is rejected in pre-segwit
interpreter.cpp:1064:                    pbegincodehash = pc;
interpreter.cpp:1097:                    if (sigversion == SigVersion::BASE || sigversion == SigVersion::WITNESS_V0) return set_error(serror, SCRIPT_ERR_BAD_OPCODE);
interpreter.cpp:1118:                    if (sigversion == SigVersion::TAPSCRIPT) return set_error(serror, SCRIPT_ERR_TAPSCRIPT_CHECKMULTISIG);
interpreter.cpp:1129:                    nOpCount += nKeysCount;
interpreter.cpp:1130:                    if (nOpCount > MAX_OPS_PER_SCRIPT)
interpreter.cpp:1155:                        if (sigversion == SigVersion::BASE) {
interpreter.cpp:1156:                            int found = FindAndDelete(scriptCode, CScript() << vchSig);
interpreter.cpp:1157:                            if (found > 0 && (flags & SCRIPT_VERIFY_CONST_SCRIPTCODE))
interpreter.cpp:1281:    /** Serialize the passed scriptCode, skipping OP_CODESEPARATORs */
interpreter.cpp:1289:            if (opcode == OP_CODESEPARATOR)
interpreter.cpp:1295:            if (opcode == OP_CODESEPARATOR) {
```

## Categories (kept separate)
| Category | Done? | Detail |
|---|---|---|
| Exact published-fixture verification (script level, Core interpreter) | **YES** | Every lock/spend pair in the fixtures, matched by recomputed txid (all 8 explorer txids match their filenames) |
| Equivalent regtest reproduction (node) | NO | No bitcoind binary. A full node build was out of budget |
| Reduced-parameter reproduction | NO | Upstream reduced-grind tests need docker |
| Full-strength end-to-end | NO | Needs GPU grind; not authorised |

## Results: consensus flags (P2SH, DERSIG, CLTV, CSV, WITNESS, NULLDUMMY, TAPROOT) vs policy
| Spend (input) | Lock spk | Consensus | Standard | Standard − CONST_SCRIPTCODE | − also NULLFAIL |
|---|---|---|---|---|---|
| main 0b2b0ea1 (in 0) — PQB mainnet | 4,696 B | **VALID** | INVALID (undefined hashtype, STRICTENC) | INVALID (hashtype) | INVALID (hashtype) |
| regtest 32ddded6 (in 0) — PQB | 4,696 B | **VALID** | INVALID (sig found in scriptCode) | INVALID (CLEANSTACK) | INVALID (CLEANSTACK) |
| mara legacy-4887 d85acaef | 4,887 B | **VALID** | INVALID (hashtype) | INVALID | INVALID |
| mara legacy-4908 3b53187f | 4,908 B | **VALID** | INVALID (hashtype) | INVALID | INVALID |
| main 305a24ff (in 1) — 9,923 B (QSB-family label, unverified) | 9,923 B | **VALID** | INVALID (sig found in scriptCode) | INVALID (hashtype) | INVALID |
| main 305a24ff (in 0) | 22 B | VALID | VALID | VALID | VALID |

Unpaired (prevout not in the fixture set): 43d8…, ff70… (QSB-family locks), 7bad… and d6ac… (lock txs), cab3… (testnet4).
`pqb-lock-real-puzzles.hex` is not a transaction and was skipped.

**Negative vectors (20, consensus flags): all INVALID** [EXPERIMENTALLY VERIFIED]. Each of the 5 large-script spends got 4 mutations:
- value −1 sat
- nLockTime bit-flip
- recipient scriptPubKey bit-flip
- a bit-flip in the middle of the scriptSig

The first three fail at OP_CHECKSIGVERIFY (the recovered key no longer matches the digest). The scriptSig flip fails at whichever check it hits (EQUALVERIFY, DER, number encoding, disabled opcode).

Interpretation: consensus validity is confirmed at script level. Rejection by standard policy is a relay property and **does not** indicate consensus invalidity.
Not covered by this harness: block-level and tx-level node checks (CheckTransaction, the sigop budget at block level, finality) [UNVERIFIED via node; sizes are far inside limits].
