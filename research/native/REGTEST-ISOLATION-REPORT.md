# Regtest Isolation Report (F-74)

**Status: IMPLEMENTED IN SOURCE, UNVERIFIED** (the binary was not built; guard tests NOT EXECUTED). No node was started in CP8B, so no process needed terminating and no datadir was created.

## Guard
In `ParseArgs`, immediately after `common::InitConfig`, before `AppInit` (no networking, no datadir lock, no chainstate):
- Unsupported chain names (GetChainType throws) → refuse.
- Any chain other than REGTEST (MAIN, TESTNET, TESTNET4, SIGNET) → refuse.
- `-listen` not disabled, or `-connect` not negated → refuse.

## Planned bounded tests (Level-4 procedure)
1. For each of: `-chain=main`, default chain, `-testnet`, `-testnet4`, `-signet`, `-chain=bogus`, and `-regtest` without `-listen=0 -connect=0`: run in a temporary datadir with a 60 s timeout.
2. Expect a non-zero exit and the guard message.
3. Expect no `blocks/` or `chainstate/` created.
