//! Structured error propagation across the integration boundary. Public verification rejections are
//! verdicts (`PublicVerdict::Rejected`), not errors.
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IntegrationError {
    /// Malformed harness input, such as an unreadable fixture record.
    Input(bqs_c2_exp1::Reject),
    /// The lifecycle model refused a harness setup event (provision or enroll).
    Setup(bqs_c2_lifecycle::Reject),
    /// A cross-component consistency check failed.
    Inconsistent(&'static str),
}

impl From<bqs_c2_lifecycle::Reject> for IntegrationError {
    fn from(r: bqs_c2_lifecycle::Reject) -> Self {
        IntegrationError::Setup(r)
    }
}

impl From<bqs_c2_exp1::Reject> for IntegrationError {
    fn from(r: bqs_c2_exp1::Reject) -> Self {
        IntegrationError::Input(r)
    }
}

impl fmt::Display for IntegrationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for IntegrationError {}
