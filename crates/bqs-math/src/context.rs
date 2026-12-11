//! Synthetic diagnostic context metadata (CP10.5.1). Inert fixture values only.
//!
//! This is a separate, explicitly versioned representation (magic `BQSC`, version 1).
//! It is NOT part of the codec fixture version-1 format, whose `Scope` encoding
//! (key, occurrence, context[32]) is unchanged. No authorization, signing,
//! authentication or cryptographic verification is performed here.
use crate::domain::{KeyId, LeafOccurrence, RequestId};
use crate::lifecycle::Scope;

/// Inert synthetic input identifier (fixture bytes, not a real transaction input).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct SyntheticInput(pub [u8; 32]);
/// Inert synthetic chain identifier (fixture bytes, not a real network or genesis hash).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct SyntheticChain(pub [u8; 32]);
/// Opaque context field carried over from the version-1 `Scope`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct OpaqueContext(pub [u8; 32]);

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DiagnosticContext {
    pub request: RequestId,
    pub key: KeyId,
    pub occurrence: LeafOccurrence,
    pub input: SyntheticInput,
    pub chain: SyntheticChain,
    pub context: OpaqueContext,
}

pub const MAGIC: [u8; 4] = *b"BQSC";
pub const VERSION: u16 = 1;
/// magic[4] | version:u16 | request:u64 | key:u64 | occurrence:u64 | input[32] | chain[32] | context[32], little-endian.
pub const ENCODED_LEN: usize = 4 + 2 + 8 * 3 + 32 * 3;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ContextError {
    Length,
    Magic,
    Version,
    Identifier,
}

impl DiagnosticContext {
    pub fn from_scope(
        request: RequestId,
        scope: &Scope,
        input: SyntheticInput,
        chain: SyntheticChain,
    ) -> Self {
        Self {
            request,
            key: scope.key,
            occurrence: scope.occurrence,
            input,
            chain,
            context: OpaqueContext(scope.context),
        }
    }

    /// Projection onto the unchanged version-1 `Scope`; request, input and chain are not carried.
    pub fn scope(&self) -> Scope {
        Scope {
            key: self.key,
            occurrence: self.occurrence,
            context: self.context.0,
        }
    }

    pub fn encode(&self) -> [u8; ENCODED_LEN] {
        let mut out = [0u8; ENCODED_LEN];
        let mut at = 0;
        let mut put = |b: &[u8]| {
            out[at..at + b.len()].copy_from_slice(b);
            at += b.len();
        };
        put(&MAGIC);
        put(&VERSION.to_le_bytes());
        put(&self.request.value().to_le_bytes());
        put(&self.key.value().to_le_bytes());
        put(&self.occurrence.value().to_le_bytes());
        put(&self.input.0);
        put(&self.chain.0);
        put(&self.context.0);
        out
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, ContextError> {
        if bytes.len() != ENCODED_LEN {
            return Err(ContextError::Length);
        }
        if bytes[0..4] != MAGIC {
            return Err(ContextError::Magic);
        }
        if bytes[4..6] != VERSION.to_le_bytes() {
            return Err(ContextError::Version);
        }
        let word = |i: usize| {
            let mut w = [0u8; 8];
            w.copy_from_slice(&bytes[i..i + 8]);
            u128::from(u64::from_le_bytes(w))
        };
        let arr = |i: usize| {
            let mut a = [0u8; 32];
            a.copy_from_slice(&bytes[i..i + 32]);
            a
        };
        Ok(Self {
            request: RequestId::try_from(word(6)).map_err(|_| ContextError::Identifier)?,
            key: KeyId::try_from(word(14)).map_err(|_| ContextError::Identifier)?,
            occurrence: LeafOccurrence::try_from(word(22)).map_err(|_| ContextError::Identifier)?,
            input: SyntheticInput(arr(30)),
            chain: SyntheticChain(arr(62)),
            context: OpaqueContext(arr(94)),
        })
    }
}
