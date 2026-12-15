//! Experimental C2-EXP-1 lifecycle and mock recovery model (ENGINEERING-005).
//!
//! Synthetic identifiers, public metadata and abstract transitions only. There is no secret
//! material, signing, key generation or cryptography here. Structural invariants are NOT
//! security guarantees; canonical A2 and every open obligation (including AUD2-HIST) are unchanged.
#![forbid(unsafe_code)]

pub mod error;
pub mod journal;
pub mod model;
pub mod recovery;
pub mod table;

pub use error::Reject;
