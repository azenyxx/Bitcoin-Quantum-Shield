//! Document integrity (E01). Digest syntax is checked here. Content
//! integrity needs the document bytes and an already available, approved
//! SHA-256 implementation supplied through [`DigestProvider`]; this crate
//! contains no hash function. Valid syntax never establishes integrity.

use crate::{is_sha256_hex, Register, SourceRef};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum DigestSyntax {
    Valid,
    Invalid,
}

/// Syntax only: 64 lowercase hexadecimal characters.
pub fn digest_syntax(source: &SourceRef) -> DigestSyntax {
    if is_sha256_hex(&source.sha256) {
        DigestSyntax::Valid
    } else {
        DigestSyntax::Invalid
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ProviderKind {
    /// Caller-supplied approved implementation (integration boundary).
    ExternalApproved,
    /// Deterministic test table; never content verification.
    SyntheticFixture,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProviderError {
    Unavailable(String),
}

pub trait DigestProvider {
    fn name(&self) -> &str;
    fn kind(&self) -> ProviderKind;
    fn sha256_hex(&self, content: &[u8]) -> Result<String, ProviderError>;
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum IntegrityStatus {
    InvalidDigestSyntax,
    DocumentMissing,
    VerificationUnavailable(String),
    DigestMismatch {
        expected: String,
        actual: String,
    },
    /// No verification attempted.
    Unverified,
    MatchedBySyntheticFixture {
        provider: String,
    },
    /// Content matched by an approved external provider.
    Verified {
        provider: String,
    },
}

impl IntegrityStatus {
    pub fn is_content_verified(&self) -> bool {
        matches!(self, IntegrityStatus::Verified { .. })
    }
}

pub fn verify_document(
    source: &SourceRef,
    content: Option<&[u8]>,
    provider: Option<&dyn DigestProvider>,
) -> IntegrityStatus {
    use IntegrityStatus::*;
    if digest_syntax(source) == DigestSyntax::Invalid {
        return InvalidDigestSyntax;
    }
    let Some(bytes) = content else {
        return DocumentMissing;
    };
    let Some(p) = provider else {
        return VerificationUnavailable("no approved digest provider supplied".into());
    };
    match p.sha256_hex(bytes) {
        Err(ProviderError::Unavailable(m)) => VerificationUnavailable(m),
        Ok(actual) => {
            let actual = actual.to_ascii_lowercase();
            if !is_sha256_hex(&actual) {
                VerificationUnavailable(format!(
                    "provider {} returned a malformed digest",
                    p.name()
                ))
            } else if actual != source.sha256 {
                DigestMismatch {
                    expected: source.sha256.clone(),
                    actual,
                }
            } else if p.kind() == ProviderKind::ExternalApproved {
                Verified {
                    provider: p.name().to_string(),
                }
            } else {
                MatchedBySyntheticFixture {
                    provider: p.name().to_string(),
                }
            }
        }
    }
}

/// Document bytes keyed by locator.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DocumentStore {
    pub entries: BTreeMap<String, Vec<u8>>,
}

impl DocumentStore {
    pub fn insert(&mut self, locator: &str, bytes: &[u8]) {
        self.entries.insert(locator.to_string(), bytes.to_vec());
    }
    pub fn get(&self, locator: &str) -> Option<&[u8]> {
        self.entries.get(locator).map(|v| v.as_slice())
    }
}

/// Per-evidence status sorted by evidence id. Without a store nothing is
/// attempted, so syntactically valid evidence is `Unverified`.
pub fn integrity_report(
    r: &Register,
    store: Option<&DocumentStore>,
    provider: Option<&dyn DigestProvider>,
) -> Vec<(String, IntegrityStatus)> {
    let mut out: Vec<(String, IntegrityStatus)> = r
        .obligations
        .iter()
        .flat_map(|o| o.evidence.iter())
        .map(|e| {
            let st = match store {
                None if digest_syntax(&e.source) == DigestSyntax::Valid => {
                    IntegrityStatus::Unverified
                }
                None => IntegrityStatus::InvalidDigestSyntax,
                Some(s) => verify_document(&e.source, s.get(&e.source.locator), provider),
            };
            (e.id.clone(), st)
        })
        .collect();
    out.sort();
    out
}

/// A provider result classified so that failures and malformed output stay
/// distinguishable (`verify_document` reports both as `VerificationUnavailable`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProviderOutcome {
    Digest(String),
    Failed(String),
    Malformed(String),
}

pub fn provider_outcome(p: &dyn DigestProvider, content: &[u8]) -> ProviderOutcome {
    match p.sha256_hex(content) {
        Err(ProviderError::Unavailable(m)) => ProviderOutcome::Failed(m),
        Ok(d) => {
            let d = d.to_ascii_lowercase();
            if is_sha256_hex(&d) {
                ProviderOutcome::Digest(d)
            } else {
                ProviderOutcome::Malformed(d)
            }
        }
    }
}

/// Integration with an existing system utility, coreutils `sha256sum`, run as a
/// child process. The crate still contains no hash function. Whether this
/// utility is approved for a given deployment is a configuration decision
/// outside the crate. If it is absent, the result is `Failed`, which
/// `verify_document` reports as `VerificationUnavailable`.
pub struct SystemSha256sum;

impl DigestProvider for SystemSha256sum {
    fn name(&self) -> &str {
        "system sha256sum"
    }
    fn kind(&self) -> ProviderKind {
        ProviderKind::ExternalApproved
    }
    fn sha256_hex(&self, content: &[u8]) -> Result<String, ProviderError> {
        use std::io::Write;
        use std::process::{Command, Stdio};
        let err = |e: std::io::Error| ProviderError::Unavailable(format!("sha256sum: {e}"));
        let mut child = Command::new("sha256sum")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(err)?;
        child
            .stdin
            .take()
            .ok_or_else(|| ProviderError::Unavailable("sha256sum: no stdin".into()))?
            .write_all(content)
            .map_err(err)?;
        let out = child.wait_with_output().map_err(err)?;
        if !out.status.success() {
            return Err(ProviderError::Unavailable(format!(
                "sha256sum exited with {}",
                out.status
            )));
        }
        Ok(String::from_utf8_lossy(&out.stdout)
            .split_whitespace()
            .next()
            .unwrap_or("")
            .to_string())
    }
}
