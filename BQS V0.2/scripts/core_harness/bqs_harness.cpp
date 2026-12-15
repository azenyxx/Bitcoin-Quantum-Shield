// BQS CP2 consensus-verification harness. Links Bitcoin Core v32.1 (f0de87f) consensus sources unmodified
// (the *_trace build uses a patched COPY of interpreter.cpp that only adds stderr tracing).
#include <script/interpreter.h>
#include <script/script.h>
#include <script/script_error.h>
#include <primitives/transaction.h>
#include <pubkey.h>
#include <streams.h>
#include <hash.h>
#include <util/strencodings.h>
#include <secp256k1.h>
#include <secp256k1_recovery.h>
#include <fstream>
#include <iostream>
#include <sstream>
#include <string>
using F = decltype(SCRIPT_VERIFY_P2SH | SCRIPT_VERIFY_DERSIG);
static F Flags(const std::string& n) {
    F c = SCRIPT_VERIFY_P2SH | SCRIPT_VERIFY_DERSIG | SCRIPT_VERIFY_CHECKLOCKTIMEVERIFY | SCRIPT_VERIFY_CHECKSEQUENCEVERIFY |
          SCRIPT_VERIFY_WITNESS | SCRIPT_VERIFY_NULLDUMMY | SCRIPT_VERIFY_TAPROOT;
    if (n == "consensus") return c;
    if (n == "standard") return c | SCRIPT_VERIFY_STRICTENC | SCRIPT_VERIFY_MINIMALDATA | SCRIPT_VERIFY_DISCOURAGE_UPGRADABLE_NOPS |
        SCRIPT_VERIFY_CLEANSTACK | SCRIPT_VERIFY_MINIMALIF | SCRIPT_VERIFY_NULLFAIL | SCRIPT_VERIFY_LOW_S | SCRIPT_VERIFY_WITNESS_PUBKEYTYPE |
        SCRIPT_VERIFY_CONST_SCRIPTCODE | SCRIPT_VERIFY_DISCOURAGE_UPGRADABLE_WITNESS_PROGRAM;
    if (n == "standard_minus_constscriptcode") return Flags("standard") & ~F(SCRIPT_VERIFY_CONST_SCRIPTCODE);
    if (n == "standard_minus_nullfail_constscriptcode") return Flags("standard") & ~F(SCRIPT_VERIFY_CONST_SCRIPTCODE) & ~F(SCRIPT_VERIFY_NULLFAIL);
    return SCRIPT_VERIFY_NONE;
}
static CMutableTransaction ReadTx(const std::string& path) {
    std::ifstream f(path); std::stringstream s; s << f.rdbuf(); std::string h = s.str();
    while (!h.empty() && isspace((unsigned char)h.back())) h.pop_back();
    auto b = ParseHex(h); DataStream ds{b}; CMutableTransaction tx; ds >> TX_WITH_WITNESS(tx); return tx;
}
static int Verify(int argc, char** argv) {
    CMutableTransaction tx = ReadTx(argv[2]); unsigned n = std::stoul(argv[3]);
    auto spkb = ParseHex(argv[4]); CScript spk(spkb.begin(), spkb.end()); CAmount amt = std::stoll(argv[5]);
    MutableTransactionSignatureChecker chk(&tx, n, amt, MissingDataBehavior::FAIL);
    ScriptError err; bool ok = VerifyScript(tx.vin[n].scriptSig, spk, &tx.vin[n].scriptWitness, Flags(argv[6]), chk, &err);
    std::cout << "RESULT " << (ok ? "VALID" : "INVALID") << " err=" << ScriptErrorString(err) << " flags=" << argv[6]
              << " legacy_sigops_spk=" << spk.GetSigOpCount(false) << " accurate_sigops_spk=" << spk.GetSigOpCount(true)
              << " sigops_scriptSig=" << tx.vin[n].scriptSig.GetSigOpCount(false) << " spk_bytes=" << spk.size() << "\n";
    return ok ? 0 : 1;
}
// Multiplicity: script <sig> OP_SWAP? -> use spk = <sig> OP_CHECKSIGVERIFY-free form: scriptSig <pk>, spk = <sig> OP_SWAP OP_CHECKSIG
static int Mult(int argc, char** argv) {
    int rmax = std::stoi(argv[2]); secp256k1_context* ctx = secp256k1_context_create(SECP256K1_CONTEXT_NONE);
    CMutableTransaction tx; tx.version = 1; tx.vin.resize(1); tx.vin[0].prevout = COutPoint(Txid::FromUint256(uint256::ONE), 0);
    tx.vout.resize(1); tx.vout[0].nValue = 1000; tx.vout[0].scriptPubKey = CScript() << OP_TRUE;
    for (int r = 1; r <= rmax; ++r) {
        unsigned char sc[32]; CSHA256().Write((unsigned char*)&r, sizeof r).Finalize(sc);
        unsigned char comp[64] = {0}; comp[31] = (unsigned char)r; memcpy(comp + 32, sc, 32); comp[32] &= 0x7f;  // s < n, deterministic
        std::vector<unsigned char> der = {0x30, 0, 0x02, 0x01, (unsigned char)r};
        if (r >= 0x80) { der[3] = 2; der.insert(der.begin() + 4, 0x00); }
        std::vector<unsigned char> sv(comp + 32, comp + 64); while (sv.size() > 1 && sv[0] == 0 && !(sv[1] & 0x80)) sv.erase(sv.begin());
        if (sv[0] & 0x80) sv.insert(sv.begin(), 0);
        der.push_back(0x02); der.push_back(sv.size()); der.insert(der.end(), sv.begin(), sv.end()); der[1] = der.size() - 2; der.push_back(0x01);
        CScript spk = CScript() << der << OP_SWAP << OP_CHECKSIG; CScript code = spk; FindAndDelete(code, CScript() << der);
        uint256 z = SignatureHash(code, tx, 0, SIGHASH_ALL, 0, SigVersion::BASE);
        int acc_c = 0, acc_s = 0, pts = 0, comp33 = 0;
        for (int recid = 0; recid < 4; ++recid) {
            secp256k1_ecdsa_recoverable_signature rs; secp256k1_pubkey pk;
            if (!secp256k1_ecdsa_recoverable_signature_parse_compact(ctx, &rs, comp, recid)) continue;
            if (!secp256k1_ecdsa_recover(ctx, &pk, &rs, z.begin())) continue;
            ++pts; unsigned char u[65], c[33]; size_t lu = 65, lc = 33;
            secp256k1_ec_pubkey_serialize(ctx, u, &lu, &pk, SECP256K1_EC_UNCOMPRESSED); secp256k1_ec_pubkey_serialize(ctx, c, &lc, &pk, SECP256K1_EC_COMPRESSED);
            std::vector<unsigned char> hy(u, u + 65); hy[0] = (u[64] & 1) ? 0x07 : 0x06;
            std::vector<std::vector<unsigned char>> encs = {std::vector<unsigned char>(c, c + 33), std::vector<unsigned char>(u, u + 65), hy};
            for (size_t e = 0; e < 3; ++e) {
                tx.vin[0].scriptSig = CScript() << encs[e]; ScriptError err;
                MutableTransactionSignatureChecker chk(&tx, 0, 0, MissingDataBehavior::FAIL);
                if (VerifyScript(tx.vin[0].scriptSig, spk, nullptr, Flags("consensus"), chk, &err)) { ++acc_c; if (e == 0) ++comp33; }
                if (VerifyScript(tx.vin[0].scriptSig, spk, nullptr, Flags("standard_minus_constscriptcode"), chk, &err)) ++acc_s;
            }
        }
        std::cout << "MULT r=" << r << " recovery_points=" << pts << " consensus_accepted=" << acc_c << " compressed_only=" << comp33 << " strictenc_accepted=" << acc_s << "\n";
    }
    secp256k1_context_destroy(ctx); return 0;
}

static bool DerToCompact(const std::vector<unsigned char>& sig, unsigned char out[64]) {
    if (sig.size() < 9 || sig[0] != 0x30 || sig[2] != 0x02) return false;
    size_t lr = sig[3]; if (sig.size() < 6 + lr || sig[4 + lr] != 0x02) return false; size_t ls = sig[5 + lr];
    const unsigned char* r = &sig[4]; const unsigned char* s = &sig[6 + lr];
    while (lr > 0 && *r == 0) { ++r; --lr; } while (ls > 0 && *s == 0) { ++s; --ls; }
    if (lr > 32 || ls > 32) return false; memset(out, 0, 64); memcpy(out + 32 - lr, r, lr); memcpy(out + 64 - ls, s, ls); return true;
}
static bool RecoverKey(secp256k1_context* ctx, const std::vector<unsigned char>& sig, const uint256& z, std::vector<unsigned char>& out) {
    unsigned char comp[64]; if (!DerToCompact(sig, comp)) return false;
    std::vector<unsigned char> der(sig.begin(), sig.end() - 1);
    for (int recid = 0; recid < 4; ++recid) {
        secp256k1_ecdsa_recoverable_signature rs; secp256k1_pubkey pk;
        if (!secp256k1_ecdsa_recoverable_signature_parse_compact(ctx, &rs, comp, recid)) continue;
        if (!secp256k1_ecdsa_recover(ctx, &pk, &rs, z.begin())) continue;
        unsigned char c[33]; size_t lc = 33; secp256k1_ec_pubkey_serialize(ctx, c, &lc, &pk, SECP256K1_EC_COMPRESSED);
        CPubKey p(c, c + 33); if (!p.Verify(z, der)) continue; out.assign(c, c + 33); return true;
    }
    return false;
}
static std::vector<std::vector<unsigned char>> SplitHex(const std::string& a) {
    std::vector<std::vector<unsigned char>> v; std::stringstream ss(a); std::string t; while (std::getline(ss, t, ',')) if (!t.empty()) v.push_back(ParseHex(t)); return v;
}
// zkeys <txfile> <nIn> <spkhex> <amount> <sig,sig,...> : digest after FindAndDelete of ALL listed sigs, then a recovered key per sig
static int ZKeys(int argc, char** argv) {
    CMutableTransaction tx = ReadTx(argv[2]); unsigned n = std::stoul(argv[3]); auto b = ParseHex(argv[4]); CScript spk(b.begin(), b.end());
    CAmount amt = std::stoll(argv[5]); auto sigs = SplitHex(argv[6]); CScript code = spk; for (auto& s : sigs) FindAndDelete(code, CScript() << s);
    uint256 z = SignatureHash(code, tx, n, sigs[0].back(), amt, SigVersion::BASE); std::cout << "Z " << z.GetHex() << "\n";
    secp256k1_context* ctx = secp256k1_context_create(SECP256K1_CONTEXT_NONE); int bad = 0;
    for (auto& s : sigs) { std::vector<unsigned char> k; if (RecoverKey(ctx, s, z, k)) std::cout << "K " << HexStr(k) << "\n"; else { std::cout << "K FAIL\n"; ++bad; } }
    secp256k1_context_destroy(ctx); return bad ? 1 : 0;
}
// corr <spkhex> <N> <g0;g1;g2> : reduced-parameter independence probe. For nLockTime=i, group g digest = sighash(spk minus all g sigs),
// key = recovery from first sig of g, event = SHA256(key)[0] < 0x20 (p=1/8). Prints 8-cell joint table.
static int Corr(int argc, char** argv) {
    auto b = ParseHex(argv[2]); CScript spk(b.begin(), b.end()); long N = std::stol(argv[3]); std::vector<std::vector<std::vector<unsigned char>>> g;
    std::stringstream ss(argv[4]); std::string t; while (std::getline(ss, t, ';')) g.push_back(SplitHex(t));
    std::vector<CScript> codes; for (auto& gr : g) { CScript c = spk; for (auto& s : gr) FindAndDelete(c, CScript() << s); codes.push_back(c); }
    CMutableTransaction tx; tx.version = 1; tx.vin.resize(1); tx.vin[0].prevout = COutPoint(Txid::FromUint256(uint256::ONE), 0);
    tx.vout.resize(1); tx.vout[0].nValue = 1000; tx.vout[0].scriptPubKey = CScript() << OP_TRUE;
    secp256k1_context* ctx = secp256k1_context_create(SECP256K1_CONTEXT_NONE); long cell[8] = {0}; long fails = 0;
    for (long i = 0; i < N; ++i) {
        tx.nLockTime = (uint32_t)i; int idx = 0;
        for (size_t j = 0; j < g.size() && j < 3; ++j) {
            uint256 z = SignatureHash(codes[j], tx, 0, SIGHASH_ALL, 0, SigVersion::BASE); std::vector<unsigned char> k;
            if (!RecoverKey(ctx, g[j][0], z, k)) { ++fails; continue; }
            unsigned char h[32]; CSHA256().Write(k.data(), k.size()).Finalize(h); if (h[0] < 0x20) idx |= (1 << j);
        }
        ++cell[idx];
    }
    std::cout << "CORR N=" << N << " recover_fail=" << fails; for (int c = 0; c < 8; ++c) std::cout << " c" << c << "=" << cell[c]; std::cout << "\n";
    secp256k1_context_destroy(ctx); return 0;
}

#include <chrono>
// bench <N> : bounded single-thread CPU micro-benchmarks (F-25). Relative numbers only; -O1 build; not GPU-representative.
static int Bench(int argc, char** argv) {
    long N = std::stol(argv[2]); using clk = std::chrono::steady_clock;
    auto ns = [](clk::time_point a, clk::time_point b, long n) { return std::chrono::duration<double, std::nano>(b - a).count() / n; };
    secp256k1_context* ctx = secp256k1_context_create(SECP256K1_CONTEXT_NONE);
    CMutableTransaction tx; tx.version = 1; tx.vin.resize(1); tx.vin[0].prevout = COutPoint(Txid::FromUint256(uint256::ONE), 0);
    tx.vout.resize(1); tx.vout[0].nValue = 1000; tx.vout[0].scriptPubKey = CScript() << OP_TRUE; volatile unsigned char sink = 0;
    std::vector<unsigned char> d = {0x30, 0x06, 0x02, 0x01, 0x01, 0x02, 0x01, 0x05, 0x01};
    for (int S : {600, 2400, 4696, 10000}) {
        CScript spk; std::vector<unsigned char> blob(75, 0x42); while (spk.size() + 76 <= (size_t)S) spk << blob;
        auto t0 = clk::now(); for (long i = 0; i < N; ++i) { tx.nLockTime = i; uint256 z = SignatureHash(spk, tx, 0, SIGHASH_ALL, 0, SigVersion::BASE); sink ^= z.begin()[0]; }
        auto t1 = clk::now(); for (long i = 0; i < N; ++i) { CScript c = spk; FindAndDelete(c, CScript() << d); sink ^= c.size(); }
        auto t2 = clk::now();
        std::cout << "BENCH spk_bytes=" << spk.size() << " legacy_sighash_ns=" << ns(t0, t1, N) << " copy+FindAndDelete_ns=" << ns(t1, t2, N) << "\n";
    }
    unsigned char comp[64] = {0}; comp[31] = 2; for (int i = 32; i < 64; ++i) comp[i] = (unsigned char)(i * 7); comp[32] &= 0x7f;
    std::vector<secp256k1_pubkey> keys; auto t3 = clk::now(); long ok = 0;
    for (long i = 0; i < N; ++i) {
        unsigned char z[32]; CSHA256().Write((unsigned char*)&i, sizeof i).Finalize(z); secp256k1_ecdsa_recoverable_signature rs; secp256k1_pubkey pk;
        for (int recid = 0; recid < 4; ++recid) if (secp256k1_ecdsa_recoverable_signature_parse_compact(ctx, &rs, comp, recid) && secp256k1_ecdsa_recover(ctx, &pk, &rs, z)) { ++ok; if (keys.size() < 64) keys.push_back(pk); break; }
    }
    auto t4 = clk::now(); std::cout << "BENCH ecdsa_recover(scalar-mult class)_ns=" << ns(t3, t4, N) << " ok=" << ok << "\n";
    long hits = 0; auto t5 = clk::now();
    for (long i = 0; i < N; ++i) {
        const secp256k1_pubkey* in[2] = {&keys[i % keys.size()], &keys[(i + 1) % keys.size()]}; secp256k1_pubkey out; unsigned char c[33]; size_t lc = 33, h32 = 0; unsigned char h[33];
        secp256k1_ec_pubkey_combine(ctx, &out, in, 2); secp256k1_ec_pubkey_serialize(ctx, c, &lc, &out, SECP256K1_EC_COMPRESSED);
        CSHA256().Write(c, 33).Finalize(h); std::vector<unsigned char> v(h, h + 32); ScriptError e;
        if (CheckSignatureEncoding(v, F(SCRIPT_VERIFY_DERSIG), &e)) ++hits; (void)h32;
    }
    auto t6 = clk::now(); std::cout << "BENCH candidate_test(point_add+affine+serialize+SHA256+DERcheck)_ns=" << ns(t5, t6, N) << " der_hits=" << hits << "\n";
    unsigned char m33[33] = {2}; auto t7 = clk::now(); for (long i = 0; i < N * 10; ++i) { unsigned char h[32]; m33[1] = (unsigned char)i; CSHA256().Write(m33, 33).Finalize(h); sink ^= h[0]; }
    auto t8 = clk::now(); std::cout << "BENCH sha256_33B_ns=" << ns(t7, t8, N * 10) << "\n"; (void)sink; secp256k1_context_destroy(ctx); return 0;
}
int main(int argc, char** argv) {
    std::string m = argc > 1 ? argv[1] : "";
    if (m == "verify" && argc == 7) return Verify(argc, argv);
    if (m == "mult" && argc == 3) return Mult(argc, argv);
    if (m == "bench" && argc == 3) return Bench(argc, argv);
    if (m == "zkeys" && argc == 7) return ZKeys(argc, argv);
    if (m == "corr" && argc == 5) return Corr(argc, argv);
    std::cerr << "usage: verify <txhexfile> <nIn> <spkhex> <amount> <flagset> | mult <rmax>\n"; return 2;
}
