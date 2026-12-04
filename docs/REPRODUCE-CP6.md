# Reproduce CP6
1. Core harness objects: `scripts/core_harness/build.sh <core v32.1 src> <objdir> scripts/core_harness` (CP2/CP3/CP4 steps).
2. `scripts/native_harness/build.sh <core src> <objdir> <BQS root>`: cargo build, patched interpreter copy (+ .patch), harness link.
3. `target/release/bqs-native fixtures tests/native/cp6` (byte-identical, deterministic synthetic fixtures).
4. `<objdir>/bqs_native_harness tests/native/cp6/jobs.txt 15`
5. `target/release/bqs-native suite6 tests/native/acvp/sigver_sha2_128s_256s.json tests/native/vectors`
6. `target/release/bqs-native suite tests/native/acvp/sigver_sha2_128s_256s.json <tmpdir>` (CP5 regression); `target/release/bqs-native bench6`
