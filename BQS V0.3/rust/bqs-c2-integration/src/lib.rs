//! Experimental integration of the C2-EXP-1 public-data components (`bqs-c2-exp1`) with the abstract
//! lifecycle model (`bqs-c2-lifecycle`), per docs/COMPONENT-INTERFACES.md.
//!
//! Synthetic public fixtures and mock metadata only. No signing, keys, secret recovery, wallets or live
//! authorization. Public verdicts are never derived from, and never mutate, lifecycle state.
#![forbid(unsafe_code)]

pub mod error;
pub mod harness;
pub mod public;
pub mod registry;
