#!/bin/sh
# Build the CP8A context-based harness. Usage: build_cp8a.sh <core_src> <objdir_from_core_harness_build> <BQS_root>
# Objects go to <objdir>/cp8a so the CP6 build.sh object glob stays unchanged and reproducible.
set -e; C=$1; O=$2; R=$3; P=$O/cp8a; mkdir -p $P
(cd $R && cargo build --release -q -p bqs-native)
python3 -I $R/scripts/native_harness/patch_interpreter_cp8a.py $C/src/script/interpreter.cpp $P/interpreter_bqs_cp8a.cpp
diff -u --label a/src/script/interpreter.cpp --label b/src/script/interpreter.cpp $C/src/script/interpreter.cpp $P/interpreter_bqs_cp8a.cpp > $R/scripts/native_harness/interpreter-bqs-cp8a.patch || true
CF="-std=c++20 -O2 -w -I$O/inc -I$C/src -I$C/src/secp256k1/include -I$R/scripts/native_harness"
g++ $CF -c $P/interpreter_bqs_cp8a.cpp -o $P/interp_bqs_cp8a.o
g++ $CF -c $C/src/consensus/tx_check.cpp -o $P/tx_check.o
g++ $CF -c $R/scripts/native_harness/bqs_native_harness_cp8a.cpp -o $P/native_harness_cp8a.o
COMMON=$(ls $O/*.o | grep -v -E '/(harness|interp_trace|script_interpreter|interp_bqs_cp6|native_harness|cp8a_tx_check)\.o$')
g++ -o $P/bqs_native_harness_cp8a $P/native_harness_cp8a.o $P/interp_bqs_cp8a.o $P/tx_check.o $COMMON $R/target/release/libbqs_native.a -lpthread -ldl -lm
