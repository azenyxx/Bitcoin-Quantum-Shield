#pragma once
#include "hash.hpp"
namespace bqs::c2 {
__extension__ typedef unsigned __int128 u128;
inline constexpr int kN = 53, kD = 1024, kSum = 27109, kLimbs = 9;
using Big = std::array<std::uint64_t, kLimbs>;  // little-endian 64-bit limbs
using Digits = std::array<std::uint16_t, kN>;
inline void add(Big& a, const Big& b) { u128 c = 0; for (int i = 0; i < kLimbs; ++i) { c += u128(a[i]) + b[i]; a[i] = std::uint64_t(c); c >>= 64; } }
inline void sub(Big& a, const Big& b) { std::uint64_t br = 0; for (int i = 0; i < kLimbs; ++i) { u128 t = u128(a[i]) - b[i] - br; a[i] = std::uint64_t(t); br = std::uint64_t(t >> 64) ? 1 : 0; } }
inline bool less(const Big& a, const Big& b) { for (int i = kLimbs - 1; i >= 0; --i) { if (a[i] != b[i]) return a[i] < b[i]; } return false; }
inline Big fromBE(const H64& h) { Big r{}; for (int k = 0; k < 64; ++k) { r[(63 - k) / 8] |= std::uint64_t(h[k]) << (8 * ((63 - k) % 8)); } return r; }
// D = {x in [0,1023]^53 : sum x = 27109}; lexicographic, coordinate 0 most significant.
class Codec {
  std::vector<Big> t_;  // t_(k,s) = #vectors of length k, sum s
  const Big& n(int k, int s) const { return t_[std::size_t(k) * (kSum + 1) + s]; }
 public:
  Codec() : t_(std::size_t(kN + 1) * (kSum + 1)) {
    t_[0][0] = 1;
    for (int k = 1; k <= kN; ++k) {
      Big run{};
      for (int s = 0; s <= kSum; ++s) {
        add(run, n(k - 1, s));
        if (s >= kD) sub(run, n(k - 1, s - kD));
        t_[std::size_t(k) * (kSum + 1) + s] = run;
      }
    }
  }
  const Big& size() const { return n(kN, kSum); }
  Digits unrank(Big r) const {
    need(less(r, size()), "rank range");
    Digits x{}; int rem = kSum;
    for (int j = 0; j < kN; ++j) {
      int d = 0;
      for (;; ++d) {
        need(d < kD && d <= rem, "rank");
        const Big& c = n(kN - 1 - j, rem - d);
        if (less(r, c)) break;
        sub(r, c);
      }
      x[j] = std::uint16_t(d); rem -= d;
    }
    need(rem == 0, "rank");
    return x;
  }
  Big rank(const Digits& x) const {
    Big r{}; int rem = kSum;
    for (int j = 0; j < kN; ++j) {
      need(x[j] < kD && x[j] <= rem, "digits");
      for (int d = 0; d < x[j]; ++d) add(r, n(kN - 1 - j, rem - d));
      rem -= x[j];
    }
    need(rem == 0, "digits");
    return r;
  }
};
inline const Codec& codec() { static const Codec c; return c; }
// Digits of M*: H_20(u64(|M*|) || M*) read as a big-endian 512-bit rank (< 2^512 < |D|).
inline Digits digits(std::span<const u8> mstar) { Bytes a; be(a, mstar.size(), 8); put(a, mstar); return codec().unrank(fromBE(H(Role::Rank, a))); }
}  // namespace bqs::c2
