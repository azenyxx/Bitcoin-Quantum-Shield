# Reproduce BQS CP1+CP2

*Historical path note: original snapshot commands and evidence references use the layout at [R1](https://github.com/azenyxx/Bitcoin-Quantum-Shield/tree/f5dfa7a77b8917d72b873947d343516db4eb9e94); see [current layout and reproduction](REPOSITORY-LAYOUT.md).*
Pins:
- fireblocks-labs/pqb `e99da3d2ed5d7e248bfdadb6f935ca837214572d`
- bitcoin/bitcoin tag v32.1 `f0de87f040621468b956f01f526a43a010310501` (verify-tag fanquake CFB16E21C950F67FA95E558F2EEB9F5CC09526C1)
- Python 3.13.18; numpy 2.5.3; scipy 1.18.1; pqb venv pins in docs/pqb-venv-freeze.txt

```sh
git clone https://github.com/fireblocks-labs/pqb third_party/pqb && git -C third_party/pqb checkout e99da3d2ed5d7e248bfdadb6f935ca837214572d
git clone --depth 1 --branch v32.1 https://github.com/bitcoin/bitcoin core     # then: git -C core verify-tag v32.1
scripts/core_harness/build.sh $PWD/core /tmp/bqsbuild $PWD/scripts/core_harness
python3 -I scripts/core_pairs.py third_party/pqb/explorer/test/fixtures third_party/pqb/integrations/mara/testdata tests/vectors/negative > jobs.txt
python3 -I scripts/run_core_checks.py /tmp/bqsbuild/bqs_harness jobs.txt ; /tmp/bqsbuild/bqs_harness mult 40
BQS_TRACE=1 /tmp/bqsbuild/bqs_harness_trace verify <spend.hex> 0 <spk> <amount> consensus 2> trace.txt; python3 -I scripts/trace_account.py trace.txt
python3 -I reference/python/model_verification.py; python3 -I reference/python/family_bound.py
```
Upstream tests: `cd third_party/pqb/pqb/tests && PQB_HOME=$(mktemp -d) PQB_VAULT= PYTHONPATH=../src python -m unittest discover -s . -t . -p 'test_*.py'`
Toolchain: gcc (Ubuntu 13.3.0-6ubuntu2~24.04.1) 13.3.0
