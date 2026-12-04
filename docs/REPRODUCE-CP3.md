# Reproduce CP3 (on top of docs/REPRODUCE.md)
```sh
python3 -I reference/python/f11_reproduce.py
python3 -I scripts/synth_round.py /tmp/bqsbuild/bqs_harness /tmp/bqsbuild/bqs_harness_trace tests/vectors/synthetic   # rebuild harness with build.sh first
python3 -I reference/python/family_bound_v3.py
```
The harness now also has `zkeys` (digest after FindAndDelete plus recovered keys) and `corr` (reduced-parameter independence probe).
