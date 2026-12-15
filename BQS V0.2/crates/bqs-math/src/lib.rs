#![forbid(unsafe_code)]
pub mod domain;
pub mod evidence;
pub mod finite_probability;
pub mod joint_probability;
pub mod math;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    Encoding,
    Width,
    Index,
    Size,
    Narrowing,
    ZeroDenominator,
    Probability,
    Negative,
    Context,
    MissingEvidence,
    Precision,
}
pub mod admission;
pub mod codec;
pub mod context;
pub mod diagnostic;
pub mod lifecycle;
pub mod persistence;
