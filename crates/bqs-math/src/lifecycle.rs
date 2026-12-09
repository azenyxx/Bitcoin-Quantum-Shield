//! Synthetic events only. Authority is supplied by the caller in memory.
use crate::domain::{ApprovalId, CommitmentId, GenerationId, KeyId, LeafOccurrence, RequestId};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct Device(pub u64);
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct CopyId(pub u64);
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct EventId(pub u64);
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Scope {
    pub key: KeyId,
    pub occurrence: LeafOccurrence,
    pub context: [u8; 32],
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Event {
    Register(GenerationId, KeyId),
    Allocate(KeyId, CommitmentId, LeafOccurrence),
    Disclose(KeyId),
    Retire(KeyId),
    Uncertain(KeyId),
    Backup(CopyId),
    Restore(CopyId),
    Transfer(Device),
    Approve(ApprovalId, Scope),
    Request(RequestId, ApprovalId, Scope),
    Complete(RequestId, Scope),
    Abandon(RequestId),
    Replace(RequestId, RequestId, ApprovalId, Scope),
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Fault {
    Duplicate,
    Missing,
    Ineligible,
    Scope,
    Writer,
    Divergent,
}
#[derive(Clone, Debug, Eq, PartialEq)]
struct Object {
    generation: GenerationId,
    slot: Option<(CommitmentId, LeafOccurrence)>,
    disclosed: bool,
    retired: bool,
    unknown: bool,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Model {
    writer: Device,
    objects: BTreeMap<KeyId, Object>,
    events: Vec<(EventId, Device, Event)>,
    backups: BTreeMap<CopyId, usize>,
    approvals: BTreeMap<ApprovalId, Scope>,
    requests: BTreeMap<RequestId, Scope>,
    closed: BTreeSet<RequestId>,
}
impl Model {
    pub fn new(writer: Device) -> Self {
        Self {
            writer,
            objects: BTreeMap::new(),
            events: vec![],
            backups: BTreeMap::new(),
            approvals: BTreeMap::new(),
            requests: BTreeMap::new(),
            closed: BTreeSet::new(),
        }
    }
    pub fn writer(&self) -> Device {
        self.writer
    }
    pub fn generation(&self, k: KeyId) -> Option<GenerationId> {
        self.objects.get(&k).map(|o| o.generation)
    }
    pub fn step(&self, id: EventId, actor: Device, event: Event) -> Result<Self, Fault> {
        if actor != self.writer {
            return Err(Fault::Writer);
        }
        if self.events.iter().any(|e| e.0 == id) {
            return Err(Fault::Duplicate);
        }
        let mut next = self.clone();
        use Event::*;
        match &event {
            Register(g, k) => {
                if next.objects.contains_key(k) || next.objects.values().any(|o| o.generation == *g)
                {
                    return Err(Fault::Duplicate);
                }
                next.objects.insert(
                    *k,
                    Object {
                        generation: *g,
                        slot: None,
                        disclosed: false,
                        retired: false,
                        unknown: false,
                    },
                );
            }
            Allocate(k, c, l) => {
                if next
                    .objects
                    .values()
                    .any(|o| o.slot.as_ref().is_some_and(|(_, old)| old == l))
                {
                    return Err(Fault::Duplicate);
                }
                let o = next.objects.get_mut(k).ok_or(Fault::Missing)?;
                if o.slot.is_some() || o.disclosed || o.retired || o.unknown {
                    return Err(Fault::Ineligible);
                }
                o.slot = Some((*c, *l));
            }
            Disclose(k) | Retire(k) | Uncertain(k) => {
                let o = next.objects.get_mut(k).ok_or(Fault::Missing)?;
                match &event {
                    Disclose(_) => o.disclosed = true,
                    Retire(_) => o.retired = true,
                    _ => o.unknown = true,
                }
            }
            Backup(c) => {
                if next.backups.insert(*c, self.events.len() + 1).is_some() {
                    return Err(Fault::Duplicate);
                }
            }
            Restore(c) => {
                if next.backups.get(c) != Some(&self.events.len()) {
                    return Err(Fault::Divergent);
                }
            }
            Transfer(d) => {
                next.writer = *d;
            }
            Approve(a, s) => {
                self.eligible(s)?;
                if next.approvals.insert(*a, s.clone()).is_some() {
                    return Err(Fault::Duplicate);
                }
            }
            Request(q, a, s) | Replace(_, q, a, s) => {
                self.eligible(s)?;
                if self.approvals.get(a) != Some(s) {
                    return Err(Fault::Scope);
                }
                if next.requests.insert(*q, s.clone()).is_some() {
                    return Err(Fault::Duplicate);
                }
                if let Replace(old, _, _, _) = &event {
                    if self.requests.get(old).map(|v| v.key) != Some(s.key)
                        || !next.closed.insert(*old)
                    {
                        return Err(Fault::Ineligible);
                    }
                }
            }
            Complete(q, s) => {
                self.eligible(s)?;
                if self.requests.get(q) != Some(s) {
                    return Err(Fault::Scope);
                }
                if !next.closed.insert(*q) {
                    return Err(Fault::Duplicate);
                }
            }
            Abandon(q) => {
                if !self.requests.contains_key(q) {
                    return Err(Fault::Missing);
                }
                if !next.closed.insert(*q) {
                    return Err(Fault::Duplicate);
                }
            }
        }
        next.events.push((id, actor, event));
        Ok(next)
    }
    fn eligible(&self, s: &Scope) -> Result<(), Fault> {
        let o = self.objects.get(&s.key).ok_or(Fault::Missing)?;
        if o.retired || o.unknown || o.slot.map(|v| v.1) != Some(s.occurrence) {
            return Err(Fault::Ineligible);
        }
        Ok(())
    }
    pub fn restore_against(
        &self,
        authority: &Self,
        copy: CopyId,
        id: EventId,
    ) -> Result<Self, Fault> {
        if self != authority {
            return Err(Fault::Divergent);
        }
        authority.step(id, authority.writer, Event::Restore(copy))
    }
    /// Verify the projection by replay, including predecessor requirements for completions.
    pub fn invariants(&self, origin: Device) -> bool {
        let mut replay = Self::new(origin);
        for (id, actor, event) in &self.events {
            let Ok(next) = replay.step(*id, *actor, event.clone()) else {
                return false;
            };
            for (k, old) in &replay.objects {
                let Some(new) = next.objects.get(k) else {
                    return false;
                };
                if old.generation != new.generation
                    || (old.slot.is_some() && old.slot != new.slot)
                    || (old.disclosed && !new.disclosed)
                    || (old.retired && !new.retired)
                    || (old.unknown && !new.unknown)
                {
                    return false;
                }
            }
            replay = next;
        }
        let generations: BTreeSet<_> = self.objects.values().map(|o| o.generation).collect();
        let slots: Vec<_> = self
            .objects
            .values()
            .filter_map(|o| o.slot.map(|v| v.1))
            .collect();
        replay == *self
            && generations.len() == self.objects.len()
            && slots.iter().collect::<BTreeSet<_>>().len() == slots.len()
    }
}
