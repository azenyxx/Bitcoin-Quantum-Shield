"""BQS-001 CP8B: patch an ISOLATED COPY of Bitcoin Core v32.1 (f0de87f0) into the experimental regtest-only BQS node.
Idempotent (marker 'BQS-CP8B'). Upstream tree is never modified. Usage: patch_core_cp8b.py <core_copy_root>"""
import os, re, sys
L = sys.argv[1]
def rd(p): return open(os.path.join(L, p)).read()
def wr(p, s): q = os.path.join(L, p); open(q + '.tmp', 'w').write(s); os.replace(q + '.tmp', q)
def once(s, a):
    n = s.count(a); assert n == 1, (a[:80], n)
def after_first_include(s, line):
    ls = s.split('\n'); i = next(k for k, l in enumerate(ls) if l.startswith('#include')); ls.insert(i + 1, line); return '\n'.join(ls)
HDR = '''// BQS-001 CP8B EXPERIMENTAL (isolated research build; regtest only). C ABI of BQS Native (Rust, crates/bqs-native/src/ctx.rs).
#ifndef BITCOIN_SCRIPT_BQS_NATIVE_H
#define BITCOIN_SCRIPT_BQS_NATIVE_H
#include <cstddef>
#include <cstdint>
extern "C" {
struct BqsCtx;
int32_t bqs_ctx_create(const uint8_t* tx, size_t tx_len, const uint8_t* spent, size_t spent_len, uint32_t mode, BqsCtx** out, uint32_t* detail);
int32_t bqs_ctx_verify_input_v2(const BqsCtx* ctx, const uint8_t* wtxid32, uint32_t mode, uint32_t n_in, int64_t spent_value, const uint8_t* spent_spk, size_t spent_spk_len, uint32_t* detail);
void bqs_ctx_destroy(BqsCtx* ctx);
size_t bqs_counters_snapshot(uint64_t* out, size_t n);
}
//! Fixed, compile-time experimental rule identity (no runtime switch): BQS-320-HIGH only.
inline constexpr uint32_t BQS_NODE_MODE = 1;
inline constexpr char BQS_RULE_ID[] = "BQS-001/CP8B/BQS-320-HIGH-ONLY/v1";
#endif
'''
if not os.path.exists(os.path.join(L, 'src/script/bqs_native.h')): wr('src/script/bqs_native.h', HDR)
# ---- interpreter.h: context slot in PrecomputedTransactionData + read-only identity accessors on checkers
s = rd('src/script/interpreter.h')
if 'BQS-CP8B' not in s:
    ls = s.split('\n'); last = max(i for i, l in enumerate(ls) if l.startswith('#include'))
    ls.insert(last + 1, '#include <cstring> // BQS-CP8B\n#include <memory> // BQS-CP8B\n#include <type_traits> // BQS-CP8B\nextern "C" { struct BqsCtx; } // BQS-CP8B EXPERIMENTAL: opaque Rust authorization context\nstruct PrecomputedTransactionData;')
    s = '\n'.join(ls)
    a = 'bool m_spent_outputs_ready = false;\n'; once(s, a)
    s = s.replace(a, a + '    //! BQS-CP8B EXPERIMENTAL BUILD: immutable BQS authorization context, built once in CheckInputScripts from the\n    //! chainstate-provided m_spent_outputs of THIS object; shared read-only by every queued input check; released with it.\n    std::shared_ptr<const BqsCtx> m_bqs_ctx;\n')
    a = 'virtual ~BaseSignatureChecker() = default;'; once(s, a)
    s = s.replace(a, '//! BQS-CP8B EXPERIMENTAL: identity of the input being checked. Defaults expose nothing, so covered witness v3 fails closed.\n    virtual const PrecomputedTransactionData* BqsTxData() const { return nullptr; }\n    virtual unsigned int BqsInputIndex() const { return 0; }\n    virtual bool BqsWtxid(unsigned char* out32) const { (void)out32; return false; }\n\n    ' + a)
    a = 'bool CheckSequence(const CScriptNum& nSequence) const override;'; once(s, a)
    s = s.replace(a, a + '\n    // BQS-CP8B EXPERIMENTAL: expose the immutable data this checker already holds (no new state).\n    const PrecomputedTransactionData* BqsTxData() const override { return txdata; }\n    unsigned int BqsInputIndex() const override { return nIn; }\n    bool BqsWtxid(unsigned char* out32) const override { if constexpr (std::is_same_v<T, CTransaction>) { if (txTo == nullptr) return false; const uint256 w = txTo->GetWitnessHash().ToUint256(); std::memcpy(out32, w.begin(), 32); return true; } else { (void)out32; return false; } } // CMutableTransaction has no GetWitnessHash in v32.1: fail closed')
    wr('src/script/interpreter.h', s)
# ---- interpreter.cpp: fail-closed bare-v3 dispatch with explicit correspondence checks (F-72)
s = rd('src/script/interpreter.cpp')
if 'BQS-CP8B' not in s:
    a = '#include <script/interpreter.h>\n'; once(s, a); s = s.replace(a, a + '#include <script/bqs_native.h> // BQS-CP8B EXPERIMENTAL\n')
    sig = 'static bool VerifyWitnessProgram(const CScriptWitness& witness, int witversion, const std::vector<unsigned char>& program, script_verify_flags flags, const BaseSignatureChecker& checker, ScriptError* serror, bool is_p2sh)\n{\n'
    once(s, sig)
    s = s.replace(sig, sig + '''    // BQS-CP8B EXPERIMENTAL BUILD (fixed compile-time rule BQS-320-HIGH-ONLY; regtest-only binary; no global state).
    // Bare witness v3 is ALWAYS authorized by BQS Native against the immutable context held by the checker's own
    // PrecomputedTransactionData. Missing data fails closed: there is no fallback to stock anyone-can-spend semantics.
    // P2SH-wrapped v3 (is_p2sh) is deliberately NOT covered and is NOT BQS-protected.
    if (witversion == 3 && !is_p2sh) {
        const PrecomputedTransactionData* bqs_d = checker.BqsTxData();
        const unsigned int bqs_n = checker.BqsInputIndex();
        unsigned char bqs_w[32];
        if (bqs_d == nullptr || !bqs_d->m_bqs_ctx || !checker.BqsWtxid(bqs_w)) return set_error(serror, SCRIPT_ERR_UNKNOWN_ERROR);
        // F-72: the program Core is checking must be the bare-v3 program of spent output bqs_n held by this txdata.
        if (bqs_n >= bqs_d->m_spent_outputs.size()) return set_error(serror, SCRIPT_ERR_UNKNOWN_ERROR);
        const CScript& bqs_spk = bqs_d->m_spent_outputs[bqs_n].scriptPubKey;
        int bqs_v = -1;
        std::vector<unsigned char> bqs_prog;
        if (!bqs_spk.IsWitnessProgram(bqs_v, bqs_prog) || bqs_v != 3 || bqs_prog != program) return set_error(serror, SCRIPT_ERR_UNKNOWN_ERROR);
        uint32_t bqs_detail = 0;
        const int32_t bqs_rc = bqs_ctx_verify_input_v2(bqs_d->m_bqs_ctx.get(), bqs_w, BQS_NODE_MODE, bqs_n, bqs_d->m_spent_outputs[bqs_n].nValue, bqs_spk.data(), bqs_spk.size(), &bqs_detail);
        if (bqs_rc == 0) return set_success(serror);
        return set_error(serror, SCRIPT_ERR_UNKNOWN_ERROR);
    }
''')
    wr('src/script/interpreter.cpp', s)
# ---- validation.cpp: context built once from chainstate prevouts; cache-key rule identity; statistics
s = rd('src/validation.cpp')
if 'BQS-CP8B' not in s:
    s = after_first_include(s, '#include <script/bqs_native.h> // BQS-CP8B EXPERIMENTAL\n#include <atomic> // BQS-CP8B')
    d = 'bool CheckInputScripts(const CTransaction& tx, TxValidationState& state,'
    assert s.count(d) == 2; k = s.rfind(d)
    s = s[:k] + '''// ---- BQS-CP8B EXPERIMENTAL helpers. Statistics are never consulted for any validation decision. ----
static std::atomic<uint64_t> g_bqs_core_serializations{0};
static bool BqsIsBareV3(const CScript& s) { int v{-1}; std::vector<unsigned char> p; return s.IsWitnessProgram(v, p) && v == 3; }
static unsigned BqsCountV3(const std::vector<CTxOut>& sp) { unsigned n{0}; for (const auto& o : sp) n += BqsIsBareV3(o.scriptPubKey) ? 1 : 0; return n; }
static std::vector<uint8_t> BqsEncodeSpent(const std::vector<CTxOut>& s)
{
    std::vector<uint8_t> o;
    auto p = [&](uint64_t v, int nb) { for (int k = 0; k < nb; ++k) o.push_back(uint8_t(v >> (8 * k))); };
    p(s.size(), 4);
    for (const auto& x : s) { p(uint64_t(x.nValue), 8); p(x.scriptPubKey.size(), 4); o.insert(o.end(), x.scriptPubKey.begin(), x.scriptPubKey.end()); }
    return o;
}
std::string BqsCp8bCountersString()
{
    uint64_t c[8]{};
    bqs_counters_snapshot(c, 8);
    return strprintf("rust_tx_parse=%u rust_parse_bytes=%u rust_tx_serialize=%u txctx_hash_320=%u sig_verify=%u ctx_create=%u ctx_destroy=%u spent_parse=%u core_ctx_serializations=%u",
                     c[0], c[1], c[2], c[3], c[4], c[5], c[6], c[7], g_bqs_core_serializations.load());
}

''' + s[k:]
    m = re.search(r'\n([ \t]*)CSHA256 hasher = validation_cache\.ScriptExecutionCacheHasher\(\);\n', s); assert m
    s = s[:m.end()] + m.group(1) + 'hasher.Write(reinterpret_cast<const unsigned char*>(BQS_RULE_ID), sizeof(BQS_RULE_ID)); // BQS-CP8B (F-73): fixed experimental-rule identity in the script-execution cache key\n' + s[m.end():]
    j = s.find('CScriptCheck check(txdata.m_spent_outputs[i]'); assert j > 0
    f = s.rfind('\n', 0, s.rfind('for (', 0, j))
    s = s[:f + 1] + '''    // BQS-CP8B EXPERIMENTAL (F-48/F-49/F-51/F-76): prepare the immutable BQS context ONCE per transaction and ONLY if a
    // chainstate-provided spent output is a bare witness v3 program. Built from txdata.m_spent_outputs (UTXO set via
    // `inputs`) and stored in this txdata, whose lifetime covers every queued CScriptCheck. Failure rejects the tx.
    if (!txdata.m_bqs_ctx && BqsCountV3(txdata.m_spent_outputs) > 0) {
        DataStream bqs_ss;
        bqs_ss << TX_WITH_WITNESS(tx);
        const std::vector<uint8_t> bqs_sp{BqsEncodeSpent(txdata.m_spent_outputs)};
        BqsCtx* bqs_raw{nullptr};
        uint32_t bqs_det{0};
        const int32_t bqs_rc{bqs_ctx_create(reinterpret_cast<const uint8_t*>(bqs_ss.data()), bqs_ss.size(), bqs_sp.data(), bqs_sp.size(), BQS_NODE_MODE, &bqs_raw, &bqs_det)};
        g_bqs_core_serializations.fetch_add(1, std::memory_order_relaxed);
        if (bqs_rc != 0 || bqs_raw == nullptr) {
            return state.Invalid(TxValidationResult::TX_CONSENSUS, strprintf("bqs-context-create-failed (rc=%d detail=%u)", bqs_rc, bqs_det));
        }
        txdata.m_bqs_ctx = std::shared_ptr<const BqsCtx>(bqs_raw, [](const BqsCtx* c) { bqs_ctx_destroy(const_cast<BqsCtx*>(c)); });
        LogInfo("BQS-CP8B ctx created wtxid=%s inputs=%u native_v3=%u %s", tx.GetWitnessHash().ToString(), tx.vin.size(), BqsCountV3(txdata.m_spent_outputs), BqsCp8bCountersString());
    }
''' + s[f + 1:]
    wr('src/validation.cpp', s)
# ---- bitcoind.cpp: regtest-only + isolation startup guard (F-74), during argument parsing (before AppInit)
s = rd('src/bitcoind.cpp')
if 'BQS-CP8B' not in s:
    s = after_first_include(s, '#include <util/chaintype.h> // BQS-CP8B')
    a = 'return InitError(error->message, error->details);\n'; once(s, a)
    k = s.find(a) + len(a); e = s.find('\n', k); assert s[k:e].strip() == '}', repr(s[k:e])
    s = s[:e + 1] + '''    // BQS-CP8B EXPERIMENTAL BUILD: regtest-only startup guard (F-74). Runs during argument parsing, before AppInit:
    // no networking, no datadir lock, no chainstate. Also requires external P2P to be disabled.
    {
        ChainType bqs_chain;
        try {
            bqs_chain = args.GetChainType();
        } catch (const std::exception& e) {
            return InitError(Untranslated(strprintf("BQS-CP8B experimental binary refuses unsupported chain configuration: %s", e.what())));
        }
        if (bqs_chain != ChainType::REGTEST) {
            return InitError(Untranslated(strprintf("BQS-CP8B experimental binary refuses chain '%s': only -regtest is supported", ChainTypeToString(bqs_chain))));
        }
        if (args.GetBoolArg("-listen", true) || !args.IsArgNegated("-connect")) {
            return InitError(Untranslated("BQS-CP8B experimental binary refuses to start without -listen=0 and -connect=0 (isolated regtest only)"));
        }
    }
''' + s[e + 1:]
    wr('src/bitcoind.cpp', s)
# ---- init.cpp: log BQS statistics at shutdown
s = rd('src/init.cpp')
if 'BQS-CP8B' not in s:
    a = 'void Shutdown(NodeContext& node)\n{\n'; once(s, a)
    s = s.replace(a, 'std::string BqsCp8bCountersString(); // BQS-CP8B (defined in validation.cpp)\n' + a + '    LogInfo("BQS-CP8B shutdown counters: %s", BqsCp8bCountersString());\n')
    wr('src/init.cpp', s)
print('core patches applied')
