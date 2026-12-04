#!/bin/sh
# Build the CP6 Level-3 harness. Usage: build.sh <core_src> <objdir_from_core_harness_build> <BQS_root>
set -e; C=$1; O=$2; R=$3
(cd $R && cargo build --release -q)
python3 -I $R/scripts/native_harness/patch_interpreter.py $C/src/script/interpreter.cpp $O/interpreter_bqs_cp6.cpp
diff -u $C/src/script/interpreter.cpp $O/interpreter_bqs_cp6.cpp > $R/scripts/native_harness/interpreter-bqs-cp6.patch || true
g++ -std=c++20 -O2 -w -I$O/inc -I$C/src -I$C/src/secp256k1/include -c $O/interpreter_bqs_cp6.cpp -o $O/interp_bqs_cp6.o
g++ -std=c++20 -O2 -w -I$O/inc -I$C/src -I$C/src/secp256k1/include -c $R/scripts/native_harness/bqs_native_harness.cpp -o $O/native_harness.o
COMMON=$(ls $O/*.o | grep -v -E '/(harness|interp_trace|script_interpreter|interp_bqs_cp6|native_harness)\.o$')
g++ -o $O/bqs_native_harness $O/native_harness.o $O/interp_bqs_cp6.o $COMMON $R/target/release/libbqs_native.a -lpthread -ldl -lm
