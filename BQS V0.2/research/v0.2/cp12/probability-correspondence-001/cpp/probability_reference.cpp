// CP12.4 independent C++17 reference for exact finite probability fixtures.
// Exact rationals over overflow-checked 64-bit integers (no GMP). Synthetic data only.
// Build: g++ -std=c++17 -O2 -Wall -Wextra -Wpedantic -Werror probability_reference.cpp -o probability_reference
#include <iostream>
#include <limits>
#include <map>
#include <numeric>
#include <set>
#include <stdexcept>
#include <string>
#include <tuple>
#include <utility>
#include <vector>

using i64 = long long;
using u32 = unsigned;
struct Err : std::runtime_error { using std::runtime_error::runtime_error; };

static i64 mul(i64 a, i64 b) { i64 r; if (__builtin_mul_overflow(a, b, &r)) throw Err("Overflow"); return r; }
static i64 add(i64 a, i64 b) { i64 r; if (__builtin_add_overflow(a, b, &r)) throw Err("Overflow"); return r; }

struct Q { i64 n = 0, d = 1; };
// Arithmetic contract (CP12.5, SUP-12.4-01): mk() accepts any signed 64-bit numerator and
// denominator, including INT64_MIN. Reduction uses unsigned magnitudes, so no signed
// negation (and no signed-overflow undefined behaviour) occurs. The reduced value must be
// representable: denominator in [1, INT64_MAX], numerator in [INT64_MIN, INT64_MAX];
// otherwise "Unrepresentable". Operators stay checked: an intermediate product or sum that
// overflows is rejected as "Overflow" even if the reduced mathematical result would fit.
using u64 = unsigned long long;
static u64 mag(i64 x) { return x < 0 ? 0ULL - static_cast<u64>(x) : static_cast<u64>(x); }
static Q mk(i64 n, i64 d) {
    if (d == 0) throw Err("MalformedRational");
    if (n == 0) return {0, 1};
    const bool neg = (n < 0) != (d < 0);
    u64 nm = mag(n), dm = mag(d);
    const u64 g = std::gcd(nm, dm);
    nm /= g;
    dm /= g;
    const u64 lim = static_cast<u64>(std::numeric_limits<i64>::max());
    if (dm > lim || (!neg && nm > lim) || (neg && nm > lim + 1)) throw Err("Unrepresentable");
    if (neg && nm == lim + 1) return {std::numeric_limits<i64>::min(), static_cast<i64>(dm)};
    return {neg ? -static_cast<i64>(nm) : static_cast<i64>(nm), static_cast<i64>(dm)};
}
static Q operator+(Q a, Q b) { return mk(add(mul(a.n, b.d), mul(b.n, a.d)), mul(a.d, b.d)); }
static Q operator-(Q a, Q b) { return mk(add(mul(a.n, b.d), mul(mul(b.n, -1), a.d)), mul(a.d, b.d)); }
static Q operator*(Q a, Q b) { return mk(mul(a.n, b.n), mul(a.d, b.d)); }
static Q operator/(Q a, Q b) { if (b.n == 0) throw Err("DivisionByZero"); return mk(mul(a.n, b.d), mul(a.d, b.n)); }
static bool operator<(Q a, Q b) { return mul(a.n, b.d) < mul(b.n, a.d); }
static bool operator==(Q a, Q b) { return a.n == b.n && a.d == b.d; }
static std::string str(Q a) { return std::to_string(a.n) + "/" + std::to_string(a.d); }

using Raw = std::pair<i64, i64>;
using Fn = std::map<u32, Raw>;
struct Dist { std::map<u32, Q> w; };

static Dist dist(const std::vector<std::tuple<u32, i64, i64>>& in) {
    if (in.empty()) throw Err("Empty");
    Dist d;
    Q total;
    for (const auto& [o, n, den] : in) {
        Q q = mk(n, den);
        if (q.n < 0) throw Err("NegativeWeight");
        if (!d.w.emplace(o, q).second) throw Err("DuplicateOutcome");
        total = total + q;
    }
    if (!(total == mk(1, 1))) throw Err("NotNormalized");
    return d;
}
static Q mass(const Dist& d, const std::vector<u32>& s) {
    std::set<u32> seen;
    Q m;
    for (u32 o : s) {
        auto it = d.w.find(o);
        if (it == d.w.end()) throw Err("UnknownOutcome");
        if (!seen.insert(o).second) throw Err("DuplicateOutcome");
        m = m + it->second;
    }
    return m;
}
static Q prob(const Dist& d, const std::vector<u32>& s) { return mass(d, s); }
static Q cond(const Dist& d, const std::vector<u32>& a, const std::vector<u32>& c) {
    Q pc = mass(d, c);
    if (pc.n == 0) throw Err("ZeroMass");
    mass(d, a);
    std::set<u32> cs(c.begin(), c.end());
    std::vector<u32> both;
    for (u32 o : a) if (cs.count(o)) both.push_back(o);
    return mass(d, both) / pc;
}
static std::map<u32, Q> values(const Dist& d, const Fn& f, Raw lo, Raw hi) {
    Q l = mk(lo.first, lo.second), h = mk(hi.first, hi.second);
    if (h < l) throw Err("InvalidBounds");
    for (const auto& kv : f) if (!d.w.count(kv.first)) throw Err("UnknownOutcome");
    std::map<u32, Q> out;
    for (const auto& kv : d.w) {
        auto it = f.find(kv.first);
        if (it == f.end()) throw Err("MissingValue");
        Q x = mk(it->second.first, it->second.second);
        if (x < l || h < x) throw Err("ValueOutOfBounds");
        out[kv.first] = x;
    }
    return out;
}
static Q expect(const Dist& d, const Fn& f, Raw lo, Raw hi) {
    auto v = values(d, f, lo, hi);
    Q e;
    for (const auto& kv : d.w) e = e + kv.second * v[kv.first];
    return e;
}
static Q variance(const Dist& d, const Fn& f, Raw lo, Raw hi) {
    auto v = values(d, f, lo, hi);
    Q mu = expect(d, f, lo, hi), s;
    for (const auto& kv : d.w) { Q t = v[kv.first] - mu; s = s + kv.second * t * t; }
    return s;
}
static Dist marginal(const Dist& d, const std::vector<std::pair<u32, u32>>& m) {
    std::map<u32, u32> map;
    for (const auto& [a, b] : m) {
        if (!d.w.count(a)) throw Err("UnknownOutcome");
        auto it = map.find(a);
        if (it != map.end()) throw Err(it->second == b ? "DuplicateOutcome" : "InconsistentMapping");
        map[a] = b;
    }
    std::map<u32, Q> acc;
    for (const auto& kv : d.w) {
        auto it = map.find(kv.first);
        if (it == map.end()) throw Err("MissingMapping");
        acc[it->second] = acc[it->second] + kv.second;
    }
    std::vector<std::tuple<u32, i64, i64>> in;
    for (const auto& kv : acc) in.emplace_back(kv.first, kv.second.n, kv.second.d);
    return dist(in);
}
static Dist cond_dist(const Dist& d, const std::vector<u32>& c) {
    Q pc = mass(d, c);
    if (pc.n == 0) throw Err("ZeroMass");
    std::vector<std::tuple<u32, i64, i64>> in;
    for (u32 o : std::set<u32>(c.begin(), c.end())) { Q q = d.w.at(o) / pc; in.emplace_back(o, q.n, q.d); }
    return dist(in);
}

struct Joint { std::map<std::pair<u32, u32>, Q> c; std::set<u32> xs, ys; };
static Joint joint(const std::vector<std::tuple<u32, u32, i64, i64>>& in) {
    if (in.empty()) throw Err("Empty");
    Joint j;
    Q total;
    for (const auto& [x, y, n, den] : in) {
        Q q = mk(n, den);
        if (q.n < 0) throw Err("NegativeWeight");
        if (!j.c.emplace(std::make_pair(x, y), q).second) throw Err("DuplicatePair");
        j.xs.insert(x); j.ys.insert(y);
        total = total + q;
    }
    if (!(total == mk(1, 1))) throw Err("NotNormalized");
    return j;
}
static Q cell(const Joint& j, u32 x, u32 y) { auto it = j.c.find({x, y}); return it == j.c.end() ? Q{} : it->second; }
static Q mx(const Joint& j, u32 x) { Q s; for (u32 y : j.ys) s = s + cell(j, x, y); return s; }
static Q my(const Joint& j, u32 y) { Q s; for (u32 x : j.xs) s = s + cell(j, x, y); return s; }
static Dist marg_x(const Joint& j) { std::vector<std::tuple<u32, i64, i64>> in; for (u32 x : j.xs) { Q q = mx(j, x); in.emplace_back(x, q.n, q.d); } return dist(in); }
static Dist marg_y(const Joint& j) { std::vector<std::tuple<u32, i64, i64>> in; for (u32 y : j.ys) { Q q = my(j, y); in.emplace_back(y, q.n, q.d); } return dist(in); }
static Dist y_given_x(const Joint& j, u32 x) {
    if (!j.xs.count(x)) throw Err("UnknownX");
    Q px = mx(j, x);
    if (px.n == 0) throw Err("ZeroMass");
    std::vector<std::tuple<u32, i64, i64>> in;
    for (u32 y : j.ys) { Q q = cell(j, x, y) / px; in.emplace_back(y, q.n, q.d); }
    return dist(in);
}
static Dist x_given_y(const Joint& j, u32 y) {
    if (!j.ys.count(y)) throw Err("UnknownY");
    Q py = my(j, y);
    if (py.n == 0) throw Err("ZeroMass");
    std::vector<std::tuple<u32, i64, i64>> in;
    for (u32 x : j.xs) { Q q = cell(j, x, y) / py; in.emplace_back(x, q.n, q.d); }
    return dist(in);
}
static bool indep(const Joint& j) {
    for (u32 x : j.xs) for (u32 y : j.ys) if (!(cell(j, x, y) == mx(j, x) * my(j, y))) return false;
    return true;
}
static Q cov(const Joint& j, const Fn& f, Raw fl, Raw fh, const Fn& g, Raw gl, Raw gh) {
    Dist a = marg_x(j), b = marg_y(j);
    Q ef = expect(a, f, fl, fh), eg = expect(b, g, gl, gh);
    auto fv = values(a, f, fl, fh), gv = values(b, g, gl, gh);
    Q efg;
    for (const auto& kv : j.c) efg = efg + kv.second * fv[kv.first.first] * gv[kv.first.second];
    return efg - ef * eg;
}
static bool math_equivalent(const Joint& a, const Joint& b) {
    if (a.xs != b.xs || a.ys != b.ys) return false;
    for (u32 x : a.xs) for (u32 y : a.ys) if (!(cell(a, x, y) == cell(b, x, y))) return false;
    return true;
}
static bool struct_equal(const Joint& a, const Joint& b) {
    if (a.c.size() != b.c.size()) return false;
    for (const auto& kv : a.c) { auto it = b.c.find(kv.first); if (it == b.c.end() || !(it->second == kv.second)) return false; }
    return true;
}

int main() {
    const std::vector<std::tuple<u32, i64, i64>> DIE{{1, 1, 6}, {2, 1, 6}, {3, 1, 6}, {4, 1, 6}, {5, 1, 6}, {6, 1, 6}};
    const std::vector<std::tuple<u32, i64, i64>> WTD{{1, 1, 12}, {2, 1, 12}, {3, 1, 6}, {4, 1, 6}, {5, 1, 4}, {6, 1, 4}};
    const Fn FACE{{1, {1, 1}}, {2, {2, 1}}, {3, {3, 1}}, {4, {4, 1}}, {5, {5, 1}}, {6, {6, 1}}};
    const std::vector<std::tuple<u32, u32, i64, i64>> IND{{0, 0, 1, 8}, {0, 1, 3, 8}, {1, 0, 1, 12}, {1, 1, 1, 4}, {2, 0, 1, 24}, {2, 1, 1, 8}};
    const std::vector<std::tuple<u32, u32, i64, i64>> DEP{{0, 0, 1, 2}, {0, 1, 1, 6}, {1, 1, 1, 3}};
    auto DEPZ = DEP; DEPZ.emplace_back(1, 0, 0, 1);
    const std::vector<std::tuple<u32, u32, i64, i64>> ZC{{0, 1, 1, 3}, {1, 0, 1, 3}, {2, 1, 1, 3}};
    const Fn ID2{{0, {0, 1}}, {1, {1, 1}}}, ID3{{0, {0, 1}}, {1, {1, 1}}, {2, {2, 1}}}, SGN{{0, {-1, 1}}, {1, {0, 1}}, {2, {1, 1}}};
    const Raw Z{0, 1}, ONE{1, 1}, TWO{2, 1}, SIX{6, 1}, M1{-1, 1};
    auto B = [](bool b) { return std::string(b ? "true" : "false"); };
    Fn missing = FACE; missing.erase(3);
    Fn badg = ID2; badg[1] = {1, 0};
    std::vector<std::pair<const char*, std::string>> out;
    auto run = [&](const char* id, auto f) { try { out.emplace_back(id, f()); } catch (const Err& e) { out.emplace_back(id, std::string("ERR:") + e.what()); } };
    run("F01", [&] { return str(prob(dist(DIE), {2, 4, 6})); });
    run("F02", [&] { return str(prob(dist(WTD), {1, 2, 3})); });
    run("F03", [&] { return str(cond(dist(DIE), {1, 2, 3, 4}, {2, 4, 6})); });
    run("F04", [&] { return str(cond(dist(WTD), {6}, {5, 6})); });
    run("F05", [&] { return str(expect(dist(DIE), FACE, ONE, SIX)); });
    run("F06", [&] { return str(expect(dist(WTD), FACE, ONE, SIX)); });
    run("F07", [&] { return str(variance(dist(DIE), FACE, ONE, SIX)); });
    run("F08", [&] { return str(variance(dist(WTD), FACE, ONE, SIX)); });
    run("F09", [&] { return str(marginal(dist(WTD), {{1, 0}, {2, 0}, {3, 0}, {4, 1}, {5, 1}, {6, 1}}).w.at(1)); });
    run("F10", [&] { return str(cond_dist(dist(WTD), {4, 5, 6}).w.at(6)); });
    run("F11", [&] { return B(indep(joint(IND))); });
    run("F12", [&] { return str(marg_x(joint(IND)).w.at(1)); });
    run("F13", [&] { return str(cov(joint(IND), ID3, Z, TWO, ID2, Z, ONE)); });
    run("F14", [&] { return B(indep(joint(DEP))); });
    run("F15", [&] { return str(cov(joint(DEP), ID2, Z, ONE, ID2, Z, ONE)); });
    run("F16", [&] { return str(y_given_x(joint(DEP), 0).w.at(0)); });
    run("F17", [&] { return str(x_given_y(joint(DEP), 1).w.at(1)); });
    run("F18", [&] { return str(cov(joint(ZC), SGN, M1, ONE, ID2, Z, ONE)); });
    run("F19", [&] { return B(indep(joint(ZC))); });
    run("F20", [&] { return "sparse=" + str(marg_y(joint(DEP)).w.at(0)) + " explicit=" + str(marg_y(joint(DEPZ)).w.at(0)); });
    run("F21", [&] { return "struct_equal=" + B(struct_equal(joint(DEP), joint(DEPZ))) + " math_equivalent=" + B(math_equivalent(joint(DEP), joint(DEPZ))); });
    run("F22", [&] { return str(dist({{0, 1, 2}, {1, 1, 3}}).w.at(0)); });
    run("F23", [&] { return str(dist({{0, 1, 0}, {1, 1, 1}}).w.at(0)); });
    run("F24", [&] { return str(dist({{0, -1, 2}, {1, 3, 2}}).w.at(0)); });
    run("F25", [&] { return str(cond(dist({{0, 1, 1}, {1, 0, 1}}), {1}, {1})); });
    run("F26", [&] { return str(x_given_y(joint({{0, 0, 1, 1}, {0, 1, 0, 1}}), 1).w.at(0)); });
    run("F27", [&] { return str(expect(dist(DIE), missing, ONE, SIX)); });
    run("F28", [&] { return str(expect(dist(DIE), FACE, SIX, ONE)); });
    run("F29", [&] { return str(dist({{0, 2, 4}, {1, -1, -2}}).w.at(0)); });
    run("F30", [&] { return str(cov(joint(DEP), ID2, Z, ONE, badg, Z, ONE)); });
    int failed = 0;
    auto check = [&](const char* name, bool ok) { std::cout << "CHECK " << name << ' ' << (ok ? "PASS" : "FAIL") << '\n'; if (!ok) ++failed; };
    auto throws = [](auto f, const char* what) { try { f(); } catch (const Err& e) { return std::string(e.what()) == what; } return false; };
    check("overflow_mul_rejected", throws([] { mul(9223372036854775807LL, 2); }, "Overflow"));
    check("overflow_add_rejected", throws([] { add(9223372036854775807LL, 1); }, "Overflow"));
    check("zero_denominator_rejected", throws([] { mk(1, 0); }, "MalformedRational"));
    check("canonical_sign_and_reduction", str(mk(-2, -4)) == "1/2" && str(mk(3, -6)) == "-1/2");
    constexpr i64 LO = std::numeric_limits<i64>::min(), HI = std::numeric_limits<i64>::max();
    check("b01_min_numerator", str(mk(LO, 1)) == "-9223372036854775808/1");
    check("b02_min_numerator_reduced", str(mk(LO, -2)) == "4611686018427387904/1");
    check("b03_min_denominator_unrepresentable", throws([&] { mk(1, LO); }, "Unrepresentable"));
    check("b04_min_denominator_reduced", str(mk(2, LO)) == "-1/4611686018427387904");
    check("b05_min_over_min", str(mk(LO, LO)) == "1/1");
    check("b06_min_over_minus_one_unrepresentable", throws([&] { mk(LO, -1); }, "Unrepresentable"));
    check("b07_max_values", str(mk(HI, 1)) == "9223372036854775807/1" && str(mk(HI, HI)) == "1/1" && str(mk(HI, -1)) == "-9223372036854775807/1" && str(mk(1, HI)) == "1/9223372036854775807");
    check("b08_zero_denominators", throws([] { mk(1, 0); }, "MalformedRational") && throws([] { mk(0, 0); }, "MalformedRational"));
    check("b09_negative_denominator_sign", str(mk(3, -6)) == "-1/2" && str(mk(-2, -4)) == "1/2" && str(mk(0, -5)) == "0/1");
    check("b10_canonical_reduction", str(mk(12, 18)) == "2/3" && str(mk(-12, 18)) == "-2/3");
    check("b11_add_overflow", throws([&] { (void)(mk(HI, 1) + mk(1, 1)); }, "Overflow"));
    check("b12_mul_overflow", throws([&] { (void)(mk(4611686018427387904LL, 1) * mk(2, 1)); }, "Overflow"));
    check("b13_sub_overflow", throws([&] { (void)(mk(-HI, 1) - mk(2, 1)); }, "Overflow") && throws([&] { (void)(mk(0, 1) - mk(LO, 1)); }, "Overflow"));
    check("b14_division_by_zero", throws([&] { (void)(mk(1, 2) / mk(0, 1)); }, "DivisionByZero"));
    check("b15_intermediate_overflow_with_representable_result", throws([&] { (void)(mk(1, HI) + mk(1, HI)); }, "Overflow"));
    check("b16_min_comparison", mk(LO, 1) < mk(0, 1) && !(mk(0, 1) < mk(LO, 1)));
    check("b17_supervisor_example_mk_min_1", str(mk(LO, 1)) == "-9223372036854775808/1");
    for (const auto& [id, v] : out) std::cout << "FIXTURE " << id << ' ' << v << '\n';
    return failed == 0 ? 0 : 1;
}
