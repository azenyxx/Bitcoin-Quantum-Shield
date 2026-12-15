#!/bin/sh
# Build BQS harness against Bitcoin Core v32.1 sources. Usage: build.sh <core_src_root> <outdir> <harness_dir>
set -e; C=$1; O=$2; H=$3; mkdir -p $O/inc; : > $O/inc/bitcoin-build-config.h
SEC="-DENABLE_MODULE_RECOVERY=1 -DENABLE_MODULE_EXTRAKEYS=1 -DENABLE_MODULE_SCHNORRSIG=1 -DENABLE_MODULE_ELLSWIFT=1 -DENABLE_MODULE_MUSIG=1"
for f in secp256k1 precomputed_ecmult precomputed_ecmult_gen; do gcc -O2 -w $SEC -I$C/src/secp256k1/include -I$C/src/secp256k1/src -c $C/src/secp256k1/src/$f.c -o $O/$f.o; done
SRCS="script/interpreter script/script script/script_error primitives/transaction crypto/sha256 crypto/sha1 crypto/ripemd160 crypto/sha512 crypto/hmac_sha512 crypto/hex_base hash pubkey uint256 util/strencodings util/string support/cleanse crypto/sha256_sse4"
echo $SRCS | tr ' ' '\n' | xargs -P2 -I{} sh -c 'g++ -std=c++20 -O1 -w -I'$O'/inc -I'$C'/src -I'$C'/src/secp256k1/include -c '$C'/src/{}.cpp -o '$O'/$(echo {} | tr / _).o'
python3 -I - $C/src/script/interpreter.cpp $O/interpreter_trace.cpp <<'PY'
import sys; s=open(sys.argv[1]).read()
a='            bool fExec = vfExec.all_true();\n'; b='            if (stack.size() + altstack.size() > MAX_STACK_SIZE)'
assert s.count(a)>=1 and s.count(b)==1
i=s.index(a, s.index('bool EvalScript(')); s=s[:i]+'            const int bqs_off = (int)(pc - script.begin());\n'+s[i:]
s=s.replace(b,'            if (getenv("BQS_TRACE")) fprintf(stderr, "T %d %02x %d %d %zu %zu %d\\n", bqs_off, (int)opcode, nOpCount, (int)fExec, stack.size()+altstack.size(), stack.empty()?(size_t)0:stack.back().size(), (int)sigversion);\n'+b)
s='#include <cstdio>\n#include <cstdlib>\n'+s; open(sys.argv[2],'w').write(s)
PY
g++ -std=c++20 -O1 -w -I$O/inc -I$C/src -I$C/src/script -I$C/src/secp256k1/include -c $O/interpreter_trace.cpp -o $O/interp_trace.o
g++ -std=c++20 -O1 -w -I$O/inc -I$C/src -I$C/src/secp256k1/include -c $H/bqs_harness.cpp -o $O/harness.o
COMMON=$(ls $O/*.o | grep -v -E 'harness.o|interp_trace.o|script_interpreter.o')
g++ -o $O/bqs_harness $O/harness.o $O/script_interpreter.o $COMMON
g++ -o $O/bqs_harness_trace $O/harness.o $O/interp_trace.o $COMMON
