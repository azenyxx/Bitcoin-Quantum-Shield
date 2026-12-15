//! Public verification boundary: a pure function of (context, witness). It takes no lifecycle state and
//! returns a verdict plus the public facts the lifecycle side may reference.
use bqs_c2_exp1::Reject;
use bqs_c2_exp1::codec::Codec;
use bqs_c2_exp1::frame::Context;
use bqs_c2_exp1::verify::{intermediates, verify};
use bqs_c2_exp1::witness::parse;

/// Public values of an accepted witness (no secret material).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublicFacts {
    pub identity: [u8; 32],
    pub position: u32,
    pub top: [u8; 36],
    pub program: [u8; 40],
    pub mstar: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PublicVerdict {
    Accepted(PublicFacts),
    Rejected(Reject),
}

/// C2-EXP-1 offline public verification (bqs-c2-exp1, unchanged).
pub fn verify_public(codec: &Codec, ctx: &Context, witness: &[u8]) -> PublicVerdict {
    if let Err(r) = verify(codec, ctx, witness) {
        return PublicVerdict::Rejected(r);
    }
    match (parse(witness), intermediates(codec, ctx, witness)) {
        (Ok(o), Ok(i)) => {
            PublicVerdict::Accepted(PublicFacts { identity: o.id, position: o.pos, top: i.top, program: i.program, mstar: i.mstar })
        }
        (Err(r), _) | (_, Err(r)) => PublicVerdict::Rejected(r),
    }
}
