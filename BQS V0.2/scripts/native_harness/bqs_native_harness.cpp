// BQS CP6 Level-3 harness: Bitcoin Core v32.1 VerifyScript (consensus flags) through a PATCHED COPY of interpreter.cpp whose
// witness-v3 dispatch calls BQS Native via a C ABI. SYNTHETIC / NON-PRODUCTION; no network; original interpreter untouched.
#include <script/interpreter.h>
#include <script/script.h>
#include <script/script_error.h>
#include <primitives/transaction.h>
#include <streams.h>
#include <util/strencodings.h>
#include <algorithm>
#include <chrono>
#include <fstream>
#include <iostream>
#include <sstream>
#include <stdexcept>
#include <string>
#include <vector>
extern int (*bqs_experimental_hook)(const CScriptWitness*, const unsigned char*, size_t, const BaseSignatureChecker&);
extern "C" int32_t bqs_ffi_verify_input(const uint8_t*, size_t, const uint8_t*, size_t, uint32_t, uint32_t*);
using F = decltype(SCRIPT_VERIFY_P2SH | SCRIPT_VERIFY_DERSIG);
static const F CONS = SCRIPT_VERIFY_P2SH | SCRIPT_VERIFY_DERSIG | SCRIPT_VERIFY_CHECKLOCKTIMEVERIFY | SCRIPT_VERIFY_CHECKSEQUENCEVERIFY | SCRIPT_VERIFY_WITNESS | SCRIPT_VERIFY_NULLDUMMY | SCRIPT_VERIFY_TAPROOT;
// Checker carrying the Core-parsed transaction, input index and spent outputs (in a node: from the UTXO set).
struct BqsChecker : public MutableTransactionSignatureChecker {
    const CMutableTransaction& tx; unsigned int n; const std::vector<CTxOut>& spent;
    BqsChecker(const CMutableTransaction* t, unsigned int n_, const std::vector<CTxOut>& s, const PrecomputedTransactionData& d)
        : MutableTransactionSignatureChecker(t, n_, s[n_].nValue, d, MissingDataBehavior::FAIL), tx(*t), n(n_), spent(s) {}
};
static int g_rc = 0; static uint32_t g_detail = 0; static long g_calls = 0;
static int Hook(const CScriptWitness* w, const unsigned char* prog, size_t plen, const BaseSignatureChecker& chk) {
    ++g_calls; auto* b = dynamic_cast<const BqsChecker*>(&chk); if (!b) return g_rc = -100;
    if (b->n >= b->tx.vin.size() || w->stack != b->tx.vin[b->n].scriptWitness.stack) return g_rc = -101;
    const CScript& spk = b->spent[b->n].scriptPubKey;
    if (spk.size() != plen + 2 || !std::equal(prog, prog + plen, spk.begin() + 2)) return g_rc = -102;
    DataStream ss; ss << TX_WITH_WITNESS(b->tx);   // Core's canonical re-serialization of the Core-parsed transaction
    std::vector<uint8_t> sp; auto p32 = [&](uint32_t v) { for (int k = 0; k < 4; ++k) sp.push_back(uint8_t(v >> (8 * k))); };
    p32(uint32_t(b->spent.size()));
    for (const auto& o : b->spent) { uint64_t v = uint64_t(o.nValue); for (int k = 0; k < 8; ++k) sp.push_back(uint8_t(v >> (8 * k))); p32(uint32_t(o.scriptPubKey.size())); sp.insert(sp.end(), o.scriptPubKey.begin(), o.scriptPubKey.end()); }
    uint32_t det = 0; int rc = bqs_ffi_verify_input(reinterpret_cast<const uint8_t*>(ss.data()), ss.size(), sp.data(), sp.size(), b->n, &det);
    g_detail = det; g_rc = rc; return rc;
}
static std::vector<CTxOut> DecodeSpent(const std::vector<unsigned char>& b) {
    size_t i = 0; auto rd = [&](int nb) { if (i + nb > b.size()) throw std::runtime_error("spent"); uint64_t v = 0; for (int k = 0; k < nb; ++k) v |= uint64_t(b[i + k]) << (8 * k); i += nb; return v; };
    uint32_t n = uint32_t(rd(4)); std::vector<CTxOut> o;
    for (uint32_t k = 0; k < n; ++k) { int64_t val = int64_t(rd(8)); uint32_t l = uint32_t(rd(4)); if (i + l > b.size()) throw std::runtime_error("spent"); o.emplace_back(val, CScript(b.begin() + i, b.begin() + i + l)); i += l; }
    return o;
}
static bool ParseTx(const std::string& hex, CMutableTransaction& tx, std::string& why) {
    try { auto b = ParseHex(hex); DataStream ds{b}; ds >> TX_WITH_WITNESS(tx); if (!ds.empty()) { why = "trailing bytes"; return false; } return true; }
    catch (const std::exception& e) { why = e.what(); return false; }
}
static bool RunInput(const CMutableTransaction& tx, const std::vector<CTxOut>& spent, unsigned i, bool exp, F flags, std::string& err, double* ns) {
    PrecomputedTransactionData txd; txd.Init(tx, std::vector<CTxOut>(spent), true); BqsChecker chk(&tx, i, spent, txd); ScriptError se = SCRIPT_ERR_OK;
    bqs_experimental_hook = exp ? &Hook : nullptr; g_rc = 0; g_detail = 0;
    auto t0 = std::chrono::steady_clock::now(); bool ok = VerifyScript(tx.vin[i].scriptSig, spent[i].scriptPubKey, &tx.vin[i].scriptWitness, flags, chk, &se); auto t1 = std::chrono::steady_clock::now();
    if (ns) *ns = std::chrono::duration<double, std::nano>(t1 - t0).count();
    err = ScriptErrorString(se); if (exp) err += " rc=" + std::to_string(g_rc) + " detail=" + std::to_string(g_detail);
    bqs_experimental_hook = nullptr; return ok;
}
int main(int argc, char** argv) {
    if (argc != 3) { std::cerr << "usage: bqs_native_harness <jobs.txt> <reps>\n"; return 2; }
    std::ifstream f(argv[1]); std::string line; int reps = std::stoi(argv[2]); int total = 0, match = 0;
    while (std::getline(f, line)) {
        std::istringstream is(line); std::string kind, label, expect, n, txhex, sphex, rust; is >> kind >> label >> expect >> n >> txhex >> sphex >> rust; if (kind.empty()) continue; ++total;
        CMutableTransaction tx; std::string why; bool parsed = ParseTx(txhex, tx, why);
        if (kind == "PARSE") { bool agree = (parsed ? "1" : "0") == rust; bool exp_ok = (parsed ? "1" : "0") == expect; match += (agree && exp_ok);
            std::cout << "PARSE " << label << " core=" << (parsed ? "OK" : "ERR(" + why + ")") << " rust=" << (rust == "1" ? "OK" : "ERR") << " differential=" << (agree ? "AGREE" : "DISAGREE") << " expected=" << (exp_ok ? "YES" : "NO") << "\n"; continue; }
        if (!parsed) { std::cout << kind << " " << label << " CORE-PARSE-FAIL " << why << "\n"; continue; }
        auto spent = DecodeSpent(ParseHex(sphex)); if (spent.size() != tx.vin.size()) { std::cout << label << " spent size mismatch\n"; continue; }
        if (kind == "IN") {
            unsigned i = std::stoul(n); std::string e1, e2, e3; double ns = 0; long c0 = g_calls;
            bool ex = RunInput(tx, spent, i, true, CONS, e1, &ns); long hooked = g_calls - c0;
            bool stock = RunInput(tx, spent, i, false, CONS, e2, nullptr);
            bool pol = RunInput(tx, spent, i, false, CONS | SCRIPT_VERIFY_DISCOURAGE_UPGRADABLE_WITNESS_PROGRAM, e3, nullptr);
            std::vector<double> t; if (ex) for (int r = 0; r < reps; ++r) { double x; std::string e; RunInput(tx, spent, i, true, CONS, e, &x); t.push_back(x); }
            std::sort(t.begin(), t.end()); double med = t.empty() ? ns : t[t.size() / 2];
            bool ok = (ex == (expect == "1")) && (rust == (expect)) && hooked == 1; match += ok;
            std::cout << "IN " << label << " expect=" << (expect == "1" ? "VALID" : "INVALID") << " core_experimental=" << (ex ? "VALID" : "INVALID") << "[" << e1 << "] hook_calls=" << hooked
                      << " rust=" << (rust == "1" ? "VALID" : "INVALID") << " stock_core=" << (stock ? "VALID" : "INVALID") << " stock_policy=" << (pol ? "VALID" : "INVALID") << "[" << e3 << "]"
                      << " core_ns_med=" << (long)med << " (reps " << t.size() << ") " << (ok ? "MATCH" : "MISMATCH") << "\n";
        } else {
            bool all = true, all_stock = true; std::string per;
            for (unsigned i = 0; i < tx.vin.size(); ++i) { std::string e; bool r = RunInput(tx, spent, i, true, CONS, e, nullptr); bool s2 = RunInput(tx, spent, i, false, CONS, e, nullptr); all &= r; all_stock &= s2; per += std::to_string(i) + ":" + (r ? "ok" : "FAIL") + " "; }
            bool ok = (all == (expect == "1")); match += ok;
            std::cout << "TX " << label << " expect=" << (expect == "1" ? "VALID" : "INVALID") << " core_experimental_all_inputs=" << (all ? "VALID" : "INVALID") << " [" << per << "] stock_core=" << (all_stock ? "VALID" : "INVALID") << " rust_native_inputs=" << (rust == "1" ? "VALID" : "INVALID") << " " << (ok ? "MATCH" : "MISMATCH") << "\n";
        }
    }
    std::cout << "SUMMARY total=" << total << " match=" << match << "\n"; return total == match ? 0 : 1;
}
