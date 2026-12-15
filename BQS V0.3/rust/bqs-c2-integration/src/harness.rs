//! Synthetic integration harness. Public verdicts go to a separate log; lifecycle state changes only
//! through `Journal::append`, and only after an accepted verdict and passing consistency checks.
use crate::error::IntegrationError;
use crate::public::{PublicFacts, PublicVerdict, verify_public};
use crate::registry::Registry;
use bqs_c2_exp1::codec::Codec;
use bqs_c2_exp1::frame::Context;
use bqs_c2_lifecycle::journal::Journal;
use bqs_c2_lifecycle::model::{Event, Model};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// Public verification rejected the witness; no lifecycle event was produced.
    PublicRejected(bqs_c2_exp1::Reject),
    /// Accepted publicly, and the mock owner-side release was journaled (or was an idempotent retry).
    Recorded { identity: u64, frame: u64 },
    /// Accepted publicly, but the lifecycle model refused the mock release. The public verdict is unchanged.
    LifecycleRefused { identity: u64, reason: bqs_c2_lifecycle::Reject },
}

#[derive(Debug, Default)]
pub struct Harness {
    pub model: Model,
    pub journal: Journal,
    pub verdicts: Vec<PublicVerdict>,
    identities: Registry,
    keys: Registry,
    commitments: Registry,
    frames: Registry,
}

impl Harness {
    pub fn identity_of(&self, f: &PublicFacts) -> Option<u64> {
        self.identities.get(&f.identity)
    }

    /// Setup: provision the identity and enroll its slot, with the recomputed top K as key tag.
    pub fn enroll(&mut self, f: &PublicFacts) -> Result<u64, IntegrationError> {
        let id = self.identities.id(&f.identity);
        if self.model.state(id).is_none() {
            self.journal.append(&mut self.model, Event::Provision { id })?;
        }
        let commitment = self.commitments.id(&f.program);
        let key = self.keys.id(&f.top);
        if self.model.slots.get(&(commitment, f.position)) != Some(&id) {
            self.journal.append(&mut self.model, Event::Enroll { id, commitment, position: f.position, key })?;
        }
        Ok(id)
    }

    /// Verify publicly. Only an accepted witness that is consistent with the enrolled metadata reaches
    /// the lifecycle model, as a mock owner-approved release of a synthetic frame id.
    pub fn observe(&mut self, codec: &Codec, ctx: &Context, w: &[u8]) -> Result<Outcome, IntegrationError> {
        let verdict = verify_public(codec, ctx, w);
        self.verdicts.push(verdict.clone());
        let f = match verdict {
            PublicVerdict::Rejected(r) => return Ok(Outcome::PublicRejected(r)),
            PublicVerdict::Accepted(f) => f,
        };
        let id = self
            .identities
            .get(&f.identity)
            .ok_or(IntegrationError::Inconsistent("accepted witness for an identity that was never enrolled"))?;
        let key = self.keys.get(&f.top).ok_or(IntegrationError::Inconsistent("recomputed top K matches no enrolled key tag"))?;
        if !self.model.ids.get(&id).is_some_and(|i| i.keys.contains(&key)) {
            return Err(IntegrationError::Inconsistent("recomputed top K differs from the identity's key tag"));
        }
        let commitment = self.commitments.get(&f.program).ok_or(IntegrationError::Inconsistent("spent program was never enrolled"))?;
        if self.model.slots.get(&(commitment, f.position)) != Some(&id) {
            return Err(IntegrationError::Inconsistent("witness slot is not owned by its identity"));
        }
        let frame = self.frames.id(&f.mstar);
        Ok(match self.journal.append(&mut self.model, Event::Release { id, commitment, frame }) {
            Ok(()) => Outcome::Recorded { identity: id, frame },
            Err(reason) => Outcome::LifecycleRefused { identity: id, reason },
        })
    }
}
