//! Synthetic transactions. The authoritative peer and typed sidecar are local test data.
use crate::{
    admission::{Outcome, Registry},
    domain::{GenerationId, KeyId, LeafOccurrence},
    lifecycle::{Device, Event, EventId, Model},
    persistence::{self, Journal},
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Change {
    Lifecycle(Event),
    Admit(KeyId, GenerationId, LeafOccurrence, bool, Vec<u32>),
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    pub id: u64,
    pub version: u64,
    pub epoch: u64,
    pub actor: Device,
    pub change: Change,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot {
    pub index: Vec<u8>,
    pub requests: Vec<Request>,
}
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Journal(persistence::Error),
    Conflict,
    Writer,
    Scope,
    Lifecycle(crate::lifecycle::Fault),
    Admission(crate::admission::Fault),
    Uncertain,
    Interrupted,
    Limit,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Boundary {
    Normal,
    Before,
    After,
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct Store {
    history: u64,
    origin: Device,
    n: u32,
    cap: u32,
    epoch: u64,
    index: Journal,
    records: Vec<(Request, Option<Outcome>)>,
    model: Model,
    registry: Registry,
}
impl Store {
    pub fn new(history: u64, origin: Device, n: u32, cap: u32) -> Result<Self, Error> {
        Ok(Self {
            history,
            origin,
            n,
            cap,
            epoch: 0,
            index: Journal::new(history, 0),
            records: Vec::new(),
            model: Model::new(origin),
            registry: Registry::new(n, cap).map_err(Error::Admission)?,
        })
    }
    pub fn model(&self) -> &Model {
        &self.model
    }
    pub fn snapshot(&self) -> Snapshot {
        Snapshot {
            index: self.index.snapshot(),
            requests: self.records.iter().map(|r| r.0.clone()).collect(),
        }
    }
    pub fn commit(&mut self, r: Request, boundary: Boundary) -> Result<Option<Outcome>, Error> {
        if boundary == Boundary::Before {
            return Err(Error::Interrupted);
        }
        if let Some((old, outcome)) = self.records.iter().find(|(old, _)| old.id == r.id) {
            return if old == &r {
                Ok(*outcome)
            } else {
                Err(Error::Conflict)
            };
        }
        if r.epoch != self.epoch || r.actor != self.model.writer() {
            return Err(Error::Writer);
        }
        let mut index = self.index.clone();
        index
            .commit(persistence::Event {
                id: r.id,
                expected: r.version,
                epoch: 0,
                value: r.epoch,
            })
            .map_err(Error::Journal)?;
        let mut epoch = self.epoch;
        let outcome = match &r.change {
            Change::Lifecycle(event) => {
                let next = self
                    .model
                    .step(EventId(r.id), r.actor, event.clone())
                    .map_err(Error::Lifecycle)?;
                if matches!(event, Event::Transfer(_)) {
                    epoch = epoch.checked_add(1).ok_or(Error::Limit)?;
                }
                self.model = next;
                None
            }
            Change::Admit(key, generation, occurrence, known, tape) => {
                if self.model.generation(*key) != Some(*generation) {
                    return Err(Error::Scope);
                }
                if tape.len() > 4096 {
                    return Err(Error::Limit);
                }
                let mut next = self.registry.clone();
                let outcome = next
                    .admit(*generation, *occurrence, *known, tape)
                    .map_err(Error::Admission)?;
                self.registry = next;
                Some(outcome)
            }
        };
        self.epoch = epoch;
        self.index = index;
        self.records.push((r, outcome));
        if boundary == Boundary::After {
            Err(Error::Interrupted)
        } else {
            Ok(outcome)
        }
    }
    pub fn recover(s: &Snapshot, authority: Option<&Self>) -> Result<Self, Error> {
        let a = authority.ok_or(Error::Uncertain)?;
        Journal::recover(&s.index, Some(&a.index)).map_err(Error::Journal)?;
        if s.requests.len() != a.records.len() {
            return Err(Error::Uncertain);
        }
        let mut replay = Self::new(a.history, a.origin, a.n, a.cap)?;
        for (r, (expected, _)) in s.requests.iter().zip(&a.records) {
            if r != expected {
                return Err(Error::Uncertain);
            }
            replay.commit(r.clone(), Boundary::Normal)?;
        }
        if &replay != a || !replay.model.invariants(a.origin) {
            return Err(Error::Uncertain);
        }
        Ok(replay)
    }
}
