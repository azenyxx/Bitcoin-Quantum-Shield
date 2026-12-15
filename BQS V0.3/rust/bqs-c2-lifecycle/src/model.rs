//! Typed lifecycle state and the transition contract (docs/LIFECYCLE-SPEC.md §2-§3).
use crate::Reject;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum State {
    Provisioned,
    Enrolled,
    RecoveredLocked,
    Quarantined,
    Retired,
}

impl State {
    pub const ALL: [State; 5] = [State::Provisioned, State::Enrolled, State::RecoveredLocked, State::Quarantined, State::Retired];

    pub fn name(self) -> &'static str {
        match self {
            State::Provisioned => "provisioned",
            State::Enrolled => "enrolled",
            State::RecoveredLocked => "recovered-locked",
            State::Quarantined => "quarantined",
            State::Retired => "retired",
        }
    }

    pub fn from_name(s: &str) -> Option<State> {
        State::ALL.into_iter().find(|x| x.name() == s)
    }

    pub fn terminal(self) -> bool {
        matches!(self, State::Quarantined | State::Retired)
    }
}

pub type Slot = (u64, u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    Provision,
    Enroll,
    Release,
    BeginRecovery,
    Reconcile,
    Retire,
    Quarantine,
    Notice,
    Bind,
}

impl Kind {
    pub const ALL: [Kind; 9] = [
        Kind::Provision,
        Kind::Enroll,
        Kind::Release,
        Kind::BeginRecovery,
        Kind::Reconcile,
        Kind::Retire,
        Kind::Quarantine,
        Kind::Notice,
        Kind::Bind,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Kind::Provision => "provision",
            Kind::Enroll => "enroll",
            Kind::Release => "release",
            Kind::BeginRecovery => "recover",
            Kind::Reconcile => "reconcile",
            Kind::Retire => "retire",
            Kind::Quarantine => "quarantine",
            Kind::Notice => "notice",
            Kind::Bind => "bind",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    Provision {
        id: u64,
    },
    Enroll {
        id: u64,
        commitment: u64,
        position: u32,
        key: u64,
    },
    Release {
        id: u64,
        commitment: u64,
        frame: u64,
    },
    BeginRecovery {
        id: u64,
        snapshot: u64,
    },
    Reconcile {
        id: u64,
        head: u64,
    },
    Retire {
        id: u64,
    },
    Quarantine {
        id: u64,
    },
    Notice {
        id: u64,
        frame: u64,
    },
    /// Merge-only: carries a slot claim and key tag from a divergent clone (absent or quarantined identities only).
    Bind {
        id: u64,
        commitment: u64,
        position: u32,
        key: u64,
    },
}

impl Event {
    pub fn id(&self) -> u64 {
        match *self {
            Event::Provision { id }
            | Event::Enroll { id, .. }
            | Event::Release { id, .. }
            | Event::BeginRecovery { id, .. }
            | Event::Reconcile { id, .. }
            | Event::Retire { id }
            | Event::Quarantine { id }
            | Event::Notice { id, .. }
            | Event::Bind { id, .. } => id,
        }
    }

    pub fn kind(&self) -> Kind {
        match self {
            Event::Provision { .. } => Kind::Provision,
            Event::Enroll { .. } => Kind::Enroll,
            Event::Release { .. } => Kind::Release,
            Event::BeginRecovery { .. } => Kind::BeginRecovery,
            Event::Reconcile { .. } => Kind::Reconcile,
            Event::Retire { .. } => Kind::Retire,
            Event::Quarantine { .. } => Kind::Quarantine,
            Event::Notice { .. } => Kind::Notice,
            Event::Bind { .. } => Kind::Bind,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Identity {
    pub state: State,
    pub keys: BTreeSet<u64>,
    pub slots: BTreeSet<Slot>,
    pub releases: BTreeSet<u64>,
    pub prior: Option<State>,
    pub recovery_from: Option<u64>,
}

impl Identity {
    pub fn new(state: State) -> Identity {
        Identity { state, keys: BTreeSet::new(), slots: BTreeSet::new(), releases: BTreeSet::new(), prior: None, recovery_from: None }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Model {
    pub head: u64,
    pub ids: BTreeMap<u64, Identity>,
    pub slots: BTreeMap<Slot, u64>,
    /// Slots claimed by more than one identity after a clone merge; the first owner keeps the reservation (OWN-2).
    pub contested: BTreeSet<Slot>,
}

fn gate(s: State) -> Result<(), Reject> {
    match s {
        State::Quarantined | State::Retired => Err(Reject::Terminal),
        State::RecoveredLocked => Err(Reject::Locked),
        State::Provisioned | State::Enrolled => Ok(()),
    }
}

impl Model {
    pub fn state(&self, id: u64) -> Option<State> {
        self.ids.get(&id).map(|i| i.state)
    }

    pub fn releases(&self, id: u64) -> usize {
        self.ids.get(&id).map_or(0, |i| i.releases.len())
    }

    pub fn apply(&mut self, e: &Event) -> Result<(), Reject> {
        let id = e.id();
        let cur = self.state(id);
        let head = self.head;
        // Checked counter (ENGINEERING-009): overflow is rejected before any mutation, so rejection stays atomic.
        let next = head.checked_add(1).ok_or(Reject::CounterOverflow)?;
        match *e {
            Event::Provision { .. } => {
                if cur.is_some() {
                    return Err(Reject::AlreadyExists);
                }
                self.ids.insert(id, Identity::new(State::Provisioned));
            }
            Event::Enroll { commitment, position, key, .. } => {
                gate(cur.ok_or(Reject::Unknown)?)?;
                let slot = (commitment, position);
                if self.slots.contains_key(&slot) {
                    return Err(Reject::SlotOccupied);
                }
                let i = self.ids.get_mut(&id).ok_or(Reject::Unknown)?;
                if i.keys.iter().any(|k| *k != key) {
                    return Err(Reject::KeyConflict);
                }
                i.keys.insert(key);
                i.slots.insert(slot);
                i.state = State::Enrolled;
                self.slots.insert(slot, id);
            }
            Event::Release { commitment, frame, .. } => {
                let s = cur.ok_or(Reject::Unknown)?;
                gate(s)?;
                let i = self.ids.get_mut(&id).ok_or(Reject::Unknown)?;
                if s != State::Enrolled || !i.slots.iter().any(|(c, _)| *c == commitment) {
                    return Err(Reject::NotEnrolled);
                }
                i.releases.insert(frame);
            }
            Event::BeginRecovery { snapshot, .. } => {
                let s = cur.ok_or(Reject::Unknown)?;
                // Repeated recovery (SUP-LC-02): a recovered-locked identity stays locked, keeps its prior
                // state and takes the newer snapshot marker. Terminal identities are rejected.
                if s != State::RecoveredLocked {
                    gate(s)?;
                }
                if snapshot > head {
                    return Err(Reject::SnapshotSeq);
                }
                let i = self.ids.get_mut(&id).ok_or(Reject::Unknown)?;
                if s != State::RecoveredLocked {
                    i.prior = Some(s);
                }
                i.state = State::RecoveredLocked;
                i.recovery_from = Some(snapshot);
            }
            Event::Reconcile { head: seen, .. } => {
                let s = cur.ok_or(Reject::Unknown)?;
                if s.terminal() {
                    return Err(Reject::Terminal);
                }
                if s != State::RecoveredLocked {
                    return Err(Reject::NotRecovering);
                }
                let i = self.ids.get_mut(&id).ok_or(Reject::Unknown)?;
                let (Some(from), Some(prior)) = (i.recovery_from, i.prior) else {
                    return Err(Reject::NotRecovering);
                };
                i.state = if seen == head && seen >= from { prior } else { State::Quarantined };
                i.prior = None;
                i.recovery_from = None;
            }
            Event::Retire { .. } => {
                if cur.ok_or(Reject::Unknown)?.terminal() {
                    return Err(Reject::Terminal);
                }
                let i = self.ids.get_mut(&id).ok_or(Reject::Unknown)?;
                i.state = State::Retired;
                i.prior = None;
                i.recovery_from = None;
            }
            Event::Quarantine { .. } => {
                let i = self.ids.entry(id).or_insert_with(|| Identity::new(State::Quarantined));
                i.state = State::Quarantined;
                i.prior = None;
                i.recovery_from = None;
            }
            Event::Notice { frame, .. } => {
                self.ids.entry(id).or_insert_with(|| Identity::new(State::Quarantined)).releases.insert(frame);
            }
            Event::Bind { commitment, position, key, .. } => {
                if cur.is_some_and(|s| s != State::Quarantined) {
                    return Err(Reject::NotQuarantined);
                }
                let slot = (commitment, position);
                match self.slots.get(&slot) {
                    None => {
                        self.slots.insert(slot, id);
                    }
                    Some(owner) if *owner != id => {
                        self.contested.insert(slot);
                    }
                    Some(_) => {}
                }
                let i = self.ids.entry(id).or_insert_with(|| Identity::new(State::Quarantined));
                i.keys.insert(key);
                i.slots.insert(slot);
            }
        }
        self.head = next;
        Ok(())
    }
}
