// BQS-001 CP8A harness: Bitcoin Core v32.1 consensus code (CheckTransaction, PrecomputedTransactionData, VerifyScript with consensus
// flags) + PATCHED COPY of interpreter.cpp (context-carrying, fail-closed witness v3) + an EMULATED UTXO set / block connect.
// NOT a full node: no chainstate DB, no mempool, no P2P, no ConnectBlock. SYNTHETIC / NON-PRODUCTION.
#include "bqs_native_ctx.h"
#include <consensus/amount.h>
#include <consensus/consensus.h>
#include <consensus/tx_check.h>
#include <consensus/validation.h>
#include <hash.h>
#include <primitives/transaction.h>
#include <script/interpreter.h>
#include <script/script.h>
#include <script/script_error.h>
#include <streams.h>
#include <util/strencodings.h>
#include <array>
#include <atomic>
#include <chrono>
#include <fstream>
#include <iostream>
#include <map>
#include <sstream>
#include <string>
#include <thread>
#include <vector>
using F = decltype(SCRIPT_VERIFY_P2SH | SCRIPT_VERIFY_DERSIG);
static const F CONS = SCRIPT_VERIFY_P2SH | SCRIPT_VERIFY_DERSIG | SCRIPT_VERIFY_CHECKLOCKTIMEVERIFY | SCRIPT_VERIFY_CHECKSEQUENCEVERIFY | SCRIPT_VERIFY_WITNESS | SCRIPT_VERIFY_NULLDUMMY | SCRIPT_VERIFY_TAPROOT;
static constexpr int64_t POLICY_MAX_STANDARD_TX_WEIGHT = 400000; // relay policy (not consensus), for reporting only
static std::atomic<long> g_ser{0};
using Utxo = std::map<COutPoint, CTxOut>;

// Checker = Core's TransactionSignatureChecker + immutable BQS context reference. wtxid derived from ITS OWN transaction.
struct Bqs8Checker final : public TransactionSignatureChecker, public BqsContextProvider {
    const BqsCtx* m_ctx; uint256 m_w; uint32_t m_n;
    Bqs8Checker(const CTransaction* t, unsigned n, CAmount a, const PrecomputedTransactionData& d, const BqsCtx* c)
        : TransactionSignatureChecker(t, n, a, d, MissingDataBehavior::FAIL), m_ctx(c), m_w(t->GetWitnessHash().ToUint256()), m_n(n) {}
    const BqsCtx* BqsContext() const noexcept override { return m_ctx; }
    const unsigned char* BqsWtxid() const noexcept override { return m_w.begin(); }
    uint32_t BqsInputIndex() const noexcept override { return m_n; }
};
static std::vector<uint8_t> EncodeSpent(const std::vector<CTxOut>& s) {
    std::vector<uint8_t> o; auto p = [&](uint64_t v, int nb) { for (int k = 0; k < nb; ++k) o.push_back(uint8_t(v >> (8 * k))); };
    p(s.size(), 4); for (const auto& x : s) { p(uint64_t(x.nValue), 8); p(x.scriptPubKey.size(), 4); o.insert(o.end(), x.scriptPubKey.begin(), x.scriptPubKey.end()); } return o;
}
static std::vector<CTxOut> DecodeSpent(const std::vector<unsigned char>& b) {
    size_t i = 0; auto rd = [&](int nb) { if (i + nb > b.size()) throw std::runtime_error("spent"); uint64_t v = 0; for (int k = 0; k < nb; ++k) v |= uint64_t(b[i + k]) << (8 * k); i += nb; return v; };
    uint32_t n = uint32_t(rd(4)); std::vector<CTxOut> o;
    for (uint32_t k = 0; k < n; ++k) { int64_t val = int64_t(rd(8)); uint32_t l = uint32_t(rd(4)); if (i + l > b.size()) throw std::runtime_error("spent"); o.emplace_back(val, CScript(b.begin() + i, b.begin() + i + l)); i += l; }
    return o;
}
static std::array<uint64_t, 8> Snap() { std::array<uint64_t, 8> a{}; bqs_counters_snapshot(a.data(), 8); return a; }
struct Ctx { BqsCtxPtr p; int rc = 0; uint32_t det = 0; };
// ONE Core serialization + ONE Rust parse + ONE SHA-512 commitment per transaction (F-48/F-49).
static Ctx MakeCtx(const CTransaction& tx, const std::vector<CTxOut>& spent, uint32_t mode) {
    Ctx c; DataStream ss; ss << TX_WITH_WITNESS(tx); ++g_ser; auto sp = EncodeSpent(spent); BqsCtx* raw = nullptr;
    c.rc = bqs_ctx_create(reinterpret_cast<const uint8_t*>(ss.data()), ss.size(), sp.data(), sp.size(), mode, &raw, &c.det); c.p.reset(raw); return c;
}
static int VerifyOne(const CTransaction& tx, const std::vector<CTxOut>& spent, const PrecomputedTransactionData& d, const BqsCtx* c, unsigned i, F flags) {
    Bqs8Checker chk(&tx, i, spent[i].nValue, d, c); ScriptError se = SCRIPT_ERR_OK;
    bool ok = VerifyScript(tx.vin[i].scriptSig, spent[i].scriptPubKey, &tx.vin[i].scriptWitness, flags, chk, &se);
    return ok ? 0 : (se == SCRIPT_ERR_OK ? int(SCRIPT_ERR_UNKNOWN_ERROR) : int(se));
}
struct Res { bool ok = true; std::string why; std::vector<int> per; };
// Spent outputs come ONLY from the (emulated) UTXO set, looked up by prevout — never from the job's spent column.
static Res Validate(const CTransaction& tx, const Utxo& u, uint32_t mode, int only, int threads, F flags = CONS) {
    Res r; TxValidationState st;
    if (!CheckTransaction(tx, st)) { r.ok = false; r.why = "CheckTransaction:" + st.GetRejectReason(); return r; }
    std::vector<CTxOut> spent; CAmount in = 0;
    for (const auto& vin : tx.vin) { auto it = u.find(vin.prevout); if (it == u.end()) { r.ok = false; r.why = "bad-txns-inputs-missingorspent"; return r; }
        spent.push_back(it->second); in += it->second.nValue; if (!MoneyRange(it->second.nValue) || !MoneyRange(in)) { r.ok = false; r.why = "bad-txns-inputvalues-outofrange"; return r; } }
    if (in < tx.GetValueOut()) { r.ok = false; r.why = "bad-txns-in-belowout"; return r; }
    PrecomputedTransactionData txd; txd.Init(tx, std::vector<CTxOut>(spent), true);
    Ctx c = MakeCtx(tx, txd.m_spent_outputs, mode);
    if (c.rc != 0) { r.ok = false; r.why = "bqs-context-create rc=" + std::to_string(c.rc) + " detail=" + std::to_string(c.det); return r; }
    std::vector<unsigned> idx; if (only >= 0) idx.push_back(unsigned(only)); else for (unsigned i = 0; i < tx.vin.size(); ++i) idx.push_back(i);
    r.per.assign(idx.size(), -1); const int T = std::max(1, threads);
    auto work = [&](int t) { for (size_t j = t; j < idx.size(); j += T) r.per[j] = VerifyOne(tx, txd.m_spent_outputs, txd, c.p.get(), idx[j], flags); };
    if (T == 1) work(0); else { std::vector<std::thread> ts; for (int t = 0; t < T; ++t) ts.emplace_back(work, t); for (auto& t : ts) t.join(); }
    for (size_t j = 0; j < idx.size(); ++j) if (r.per[j] != 0) { r.ok = false; r.why += "in" + std::to_string(idx[j]) + ":" + ScriptErrorString(ScriptError(r.per[j])) + " "; }
    return r;
}
static Utxo Seed(const CTransaction& tx, const std::vector<CTxOut>& s) { Utxo u; for (size_t i = 0; i < tx.vin.size() && i < s.size(); ++i) u[tx.vin[i].prevout] = s[i]; return u; }
struct Undo { std::vector<std::pair<COutPoint, CTxOut>> spent; std::vector<COutPoint> created; };
static Undo Connect(const CTransaction& tx, Utxo& u) { Undo d; for (const auto& vin : tx.vin) { d.spent.emplace_back(vin.prevout, u.at(vin.prevout)); u.erase(vin.prevout); }
    for (uint32_t i = 0; i < tx.vout.size(); ++i) { COutPoint o(tx.GetHash(), i); u[o] = tx.vout[i]; d.created.push_back(o); } return d; }
static void Disconnect(const Undo& d, Utxo& u) { for (const auto& o : d.created) u.erase(o); for (const auto& [o, v] : d.spent) u[o] = v; }
// Emulated block connect: weight limit, then every tx validated with consensus flags only, all-or-nothing UTXO update. (Not Core ConnectBlock.)
static bool ConnectBlockEmu(const std::vector<CTransactionRef>& txs, Utxo& u, std::string& why) {
    int64_t w = 0; for (const auto& t : txs) w += GetTransactionWeight(*t); if (w > MAX_BLOCK_WEIGHT) { why = "bad-blk-weight " + std::to_string(w); return false; }
    Utxo work = u; for (const auto& t : txs) { auto r = Validate(*t, work, BQS_MODE_320_ONLY, -1, 1); if (!r.ok) { why = r.why; return false; } Connect(*t, work); }
    u = std::move(work); return true;
}
static std::vector<std::string> Split(const std::string& s) { std::vector<std::string> v; std::stringstream ss(s); std::string x; while (std::getline(ss, x, '|')) v.push_back(x); return v; }
int main(int argc, char** argv) {
    if (argc != 2) { std::cerr << "usage: bqs_native_harness_cp8a <jobs8a.txt>\n"; return 2; }
    std::ifstream f(argv[1]); std::string line; int total = 0, pass = 0;
    auto CK = [&](const std::string& n, bool ok, const std::string& d) { ++total; pass += ok; std::cout << (ok ? "PASS " : "FAIL ") << n << " " << d << "\n"; };
    std::map<std::string, std::pair<CTransactionRef, std::vector<CTxOut>>> J;
    while (std::getline(f, line)) {
        auto v = Split(line); if (v.size() != 7) continue; const std::string g = v[0], label = v[1]; const bool expect = v[2] == "1"; const int n = std::stoi(v[3]); const uint32_t mode = uint32_t(std::stoul(v[4]));
        CMutableTransaction m; try { auto b = ParseHex(v[5]); DataStream ds{b}; ds >> TX_WITH_WITNESS(m); } catch (const std::exception& e) { CK(g + ":" + label, !expect, std::string("core-parse-fail ") + e.what()); continue; }
        auto tx = MakeTransactionRef(m); auto spent = DecodeSpent(ParseHex(v[6])); Utxo u = Seed(*tx, spent); J[label] = {tx, spent};
        bqs_counters_reset(); long s0 = g_ser; auto t0 = std::chrono::steady_clock::now(); Res r = Validate(*tx, u, mode, n, 1);
        double ms = std::chrono::duration<double, std::milli>(std::chrono::steady_clock::now() - t0).count(); auto c = Snap(); long ser = g_ser - s0;
        std::ostringstream d; d << "verdict=" << (r.ok ? "VALID" : "INVALID[" + r.why + "]") << " expect=" << (expect ? "VALID" : "INVALID") << " ctx_create=" << c[5] << " rust_parse=" << c[0]
          << " txctx=" << c[3] << " sigv=" << c[4] << " core_ser=" << ser << " weight=" << GetTransactionWeight(*tx) << " ms=" << ms;
        CK(g + ":" + label, r.ok == expect, d.str());
        if (g == "SCALE") {
            const size_t k = tx->vin.size(); bool same = true; for (int rep = 0; rep < 3; ++rep) for (int th : {2, int(k)}) { Res q = Validate(*tx, u, mode, -1, th); same &= (q.per == r.per && q.ok == r.ok); }
            CK("C03-core parallel determinism (threads 1/2/k, 3 reps) " + label, same, "");
            if (expect) CK("C07-core op counts " + label + ": core_ser=1 ctx_create=1 rust_parse=1 txctx=1 sigv=k", ser == 1 && c[5] == 1 && c[0] == 1 && c[3] == 1 && c[4] == k, "k=" + std::to_string(k));
        }
    }
    // ---- dedicated validation-path, node-emulation and lifecycle tests
    auto [T, TS] = J.at("valid-2in"); const Utxo U = Seed(*T, TS);
    { PrecomputedTransactionData d; d.Init(*T, std::vector<CTxOut>(TS), true); TransactionSignatureChecker plain(T.get(), 0, TS[0].nValue, d, MissingDataBehavior::FAIL); ScriptError se = SCRIPT_ERR_OK;
      bool ok = VerifyScript(T->vin[0].scriptSig, TS[0].scriptPubKey, &T->vin[0].scriptWitness, CONS, plain, &se); CK("C02-core missing provider (stock checker) fails closed - no anyone-can-spend fallback", !ok, ScriptErrorString(se));
      int vn = VerifyOne(*T, TS, d, nullptr, 0, CONS); CK("C02-core provider with NULL context fails closed", vn != 0, ScriptErrorString(ScriptError(vn)));
      auto [X, XS] = J.at("k2"); Ctx cx = MakeCtx(*X, XS, BQS_MODE_320_ONLY); int vs = VerifyOne(*T, TS, d, cx.p.get(), 0, CONS); CK("B07-core stale context (ctx of another tx) rejected", vs != 0, ScriptErrorString(ScriptError(vs)));
      auto alt = TS; alt[1].nValue += 1; Ctx ca = MakeCtx(*T, alt, BQS_MODE_320_ONLY); int va = VerifyOne(*T, TS, d, ca.p.get(), 0, CONS); CK("B04-core context from altered spent-output set rejected", va != 0, "");
      Ctx c1 = MakeCtx(*T, TS, BQS_MODE_320_ONLY); int vv = VerifyOne(*T, TS, d, c1.p.get(), 0, CONS) + VerifyOne(*T, TS, d, c1.p.get(), 1, CONS); CK("B02-core valid 2-input spend with one shared context", vv == 0 && c1.rc == 0, ""); }
    { CScript redeem = TS[0].scriptPubKey; CScript p2sh = CScript() << OP_HASH160 << ToByteVector(Hash160(redeem)) << OP_EQUAL;
      CMutableTransaction m(*T); m.vin[0].scriptSig = CScript() << std::vector<unsigned char>(redeem.begin(), redeem.end()); m.vin[0].scriptWitness.stack = {{0x00}}; CTransaction W(m); auto WS = TS; WS[0].scriptPubKey = p2sh;
      PrecomputedTransactionData d; d.Init(W, std::vector<CTxOut>(WS), true); Ctx c = MakeCtx(W, WS, BQS_MODE_320_ONLY); bqs_counters_reset();
      int v = VerifyOne(W, WS, d, c.p.get(), 0, CONS); int vp = VerifyOne(W, WS, d, c.p.get(), 0, CONS | SCRIPT_VERIFY_DISCOURAGE_UPGRADABLE_WITNESS_PROGRAM); auto s = Snap();
      CK("W01 P2SH-wrapped v3 is NOT BQS-protected: consensus accepts garbage witness, BQS verifier never invoked", v == 0 && s[4] == 0, "sigv=" + std::to_string(s[4]));
      CK("W02 P2SH-wrapped v3 rejected by policy flag DISCOURAGE_UPGRADABLE_WITNESS_PROGRAM (policy, not consensus)", vp != 0, ScriptErrorString(ScriptError(vp))); }
    { Utxo u = U; const Utxo before = u; auto r1 = Validate(*T, u, BQS_MODE_320_ONLY, -1, 1); CK("D01 valid native spend accepted with UTXO-provided prevouts", r1.ok, r1.why);
      Utxo u2 = U; u2.erase(T->vin[1].prevout); const Utxo b2 = u2; auto r2 = Validate(*T, u2, BQS_MODE_320_ONLY, -1, 1); CK("D07 missing input rejected; UTXO unchanged", !r2.ok && r2.why == "bad-txns-inputs-missingorspent" && u2 == b2, r2.why);
      Undo ud = Connect(*T, u); auto r3 = Validate(*T, u, BQS_MODE_320_ONLY, -1, 1); CK("D08 double spend after connect rejected", !r3.ok, r3.why);
      Disconnect(ud, u); CK("E01 disconnect restores exact UTXO set", u == before, ""); auto r4 = Validate(*T, u, BQS_MODE_320_ONLY, -1, 1); CK("E02 revalidation after disconnect accepted", r4.ok, r4.why);
      DataStream ds; for (const auto& [o, x] : u) ds << o << x; Utxo u3; while (!ds.empty()) { COutPoint o; CTxOut x; ds >> o >> x; u3[o] = x; }
      auto r5 = Validate(*T, u3, BQS_MODE_320_ONLY, -1, 1); CK("E03 restart EMULATION (UTXO serialize/reload) consistent", u3 == u && r5.ok, "not a node restart");
      CMutableTransaction md(*T); md.vin[1] = md.vin[0]; auto r6 = Validate(CTransaction(md), U, BQS_MODE_320_ONLY, -1, 1); CK("D09 duplicate input rejected (Core CheckTransaction)", !r6.ok && r6.why.find("bad-txns-inputs-duplicate") != std::string::npos, r6.why);
      CMutableTransaction ma(*T); ma.vout[0].nValue = MAX_MONEY + 1; auto r7 = Validate(CTransaction(ma), U, BQS_MODE_320_ONLY, -1, 1); CK("D10a invalid amount > MAX_MONEY rejected (CheckTransaction)", !r7.ok && r7.why.find("toolarge") != std::string::npos, r7.why);
      CMutableTransaction mn(*T); mn.vout[0].nValue = -1; auto r8 = Validate(CTransaction(mn), U, BQS_MODE_320_ONLY, -1, 1); CK("D10b negative amount rejected (CheckTransaction)", !r8.ok && r8.why.find("negative") != std::string::npos, r8.why);
      CMutableTransaction mo(*T); mo.vout[1].nValue += 1; auto r9 = Validate(CTransaction(mo), U, BQS_MODE_320_ONLY, -1, 1); CK("D10c value creation rejected by PQ authorization (outputs changed -> signature invalid)", !r9.ok, r9.why); }
    { auto [MG, MGS] = J.at("mixed-conventional-native-good"); auto [BAD, BADS] = J.at("invalid-signature"); Utxo u = Seed(*MG, MGS); for (auto& [o, x] : U) u[o] = x; const Utxo before = u; std::string why;
      bool a = ConnectBlockEmu({MG, BAD}, u, why); CK("D12 block with invalid PQ authorization rejected at block validation (no mempool involved); UTXO unchanged", !a && u == before, why);
      why.clear(); bool b = ConnectBlockEmu({MG, T}, u, why); bool spent_gone = !u.count(T->vin[0].prevout) && !u.count(MG->vin[0].prevout) && u.count(COutPoint(T->GetHash(), 0)) && u.count(COutPoint(MG->GetHash(), 1));
      CK("D13 block with valid mixed + multi-input native spends connected; UTXO updated", b && spent_gone, why);
      auto [K16, K16S] = J.at("k16"); std::vector<CTransactionRef> big(int(MAX_BLOCK_WEIGHT / GetTransactionWeight(*K16)) + 1, K16); Utxo u4 = Seed(*K16, K16S); bool c = ConnectBlockEmu(big, u4, why);
      CK("D11 emulated block weight limit enforced before script validation", !c && why.rfind("bad-blk-weight", 0) == 0, why + " k16_weight=" + std::to_string(GetTransactionWeight(*K16)) + " policy_std_limit=" + std::to_string(POLICY_MAX_STANDARD_TX_WEIGHT)); }
    { std::ifstream st("/proc/self/status"); std::string l; while (std::getline(st, l)) if (l.rfind("VmHWM", 0) == 0) std::cout << "RESOURCE " << l << "\n"; }
    std::cout << "SUMMARY total=" << total << " pass=" << pass << "\n"; return total == pass ? 0 : 1;
}
