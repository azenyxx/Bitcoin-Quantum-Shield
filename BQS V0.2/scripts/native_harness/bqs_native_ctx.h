// BQS-001 CP8A — C ABI for the immutable shared transaction-authorization context (Rust: crates/bqs-native/src/ctx.rs).
// EXPERIMENTAL / REGTEST-RESEARCH ONLY.
// Handle invariants: created only by bqs_ctx_create; read-only and shareable across threads until exactly one
// bqs_ctx_destroy; never destroyed while a verification using it is in flight (RAII owner outlives all checkers).
#pragma once
#include <cstddef>
#include <cstdint>
#include <memory>
extern "C" {
struct BqsCtx;
int32_t bqs_ctx_create(const uint8_t* tx, size_t tx_len, const uint8_t* spent, size_t spent_len, uint32_t mode, BqsCtx** out, uint32_t* detail);
int32_t bqs_ctx_verify_input(const BqsCtx* ctx, const uint8_t* wtxid32, uint32_t n_in, uint32_t* detail);
void bqs_ctx_destroy(BqsCtx* ctx);
size_t bqs_counters_snapshot(uint64_t* out, size_t n);
void bqs_counters_reset();
}
inline constexpr uint32_t BQS_MODE_320_ONLY = 1;       // BQS-320-HIGH only (experimental consensus mode)
inline constexpr uint32_t BQS_MODE_RESEARCH_256_320 = 2; // + historical BQS-256-REFERENCE (comparison/regression only)
struct BqsCtxDeleter { void operator()(BqsCtx* c) const noexcept { bqs_ctx_destroy(c); } };
using BqsCtxPtr = std::unique_ptr<BqsCtx, BqsCtxDeleter>;
// The experimental interpreter cross-casts the signature checker to this interface. Implementations must be immutable,
// must derive the wtxid from the SAME transaction the checker validates, and must hold a context built from that
// transaction and its UTXO-provided spent outputs (PrecomputedTransactionData::m_spent_outputs in a node).
class BqsContextProvider {
public:
    virtual ~BqsContextProvider() = default;
    virtual const BqsCtx* BqsContext() const noexcept = 0;
    virtual const unsigned char* BqsWtxid() const noexcept = 0; // 32 bytes, internal byte order
    virtual uint32_t BqsInputIndex() const noexcept = 0;
};
