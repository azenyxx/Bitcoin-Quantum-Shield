//! Structured rejection reasons for the lifecycle model.
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reject {
    AlreadyExists,
    Unknown,
    NotEnrolled,
    SlotOccupied,
    KeyConflict,
    Locked,
    Terminal,
    NotRecovering,
    SnapshotSeq,
    Sequence { expected: u64, got: u64 },
    Parse { line: usize, msg: &'static str },
    SnapshotAhead { snapshot: u64, journal: u64 },
    SnapshotMismatch,
    Replay { seq: u64, reason: Box<Reject> },
    NotQuarantined,
    InvalidInput(&'static str),
    CounterOverflow,
}

impl Reject {
    pub fn name(&self) -> &'static str {
        match self {
            Reject::AlreadyExists => "AlreadyExists",
            Reject::Unknown => "Unknown",
            Reject::NotEnrolled => "NotEnrolled",
            Reject::SlotOccupied => "SlotOccupied",
            Reject::KeyConflict => "KeyConflict",
            Reject::Locked => "Locked",
            Reject::Terminal => "Terminal",
            Reject::NotRecovering => "NotRecovering",
            Reject::SnapshotSeq => "SnapshotSeq",
            Reject::Sequence { .. } => "Sequence",
            Reject::Parse { .. } => "Parse",
            Reject::SnapshotAhead { .. } => "SnapshotAhead",
            Reject::SnapshotMismatch => "SnapshotMismatch",
            Reject::Replay { .. } => "Replay",
            Reject::NotQuarantined => "NotQuarantined",
            Reject::InvalidInput(_) => "InvalidInput",
            Reject::CounterOverflow => "CounterOverflow",
        }
    }
}

impl fmt::Display for Reject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for Reject {}
