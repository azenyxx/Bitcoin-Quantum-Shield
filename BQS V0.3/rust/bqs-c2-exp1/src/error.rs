//! Structured rejection reasons. Reasons are diagnostic, not normative (C2-EXP-1 §6).
use std::fmt;

/// Every failure path in this crate returns one of these values.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reject {
    /// Fixed-width arithmetic overflow or underflow.
    Overflow,
    /// A byte string does not fit the requested fixed width.
    Width { max: usize, got: usize },
    /// Rank outside `[0, |D|)`.
    RankRange,
    /// Digit vector outside D.
    Digits,
    /// Serialized witness length other than 3,069.
    WitnessLength(usize),
    /// Stack count or CompactSize prefix other than `01 fd f9 0b`.
    StackFraming,
    /// Profile byte other than 0xC2.
    Profile(u8),
    /// Public context violates PF-EXP §2.
    Context(&'static str),
    /// Spent script is not `53 28` followed by 40 bytes.
    SpentTemplate,
    /// Recomputed program differs from the spent program.
    ProgramMismatch,
    /// Malformed vector file.
    Fixture { line: usize, msg: String },
}

impl fmt::Display for Reject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for Reject {}
