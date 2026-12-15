#pragma once
// Experimental c2 kernel per NATIVE-006 KERNEL-FEASIBILITY s2. UNQUALIFIED: no real keys or funds.
#include <openssl/evp.h>
#include <algorithm>
#include <array>
#include <cstdint>
#include <span>
#include <stdexcept>
#include <vector>
namespace bqs::c2 {
using u8 = std::uint8_t;
using Bytes = std::vector<u8>;
using H64 = std::array<u8, 64>;
struct Reject : std::runtime_error { using std::runtime_error::runtime_error; };
inline void need(bool ok, const char* why) { if (!ok) throw Reject(why); }
inline constexpr u8 kProfile = 0xC2;
enum class Role : u8 { Leaf = 0x05, Node = 0x07, Program = 0x08, Rank = 0x20, Chain = 0x21, Top = 0x22 };
inline void put(Bytes& b, std::span<const u8> s) { b.insert(b.end(), s.begin(), s.end()); }
inline void be(Bytes& b, std::uint64_t v, int n) { while (n--) b.push_back(u8(v >> (8 * n))); }
// H_r(args) = SHA-512(ASCII "BQSF" || profile || r || args), one oracle for all roles.
inline H64 H(Role r, std::span<const u8> a) {
  H64 o{}; unsigned n = 0; const u8 pre[6] = {'B', 'Q', 'S', 'F', kProfile, u8(r)};
  EVP_MD_CTX* c = EVP_MD_CTX_new();
  bool ok = c && EVP_DigestInit_ex(c, EVP_sha512(), nullptr) && EVP_DigestUpdate(c, pre, 6) &&
            EVP_DigestUpdate(c, a.data(), a.size()) && EVP_DigestFinal_ex(c, o.data(), &n) && n == 64;
  EVP_MD_CTX_free(c);
  if (!ok) throw std::runtime_error("provider");
  return o;
}
template <std::size_t N> std::array<u8, N> F(Role r, std::span<const u8> a) {
  auto h = H(r, a); std::array<u8, N> o; std::copy_n(h.begin(), N, o.begin()); return o;
}
}  // namespace bqs::c2
