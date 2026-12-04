"""BQS CP6: produce a PATCHED COPY of Core v32.1 src/script/interpreter.cpp (original untouched).
Adds an experimental witness-version-3 hook at the start of VerifyWitnessProgram. Harness-only."""
import sys, re
src, dst = sys.argv[1], sys.argv[2]; s = open(src).read()
i = s.index('static bool VerifyWitnessProgram('); j = s.index('{', s.index(')', i))
hook_decl = ('// BQS-CP6 EXPERIMENTAL (isolated copy; harness-only; NOT for any network)\n'
             'int (*bqs_experimental_hook)(const CScriptWitness*, const unsigned char*, size_t, const BaseSignatureChecker&) = nullptr;\n\n')
body = ('\n    // BQS-CP6 EXPERIMENTAL: when the harness installs the hook, witness v3 is validated fail-closed by BQS Native.\n'
        '    if (witversion == 3 && !is_p2sh && bqs_experimental_hook != nullptr) {\n'
        '        const int bqs_rc = bqs_experimental_hook(&witness, program.data(), program.size(), checker);\n'
        '        if (bqs_rc == 0) return set_success(serror);\n'
        '        return set_error(serror, SCRIPT_ERR_UNKNOWN_ERROR);\n'
        '    }\n')
out = s[:i] + hook_decl + s[i:j + 1] + body + s[j + 1:]
open(dst, 'w').write(out); print('patched copy written; hook lines:', body.count('\n'))
