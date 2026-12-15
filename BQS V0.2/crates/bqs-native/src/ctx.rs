//! BQS-001 CP8A — immutable shared transaction-authorization context and context-handle FFI.
//! EXPERIMENTAL RESEARCH CODE (synthetic regtest-style validation only). Not for any public network.
//!
//! Invariants:
//! * A `TxAuthContext` OWNS the exact transaction bytes' parse, the spent outputs, the consensus mode and the
//!   BQSAM v2 transaction commitment (SHA-512 txctx, computed once). It is never mutated after construction
//!   (no interior mutability), hence `Sync`: concurrent read-only verification is safe.
//! * Stale-context protection: `wtxid = SHA256d(raw tx bytes)` is stored; callers pass the wtxid of the
//!   transaction they are validating and any mismatch is rejected (ContextMismatch). The spent outputs are bound
//!   through the commitment itself; a context built from an altered spent set yields a different commitment.
//! * Missing context (spent count != input count, null pointers) fails closed. There is no fallback to stock
//!   witness-v3 (anyone-can-spend) semantics anywhere in this module.
use crate::*;
use sha2::{Digest, Sha256};

pub const CTX_MAGIC: u64 = 0x4251_5343_5458_3841; // "BQSCTX8A" (best-effort use-after-destroy tripwire, NOT a safety guarantee)
pub const MAX_SPENT_BYTES: usize = 16_000_000;
pub const CTX_BIND_TAG: &[u8] = b"BQS-CTX-BIND/v1";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum ConsensusMode { Bqs320Only = 1, Research256And320 = 2 }
impl ConsensusMode { pub fn from_u32(v: u32) -> Option<Self> { match v { 1 => Some(Self::Bqs320Only), 2 => Some(Self::Research256And320), _ => None } } }

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CtxError { Native(NativeError), CountMismatch { inputs: usize, spent: usize }, BadMode(u32), ContextMismatch, ProfileNotPermitted, InputIndex, BadMagic, Bounds, ModeMismatch, SpentMismatch }
impl CtxError {
    pub fn code(&self) -> u32 {
        match self { Self::Native(e) => error_code(e), Self::CountMismatch { .. } => 101, Self::BadMode(_) => 102, Self::ContextMismatch => 103,
            Self::ProfileNotPermitted => 104, Self::InputIndex => 105, Self::BadMagic => 106, Self::Bounds => 107, Self::ModeMismatch => 108, Self::SpentMismatch => 109 }
    }
}
pub fn sha256d(b: &[u8]) -> [u8; 32] { let a = Sha256::digest(b); let mut o = [0u8; 32]; o.copy_from_slice(&Sha256::digest(a)); o }

pub struct TxAuthContext { magic: u64, mode: ConsensusMode, tx: Tx, spent: Vec<TxOut>, wtxid: [u8; 32], txctx320: Option<[u8; 64]>, binding: [u8; 32] }

impl TxAuthContext {
    /// Prepare once per transaction: 1 tx parse, 1 spent parse, at most 1 SHA-512 context commitment.
    pub fn new(tx_bytes: &[u8], spent_bytes: &[u8], mode_raw: u32) -> Result<Self, CtxError> {
        let mode = ConsensusMode::from_u32(mode_raw).ok_or(CtxError::BadMode(mode_raw))?;
        if tx_bytes.is_empty() || tx_bytes.len() > MAX_TX_BYTES || spent_bytes.len() > MAX_SPENT_BYTES { return Err(CtxError::Bounds); }
        let tx = parse_tx(tx_bytes).map_err(CtxError::Native)?;
        let spent = parse_spent(spent_bytes).map_err(CtxError::Native)?;
        if spent.len() != tx.inputs.len() { return Err(CtxError::CountMismatch { inputs: tx.inputs.len(), spent: spent.len() }); }
        let has320 = spent.iter().any(|o| o.script.len() == 42 && o.script[0] == OP_3 && o.script[1] == OP_PUSH40);
        let txctx320 = if has320 { Some(txctx_hash_320(&tx, &spent).map_err(CtxError::Native)?) } else { None };
        let wtxid = sha256d(tx_bytes);
        let mut h = Sha256::new(); h.update([CTX_BIND_TAG.len() as u8]); h.update(CTX_BIND_TAG); h.update((mode as u32).to_le_bytes()); h.update(wtxid); h.update(Sha256::digest(spent_bytes));
        let mut binding = [0u8; 32]; binding.copy_from_slice(&h.finalize());
        counters::inc(&counters::CTX_CREATE, 1);
        Ok(Self { magic: CTX_MAGIC, mode, tx, spent, wtxid, txctx320, binding })
    }
    pub fn wtxid(&self) -> &[u8; 32] { &self.wtxid }
    pub fn binding(&self) -> &[u8; 32] { &self.binding }
    pub fn mode(&self) -> ConsensusMode { self.mode }
    pub fn n_inputs(&self) -> usize { self.tx.inputs.len() }
    pub fn txctx320(&self) -> Option<&[u8; 64]> { self.txctx320.as_ref() }
    pub fn tx(&self) -> &Tx { &self.tx }
    /// Read-only, per-input verification against the shared context. Only witness-v3 programs are accepted as input here;
    /// the caller (Core hook) must only call this for NATIVE (non-P2SH-wrapped) witness version 3.
    pub fn verify_input(&self, expected_wtxid: Option<&[u8; 32]>, idx: usize) -> Result<(), CtxError> {
        if self.magic != CTX_MAGIC { return Err(CtxError::BadMagic); }
        if let Some(w) = expected_wtxid { if w != &self.wtxid { return Err(CtxError::ContextMismatch); } }
        if idx >= self.tx.inputs.len() { return Err(CtxError::InputIndex); }
        let cfg = ExpConfig { enabled: true, ..Default::default() };
        let s = &self.spent[idx].script;
        if s.len() < 2 || s[0] != OP_3 { return Err(CtxError::Native(NativeError::NotNativeOutput)); }
        match (s.len(), s[1]) {
            (42, OP_PUSH40) => { let c = self.txctx320.as_ref().ok_or(CtxError::ContextMismatch)?; verify_input_320_core(&cfg, &self.tx, &self.spent, idx, Some(c)).map_err(CtxError::Native) }
            (34, 0x20) => match self.mode {
                ConsensusMode::Bqs320Only => Err(CtxError::ProfileNotPermitted),
                ConsensusMode::Research256And320 => verify_input(&cfg, &self.tx, &self.spent, idx).map_err(CtxError::Native), // historical reference profile: uncached BQSAM v1
            },
            _ => Err(CtxError::Native(NativeError::ProgramLength(s.len() - 2))),
        }
    }
}
impl TxAuthContext {
    /// CP8B (F-71/F-72): verification bound to the COMPLETE external identity supplied by Core from its own immutable data:
    /// transaction (wtxid), consensus mode, input index, and the exact spent output (value + scriptPubKey) of that input.
    /// Other inputs' spent outputs are bound through the SHA-512 txctx commitment computed once at creation. No per-input
    /// whole-context hashing is added; historical BQSAM v2 bytes are unchanged.
    pub fn verify_input_bound(&self, w: &[u8; 32], mode: u32, idx: usize, spent_value: i64, spent_spk: &[u8]) -> Result<(), CtxError> {
        if self.magic != CTX_MAGIC { return Err(CtxError::BadMagic); }
        if w != &self.wtxid { return Err(CtxError::ContextMismatch); }
        if mode != self.mode as u32 { return Err(CtxError::ModeMismatch); }
        if idx >= self.tx.inputs.len() { return Err(CtxError::InputIndex); }
        let o = &self.spent[idx];
        if spent_value < 0 || o.value != spent_value as u64 || o.script.as_slice() != spent_spk { return Err(CtxError::SpentMismatch); }
        self.verify_input(None, idx)
    }
}
impl Drop for TxAuthContext { fn drop(&mut self) { self.magic = 0; counters::inc(&counters::CTX_DESTROY, 1); } }

// ------------------------------------------------------------------ C ABI (opaque handle)
/// Opaque handle. Contract: created only by `bqs_ctx_create`; valid until exactly one `bqs_ctx_destroy`; may be shared
/// read-only across threads between those two calls; the caller must not destroy while any verification is in flight.
#[repr(C)]
pub struct BqsCtx { _private: [u8; 0] }
fn guard<F: FnOnce() -> (i32, u32)>(f: F) -> (i32, u32) { std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).unwrap_or((-9, 0)) }
unsafe fn put(detail: *mut u32, d: u32) { if !detail.is_null() { unsafe { *detail = d; } } }

/// rc: 0 ok (*out = handle) | -1 null | -2 length bounds | -3 parse | -5 spent count mismatch | -6 bad mode | -9 panic. On failure *out = NULL.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bqs_ctx_create(tx: *const u8, tx_len: usize, spent: *const u8, spent_len: usize, mode: u32, out: *mut *mut BqsCtx, detail: *mut u32) -> i32 {
    if out.is_null() { unsafe { put(detail, 0); } return -1; }
    unsafe { *out = std::ptr::null_mut(); }
    let mut handle: *mut BqsCtx = std::ptr::null_mut();
    let (rc, d) = guard(|| {
        if tx.is_null() || spent.is_null() { return (-1, 0); }
        if tx_len == 0 || tx_len > MAX_TX_BYTES || spent_len > MAX_SPENT_BYTES { return (-2, 0); }
        // SAFETY: non-null; caller guarantees tx_len / spent_len readable bytes (documented contract; not checkable).
        let txb = unsafe { std::slice::from_raw_parts(tx, tx_len) };
        let spb = unsafe { std::slice::from_raw_parts(spent, spent_len) };
        match TxAuthContext::new(txb, spb, mode) {
            Ok(c) => { handle = Box::into_raw(Box::new(c)) as *mut BqsCtx; (0, 0) }
            Err(e) => (match e { CtxError::BadMode(_) => -6, CtxError::CountMismatch { .. } => -5, CtxError::Bounds => -2, _ => -3 }, e.code()),
        }
    });
    unsafe { *out = handle; put(detail, d); }
    rc
}
/// rc: 0 valid | 1 invalid (detail = code) | -1 null | -7 bad magic | -8 context/wtxid mismatch (stale) | -9 panic.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bqs_ctx_verify_input(ctx: *const BqsCtx, wtxid: *const u8, n_in: u32, detail: *mut u32) -> i32 {
    let (rc, d) = guard(|| {
        if ctx.is_null() || wtxid.is_null() { return (-1, 0); }
        // SAFETY: caller contract: ctx from bqs_ctx_create and not yet destroyed; wtxid points to 32 readable bytes.
        let c = unsafe { &*(ctx as *const TxAuthContext) };
        let w = unsafe { &*(wtxid as *const [u8; 32]) };
        match c.verify_input(Some(w), n_in as usize) { Ok(()) => (0, 0), Err(CtxError::ContextMismatch) => (-8, 103), Err(CtxError::BadMagic) => (-7, 106), Err(e) => (1, e.code()) }
    });
    unsafe { put(detail, d); }
    rc
}
/// CP8B node entry point. rc: 0 valid | 1 invalid (detail = code; 108 mode, 109 spent mismatch) | -1 null | -2 spk too long
/// | -7 bad magic | -8 wtxid mismatch | -9 panic. Optional trace to stderr when BQS_CP8B_TRACE is set (evidence only).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bqs_ctx_verify_input_v2(ctx: *const BqsCtx, wtxid: *const u8, mode: u32, n_in: u32, spent_value: i64, spent_spk: *const u8, spent_spk_len: usize, detail: *mut u32) -> i32 {
    let (rc, d) = guard(|| {
        if ctx.is_null() || wtxid.is_null() || spent_spk.is_null() { return (-1, 0); }
        if spent_spk_len > 10_000 { return (-2, 107); }
        // SAFETY: caller contract (see FFI-SAFETY-ANALYSIS): live handle; 32 readable bytes; spent_spk_len readable bytes.
        let c = unsafe { &*(ctx as *const TxAuthContext) };
        let w = unsafe { &*(wtxid as *const [u8; 32]) };
        let spk = unsafe { std::slice::from_raw_parts(spent_spk, spent_spk_len) };
        match c.verify_input_bound(w, mode, n_in as usize, spent_value, spk) { Ok(()) => (0, 0), Err(CtxError::ContextMismatch) => (-8, 103), Err(CtxError::BadMagic) => (-7, 106), Err(e) => (1, e.code()) }
    });
    if std::env::var_os("BQS_CP8B_TRACE").is_some() { eprintln!("BQS-CP8B verify n={} rc={} detail={}", n_in, rc, d); }
    unsafe { put(detail, d); }
    rc
}
/// Releases a handle. NULL is a no-op. Double destroy is undefined behaviour (contract).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bqs_ctx_destroy(ctx: *mut BqsCtx) {
    if ctx.is_null() { return; }
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| drop(unsafe { Box::from_raw(ctx as *mut TxAuthContext) })));
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bqs_counters_snapshot(out: *mut u64, n: usize) -> usize {
    let s = counters::snapshot(); if out.is_null() { return s.len(); }
    let m = n.min(s.len()); for (i, v) in s.iter().enumerate().take(m) { unsafe { *out.add(i) = *v; } } m
}
#[unsafe(no_mangle)]
pub extern "C" fn bqs_counters_reset() { counters::reset(); }
