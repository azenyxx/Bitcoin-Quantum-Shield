#pragma once
#include "hash.hpp"
namespace bqs::c2 {
inline constexpr std::uint64_t kMaxMoney = 2100000000000000ULL;
struct Coin { std::uint64_t amount; Bytes script; };
// Node-validated context. A wallet-supplied digest is never accepted.
struct Context { std::array<u8, 32> genesis; Bytes stripped; std::uint32_t index; std::vector<Coin> coins; };
struct Reader {
  std::span<const u8> b; std::size_t p;
  std::span<const u8> take(std::uint64_t n) { need(n <= b.size() - p, "truncated"); auto s = b.subspan(p, n); p += n; return s; }
  std::uint64_t le(int n) { auto s = take(n); std::uint64_t v = 0; while (n--) { v = (v << 8) | s[n]; } return v; }
  std::uint64_t cs() {
    u8 f = take(1)[0];
    if (f < 253) return f;
    int n = f == 253 ? 2 : f == 254 ? 4 : 8; std::uint64_t v = le(n);
    need(v >= (n == 2 ? 253ULL : n == 4 ? 0x10000ULL : 0x100000000ULL), "noncanonical CompactSize");
    return v;
  }
};
// PF-EXP s2: M = "BQSFTX"||G||profile||u64(|T|)||T||u32(i)||u32(n)||concat(LE64(amount)||u64(|script|)||script)
inline Bytes frame(const Context& c) {
  Reader r{c.stripped, 0}; r.take(4);
  std::uint64_t n = r.cs(); need(n > 0 && n <= c.stripped.size(), "inputs");
  std::vector<std::array<u8, 36>> ops; std::uint64_t sel = 1;  // fixed-width outpoints (R1)
  for (std::uint64_t i = 0; i < n; ++i) {
    auto o = r.take(36); std::array<u8, 36> op; std::copy(o.begin(), o.end(), op.begin()); ops.push_back(op);
    std::uint64_t l = r.cs(); r.take(l); r.take(4);
    if (i == c.index) sel = l;
  }
  std::uint64_t m = r.cs(); need(m <= c.stripped.size(), "outputs");
  for (std::uint64_t i = 0; i < m; ++i) { need(r.le(8) <= kMaxMoney, "amount"); r.take(r.cs()); }
  r.take(4); need(r.p == c.stripped.size(), "trailing bytes");
  need(c.index < n && c.coins.size() == n, "coins");
  need(sel == 0, "selected scriptSig not empty");
  auto s = ops; std::sort(s.begin(), s.end()); need(std::adjacent_find(s.begin(), s.end()) == s.end(), "duplicate outpoint");
  Bytes M{'B', 'Q', 'S', 'F', 'T', 'X'}; put(M, c.genesis); M.push_back(kProfile);
  be(M, c.stripped.size(), 8); put(M, c.stripped); be(M, c.index, 4); be(M, n, 4);
  for (auto& k : c.coins) {
    need(k.amount <= kMaxMoney, "amount");
    for (int i = 0; i < 8; ++i) M.push_back(u8(k.amount >> (8 * i)));
    be(M, k.script.size(), 8); put(M, k.script);
  }
  return M;
}
}  // namespace bqs::c2
