//! Synthetic coordinates only. No implicit conversion from protocol identities.
//! ```compile_fail
//! use bqs_math::domain::{GenerationId, RequestId};
//! fn approve(_: RequestId) {}
//! approve(GenerationId::try_from(1u128).unwrap());
//! ```
use crate::Error;

macro_rules! identity {
    ($($name:ident),+) => {$(
        #[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
        pub struct $name(u64);
        impl TryFrom<u128> for $name {
            type Error = Error;
            fn try_from(value: u128) -> Result<Self, Error> {
                u64::try_from(value).map(Self).map_err(|_| Error::Narrowing)
            }
        }
        impl $name { pub fn value(self) -> u64 { self.0 } }
    )+};
}
identity!(GenerationId, KeyId, LeafOccurrence, ApprovalId, RequestId);

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct Bytes<const N: usize>(pub [u8; N]);
impl<const N: usize> TryFrom<&[u8]> for Bytes<N> {
    type Error = Error;
    fn try_from(bytes: &[u8]) -> Result<Self, Error> {
        bytes.try_into().map(Self).map_err(|_| Error::Width)
    }
}
pub type Word32 = Bytes<32>;
pub type Digest320 = Bytes<40>;
pub type Digest512 = Bytes<64>;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct Outpoint {
    pub transaction: Word32,
    pub index: u32,
}
impl Outpoint {
    pub fn new(transaction: &[u8], index: u64) -> Result<Self, Error> {
        Ok(Self {
            transaction: Word32::try_from(transaction)?,
            index: u32::try_from(index).map_err(|_| Error::Narrowing)?,
        })
    }
}
pub fn concatenate<const N: usize>(fields: &[Bytes<N>]) -> Result<Vec<u8>, Error> {
    if N == 0 {
        return Err(Error::Width);
    }
    let size = N.checked_mul(fields.len()).ok_or(Error::Size)?;
    let mut output = Vec::new();
    output.try_reserve_exact(size).map_err(|_| Error::Size)?;
    for field in fields {
        output.extend_from_slice(&field.0);
    }
    Ok(output)
}
pub fn project<const N: usize>(
    message: &[u8],
    offset: usize,
    count: usize,
    index: usize,
) -> Result<Bytes<N>, Error> {
    if N == 0 {
        return Err(Error::Width);
    }
    let size = count
        .checked_mul(N)
        .and_then(|n| offset.checked_add(n))
        .ok_or(Error::Size)?;
    if message.len() != size {
        return Err(Error::Width);
    }
    if index >= count {
        return Err(Error::Index);
    }
    let start = offset + index * N;
    Bytes::try_from(&message[start..start + N])
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DiagnosticState {
    pub disclosed: bool,
    pub retired: bool,
    pub exhausted: bool,
    pub uncertain: bool,
}
/// Same opaque 32-byte label as the baseline diagnostic commitment identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct CommitmentId(pub Word32);
impl TryFrom<&[u8]> for CommitmentId {
    type Error = Error;
    fn try_from(bytes: &[u8]) -> Result<Self, Error> {
        Word32::try_from(bytes).map(Self)
    }
}
#[derive(Clone, Copy)]
pub enum Layout {
    Prf,
    Chain,
    Tree,
    Endpoints,
}
impl Layout {
    /// Validate an already formed synthetic message from the frozen layout suite.
    pub fn slot(self, message: &[u8], index: usize) -> Result<Word32, Error> {
        let (offset, count, tag) = match self {
            Self::Prf => (86, 1, 5),
            Self::Chain => (86, 1, 0),
            Self::Tree => (150, 2, 2),
            Self::Endpoints => (150, 67, 1),
        };
        let field = project(message, offset, count, index)?;
        if message[32..offset - 22].iter().any(|b| *b != 0) || message[offset - 13] != tag {
            return Err(Error::Encoding);
        }
        Ok(field)
    }
}

/// Historical CP2E leaf-domain message, including the length and version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SerializedLeaf([u8; 70]);
impl SerializedLeaf {
    pub fn new(seed: Word32, root: Word32) -> Self {
        let mut b = [0; 70];
        b[..5].copy_from_slice(&[0xb3, 0x44, 1, 2, 0x40]);
        b[5..37].copy_from_slice(&seed.0);
        b[37..69].copy_from_slice(&root.0);
        b[69] = 0xbb;
        Self(b)
    }
    pub fn bytes(&self) -> &[u8; 70] {
        &self.0
    }
}
impl TryFrom<&[u8]> for SerializedLeaf {
    type Error = Error;
    fn try_from(s: &[u8]) -> Result<Self, Error> {
        let b: [u8; 70] = s.try_into().map_err(|_| Error::Width)?;
        if b[..5] != [0xb3, 0x44, 1, 2, 0x40] || b[69] != 0xbb {
            return Err(Error::Encoding);
        }
        Ok(Self(b))
    }
}
impl Outpoint {
    /// Transaction bytes must already be in prev_txid wire order.
    pub fn wire_bytes(&self) -> [u8; 36] {
        let mut bytes = [0; 36];
        bytes[..32].copy_from_slice(&self.transaction.0);
        bytes[32..].copy_from_slice(&self.index.to_le_bytes());
        bytes
    }
}
