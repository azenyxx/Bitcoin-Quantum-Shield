//! H_r(a) = SHA-512("BQSF" || 0xC2 || r || a) (C2-EXP-1 §2) over the pinned `sha2` crate.
use crate::witness::PROFILE;
use sha2::{Digest, Sha512};

/// Hash roles (C2-EXP-1 §2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Role {
    Leaf = 0x05,
    Node = 0x07,
    Program = 0x08,
    Rank = 0x20,
    Chain = 0x21,
    Top = 0x22,
}

impl Role {
    /// Role for a wire byte; `None` for unassigned values.
    pub fn from_byte(b: u8) -> Option<Role> {
        match b {
            0x05 => Some(Role::Leaf),
            0x07 => Some(Role::Node),
            0x08 => Some(Role::Program),
            0x20 => Some(Role::Rank),
            0x21 => Some(Role::Chain),
            0x22 => Some(Role::Top),
            _ => None,
        }
    }
}

fn finish(s: Sha512) -> [u8; 64] {
    let mut out = [0u8; 64];
    out.copy_from_slice(&s.finalize());
    out
}

/// Plain SHA-512.
pub fn sha512(data: &[u8]) -> [u8; 64] {
    let mut s = Sha512::new();
    s.update(data);
    finish(s)
}

/// Full 64-byte H_r(args).
pub fn h(role: Role, args: &[u8]) -> [u8; 64] {
    let mut s = Sha512::new();
    s.update(b"BQSF");
    s.update([PROFILE, role as u8]);
    s.update(args);
    finish(s)
}

/// First `L` bytes of H_r(args) (F_r).
pub fn f<const L: usize>(role: Role, args: &[u8]) -> [u8; L] {
    const { assert!(L <= 64) };
    let full = h(role, args);
    let mut out = [0u8; L];
    out.copy_from_slice(&full[..L]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(b: &[u8]) -> String {
        b.iter().map(|x| format!("{x:02x}")).collect()
    }

    #[test]
    fn known_answers() {
        assert_eq!(
            hex(&sha512(b"abc")),
            "ddaf35a193617abacc417349ae20413112e6fa4e89a97ea20a9eeee64b55d39a2192992a274fc1a836ba3c23a3feebbd454d4423643ce80e2a9ac94fa54ca49f"
        );
        assert_eq!(
            hex(&sha512(b"")),
            "cf83e1357eefb8bdf1542850d66d8007d620e4050b5715dc83f4a921d36ce9ce47d0d13c5d85f2b0ff8318d2877eec2f63b931bd47417a81a538327af927da3e"
        );
    }

    #[test]
    fn role_prefix_and_truncation() {
        assert_eq!(h(Role::Rank, b"xy"), sha512(b"BQSF\xc2\x20xy"));
        assert_eq!(f::<36>(Role::Chain, b"")[..], sha512(b"BQSF\xc2\x21")[..36]);
        assert_eq!(Role::from_byte(0x06), None);
    }
}
