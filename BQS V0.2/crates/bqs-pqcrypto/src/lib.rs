//! BQS CP5 — fail-closed wrappers over RustCrypto `slh-dsa` 0.1.0 (NIST FIPS 205).
//! No cryptographic primitive is implemented here. EXPERIMENTAL / NON-PRODUCTION.
use slh_dsa::{ParameterSet, Sha2_128s, Sha2_256s, Signature, SigningKey, VerifyingKey};

/// FIPS 205 context string (domain separation, <= 255 bytes) used by BQS Native v1.
pub const BQS_FIPS205_CONTEXT: &[u8] = b"BQS-NATIVE-X/v1";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AlgId { SlhDsaSha2_128s, SlhDsaSha2_256s }

impl AlgId {
    /// Versioned on-chain identifier. Anything else is rejected (fail-closed, no implicit success).
    pub fn from_byte(b: u8) -> Result<Self, PqError> {
        match b { 0x01 => Ok(Self::SlhDsaSha2_128s), 0x02 => Ok(Self::SlhDsaSha2_256s), x => Err(PqError::UnknownAlgorithm(x)) }
    }
    pub fn to_byte(self) -> u8 { match self { Self::SlhDsaSha2_128s => 0x01, Self::SlhDsaSha2_256s => 0x02 } }
    pub fn n(self) -> usize { match self { Self::SlhDsaSha2_128s => 16, Self::SlhDsaSha2_256s => 32 } }
    pub fn pk_len(self) -> usize { 2 * self.n() }
    pub fn sk_len(self) -> usize { 4 * self.n() }
    pub fn sig_len(self) -> usize { match self { Self::SlhDsaSha2_128s => 7856, Self::SlhDsaSha2_256s => 29792 } }
    pub fn name(self) -> &'static str { match self { Self::SlhDsaSha2_128s => "SLH-DSA-SHA2-128s", Self::SlhDsaSha2_256s => "SLH-DSA-SHA2-256s" } }
    pub fn from_name(s: &str) -> Option<Self> {
        match s { "SLH-DSA-SHA2-128s" => Some(Self::SlhDsaSha2_128s), "SLH-DSA-SHA2-256s" => Some(Self::SlhDsaSha2_256s), _ => None }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PqError {
    UnknownAlgorithm(u8),
    BadLength { what: &'static str, expected: usize, got: usize },
    MalformedKey,
    MalformedSignature,
    ContextTooLong,
    SigningFailed,
    VerificationFailed,
}

pub struct KeyPair { pub alg: AlgId, pub sk: Vec<u8>, pub pk: Vec<u8> }

fn keygen_g<P: ParameterSet>(a: &[u8], b: &[u8], c: &[u8]) -> (Vec<u8>, Vec<u8>) {
    let sk = SigningKey::<P>::slh_keygen_internal(a, b, c);
    let vk: &VerifyingKey<P> = sk.as_ref();
    let pk = vk.to_vec();
    (sk.to_vec(), pk)
}
fn sign_g<P: ParameterSet>(sk: &[u8], msg: &[u8], ctx: &[u8], r: Option<&[u8]>) -> Result<Vec<u8>, PqError> {
    let k = SigningKey::<P>::try_from(sk).map_err(|_| PqError::MalformedKey)?;
    let s = k.try_sign_with_context(msg, ctx, r).map_err(|_| PqError::SigningFailed)?;
    Ok(s.to_vec())
}
fn verify_g<P: ParameterSet>(pk: &[u8], msg: &[u8], ctx: &[u8], sig: &[u8]) -> Result<(), PqError> {
    let vk = VerifyingKey::<P>::try_from(pk).map_err(|_| PqError::MalformedKey)?;
    let s = Signature::<P>::try_from(sig).map_err(|_| PqError::MalformedSignature)?;
    vk.try_verify_with_context(msg, ctx, &s).map_err(|_| PqError::VerificationFailed)
}
fn verify_internal_g<P: ParameterSet>(pk: &[u8], msg: &[u8], sig: &[u8]) -> Result<(), PqError> {
    let vk = VerifyingKey::<P>::try_from(pk).map_err(|_| PqError::MalformedKey)?;
    let s = Signature::<P>::try_from(sig).map_err(|_| PqError::MalformedSignature)?;
    vk.slh_verify_internal(msg, &s).map_err(|_| PqError::VerificationFailed)
}
fn len(what: &'static str, expected: usize, got: usize) -> Result<(), PqError> {
    if expected == got { Ok(()) } else { Err(PqError::BadLength { what, expected, got }) }
}

/// Deterministic key generation from explicit seeds (FIPS 205 slh_keygen_internal). Seeds must be n bytes.
pub fn keygen_from_seeds(alg: AlgId, sk_seed: &[u8], sk_prf: &[u8], pk_seed: &[u8]) -> Result<KeyPair, PqError> {
    len("sk_seed", alg.n(), sk_seed.len())?; len("sk_prf", alg.n(), sk_prf.len())?; len("pk_seed", alg.n(), pk_seed.len())?;
    let (sk, pk) = match alg {
        AlgId::SlhDsaSha2_128s => keygen_g::<Sha2_128s>(sk_seed, sk_prf, pk_seed),
        AlgId::SlhDsaSha2_256s => keygen_g::<Sha2_256s>(sk_seed, sk_prf, pk_seed),
    };
    Ok(KeyPair { alg, sk, pk })
}
/// FIPS 205 pure signing with context. `opt_rand = None` selects the deterministic variant (synthetic fixtures only).
pub fn sign(alg: AlgId, sk: &[u8], msg: &[u8], ctx: &[u8], opt_rand: Option<&[u8]>) -> Result<Vec<u8>, PqError> {
    len("secret key", alg.sk_len(), sk.len())?;
    if ctx.len() > 255 { return Err(PqError::ContextTooLong); }
    if let Some(r) = opt_rand { len("opt_rand", alg.n(), r.len())?; }
    match alg {
        AlgId::SlhDsaSha2_128s => sign_g::<Sha2_128s>(sk, msg, ctx, opt_rand),
        AlgId::SlhDsaSha2_256s => sign_g::<Sha2_256s>(sk, msg, ctx, opt_rand),
    }
}
/// FIPS 205 pure verification with context. Strict lengths are checked before any parsing.
pub fn verify(alg: AlgId, pk: &[u8], msg: &[u8], ctx: &[u8], sig: &[u8]) -> Result<(), PqError> {
    len("public key", alg.pk_len(), pk.len())?; len("signature", alg.sig_len(), sig.len())?;
    if ctx.len() > 255 { return Err(PqError::ContextTooLong); }
    match alg {
        AlgId::SlhDsaSha2_128s => verify_g::<Sha2_128s>(pk, msg, ctx, sig),
        AlgId::SlhDsaSha2_256s => verify_g::<Sha2_256s>(pk, msg, ctx, sig),
    }
}
/// FIPS 205 internal verification (no context framing) — used only for ACVP 'internal' vectors.
pub fn verify_internal(alg: AlgId, pk: &[u8], msg: &[u8], sig: &[u8]) -> Result<(), PqError> {
    len("public key", alg.pk_len(), pk.len())?; len("signature", alg.sig_len(), sig.len())?;
    match alg {
        AlgId::SlhDsaSha2_128s => verify_internal_g::<Sha2_128s>(pk, msg, sig),
        AlgId::SlhDsaSha2_256s => verify_internal_g::<Sha2_256s>(pk, msg, sig),
    }
}
