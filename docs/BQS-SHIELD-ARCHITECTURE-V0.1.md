# BQS Shield — Architecture v0.1 (BQS-001 CP7)

Status: RESEARCH PROTOTYPE. Runs offline on synthetic fixtures under current Bitcoin consensus. Shield never signs, never broadcasts, never accepts private keys and has no network code.

## 1. Scope
Shield assesses **quantum exposure** of classical Bitcoin outputs and produces **dry-run migration estimates** (not transactions). It does **not** give post-quantum spending protection. It does not use BQS Native (witness v3) or PQB outputs, either as sources or as destinations.

## 2. Crate layout
One crate, `crates/bqs-shield`, in the existing workspace. BQS Native (`crates/bqs-native`, `crates/bqs-pqcrypto`) is frozen and unchanged; the diff against CP6 HEAD e7c9add is 0 lines.

| Module (in `src/lib.rs`) | Responsibility |
|---|---|
| input model / `load_fixture` / `validate` | `bqs-shield-fixture/v1` JSON. Rejects `synthetic:false`, duplicate outpoints, bad hex, amounts > MAX_MONEY and unknown history values. |
| `classify`, `ops`, `analyze_inner` | Script classification for P2PK, P2PKH, P2SH, P2WPKH, P2WSH, P2TR, unknown witness versions, BQS Native experimental (v3, 32/40-byte), OP_RETURN and nonstandard. Bounds-checked tokenizer. Inner-script recognition for single-key, m-of-n multisig and P2SH-P2WPKH. |
| evidence index + `scan` | Exposure (5 statuses), risk (5 categories), confidence, five risk dimensions, eligibility, contradictions and the evidence source. |
| `check_destination` | Destination/change policy. |
| `input_weight`, `dust_threshold`, `plan` | Upper-bound weight, fee estimate with checked u64 arithmetic, dust handling and the conservation invariant. |
| `policy_check`, `desc_key` | Key-exposure prevention findings. Restricted descriptor parsing; private material and xpubs are refused without echoing them. |
| `synth` | Label-derived synthetic key-shaped bytes for tests, benchmarks and fixtures. These are not real keys. |

The CLI is `src/main.rs` (`info`, `scan`, `plan`, `policy-check`, `bench`, `make-fixtures`). Unknown `--options` exit with code 2. There is no `sign` or `broadcast` command, and there are no key, RPC or network options.

## 3. Data flow
`fixture.json → load_fixture (SHA-256 of the input bytes recorded) → validate → index(evidence, reuse maps) → scan → {report | plan | policy}` → versioned JSON (`bqs-shield-report/v1`, `-plan/v1`, `-policy/v1`, `-error/v1`). Output is deterministic: maps are BTreeMap, inputs are sorted by outpoint, and there are no timestamps.

## 4. Evidence model
Evidence is only what the fixture supplies: `revealed_pubkeys`, `revealed_scripts`, `known_scripts`, per-UTXO `history ∈ {complete, incomplete, none}`, and a declared `source`. If a fixture claims `complete` history without declaring a source, Shield downgrades it to INCOMPLETE and records a contradiction. Explicit exposure evidence always overrides a `none` history, and that is also reported as a contradiction.

## 5. Planner accounting
- All sums use `checked_add`/`checked_mul` and fail with `OVERFLOW`.
- fee = ceil(weight/4) × integer fee rate.
- Invariant: Σinputs = Σoutputs + fee. It is checked on every successful plan and fails closed otherwise.
- Change below the Core dust threshold is folded into the fee. This is reported as `change_dropped_to_fee_sat`, and the plan is re-estimated with one output.
- Dust uses Bitcoin Core `GetDustThreshold` with dustRelayFee 3000 sat/kvB. This is relay policy, not consensus, and the plan labels it as such.
- Weight estimate (upper bound): 73-byte ECDSA signatures including sighash, compressed keys, 65-byte Schnorr signatures; segwit marker/flag plus a 1-byte empty witness per legacy input.
- Exactness check: 1-in/1-out P2WPKH = 439 WU / 110 vB (test c02).

## 6. Relationship to BQS Native
Shield recognises the BQS-P2MR-X pattern (`OP_3` with a 32- or 40-byte program) only so it can mark it UNSUPPORTED/INELIGIBLE and refuse it as a destination. On real nodes, witness v3 is anyone-can-spend.

## 7. Not implemented
- Regtest/RPC history adapter
- Chain retrieval
- xpub derivation
- Descriptor checksums
- Miniscript
- Taproot script-path analysis
- PSBT output
