//! Independent experimental Rust implementation of the C2-EXP-1 public-data components.
//!
//! UNQUALIFIED. Synthetic public data only. Public hashing, frame processing and offline
//! verification only; no signing, key generation or recovery. QSEC128 is NOT ESTABLISHED.
#![forbid(unsafe_code)]

pub mod big;
pub mod codec;
pub mod error;
pub mod frame;
pub mod hash;
pub mod size;
pub mod vectors;
pub mod verify;
pub mod witness;

pub use error::Reject;
