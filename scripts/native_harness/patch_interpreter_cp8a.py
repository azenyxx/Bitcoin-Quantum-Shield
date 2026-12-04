"""BQS-001 CP8A: produce an isolated experimental copy of Core v32.1 interpreter.cpp (upstream file untouched).
Replaces the CP6 mutable global hook with compile-time, context-carrying, fail-closed witness-v3 validation."""
import sys
src, dst = sys.argv[1], sys.argv[2]
s = open(src).read()
inc = '#include <script/interpreter.h>\n'
assert s.count(inc) == 1
s = s.replace(inc, inc + '#include "bqs_native_ctx.h" // BQS-CP8A EXPERIMENTAL (isolated copy; regtest research only)\n', 1)
sig = 'static bool VerifyWitnessProgram(const CScriptWitness& witness, int witversion, const std::vector<unsigned char>& program, script_verify_flags flags, const BaseSignatureChecker& checker, ScriptError* serror, bool is_p2sh)\n{\n'
assert s.count(sig) == 1
s = s.replace(sig, sig + '''    // BQS-CP8A EXPERIMENTAL BUILD (compile-time selection; no global state; no runtime toggle).
    // Bare (non-P2SH) witness v3 is ALWAYS validated by BQS Native against the immutable per-transaction context carried by
    // the checker. Missing provider/context fails closed: there is no fallback to stock anyone-can-spend semantics.
    // P2SH-wrapped v3 is deliberately NOT covered and is NOT BQS-protected (stock semantics; non-standard by policy).
    if (witversion == 3 && !is_p2sh) {
        const auto* bqs_prov = dynamic_cast<const BqsContextProvider*>(&checker);
        if (bqs_prov == nullptr || bqs_prov->BqsContext() == nullptr || bqs_prov->BqsWtxid() == nullptr) return set_error(serror, SCRIPT_ERR_UNKNOWN_ERROR);
        uint32_t bqs_detail = 0;
        const int32_t bqs_rc = bqs_ctx_verify_input(bqs_prov->BqsContext(), bqs_prov->BqsWtxid(), bqs_prov->BqsInputIndex(), &bqs_detail);
        if (bqs_rc == 0) return set_success(serror);
        return set_error(serror, SCRIPT_ERR_UNKNOWN_ERROR);
    }
''', 1)
open(dst, 'w').write(s)
