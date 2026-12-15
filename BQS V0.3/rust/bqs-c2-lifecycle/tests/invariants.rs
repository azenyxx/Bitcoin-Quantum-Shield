//! Structural invariants of the mock lifecycle model. These are NOT security guarantees.
use bqs_c2_lifecycle::Reject;
use bqs_c2_lifecycle::journal::Journal;
use bqs_c2_lifecycle::model::{Event, Kind, Model, State};
use bqs_c2_lifecycle::recovery::{Merge, merge, parse_snapshot, reconcile_all, recover, snapshot};
use bqs_c2_lifecycle::table::{Expect, expected};

fn in_state(s: Option<State>) -> Model {
    let mut m = Model::default();
    let Some(st) = s else { return m };
    m.apply(&Event::Provision { id: 7 }).unwrap();
    if st != State::Provisioned {
        m.apply(&Event::Enroll { id: 7, commitment: 1, position: 0, key: 42 }).unwrap();
    }
    let last = match st {
        State::RecoveredLocked => Some(Event::BeginRecovery { id: 7, snapshot: m.head }),
        State::Retired => Some(Event::Retire { id: 7 }),
        State::Quarantined => Some(Event::Quarantine { id: 7 }),
        State::Provisioned | State::Enrolled => None,
    };
    if let Some(e) = last {
        m.apply(&e).unwrap();
    }
    assert_eq!(m.state(7), Some(st));
    m
}

fn canonical(k: Kind, m: &Model) -> Event {
    match k {
        Kind::Provision => Event::Provision { id: 7 },
        Kind::Enroll => Event::Enroll { id: 7, commitment: 1, position: 1, key: 42 },
        Kind::Release => Event::Release { id: 7, commitment: 1, frame: 100 },
        Kind::BeginRecovery => Event::BeginRecovery { id: 7, snapshot: m.head },
        Kind::Reconcile => Event::Reconcile { id: 7, head: m.head },
        Kind::Retire => Event::Retire { id: 7 },
        Kind::Quarantine => Event::Quarantine { id: 7 },
        Kind::Notice => Event::Notice { id: 7, frame: 100 },
        Kind::Bind => Event::Bind { id: 7, commitment: 1, position: 1, key: 42 },
    }
}

#[test]
fn transition_table_coverage_all_54_cells() {
    let mut cells = 0;
    for s in std::iter::once(None).chain(State::ALL.map(Some)) {
        for k in Kind::ALL {
            let mut m = in_state(s);
            let before = m.clone();
            let e = canonical(k, &m);
            let got = m.apply(&e).map(|()| m.state(7));
            match expected(s, k) {
                Expect::To(t) => {
                    assert_eq!(got, Ok(Some(t)), "{s:?} {k:?}");
                    assert_eq!(m.head, before.head + 1);
                }
                Expect::Reject(name) => {
                    assert_eq!(got.map_err(|r| r.name()), Err(name), "{s:?} {k:?}");
                    assert_eq!(m, before, "rejected event changed state: {s:?} {k:?}");
                }
            }
            cells += 1;
        }
    }
    assert_eq!(cells, 54);
}

fn scenario() -> (Journal, Model) {
    let mut j = Journal::default();
    let mut m = Model::default();
    let events = [
        Event::Provision { id: 1 },
        Event::Provision { id: 2 },
        Event::Provision { id: 3 },
        Event::Enroll { id: 1, commitment: 10, position: 0, key: 100 },
        Event::Enroll { id: 1, commitment: 10, position: 5, key: 100 },
        Event::Enroll { id: 2, commitment: 10, position: 1, key: 200 },
        Event::Release { id: 1, commitment: 10, frame: 1 },
        Event::Release { id: 1, commitment: 10, frame: 1 },
        Event::Release { id: 1, commitment: 10, frame: 2 },
        Event::Release { id: 2, commitment: 10, frame: 3 },
        Event::Retire { id: 3 },
    ];
    for e in events {
        j.append(&mut m, e).unwrap();
    }
    (j, m)
}

#[test]
fn determinism_and_serialization_round_trip() {
    let (j, m) = scenario();
    let text = j.serialize();
    assert_eq!(text, j.serialize());
    let loaded = Journal::parse(&text).unwrap();
    assert_eq!((loaded.journal.clone(), loaded.torn_bytes), (j.clone(), 0));
    assert_eq!(loaded.journal.replay().unwrap(), m);
    assert_eq!(j.replay().unwrap(), j.replay().unwrap());
    let snap = snapshot(&m);
    assert_eq!(parse_snapshot(&snap).unwrap(), m);
    assert!(parse_snapshot(&snap.replace("head 11", "head 011")).is_err());
}

#[test]
fn releases_idempotent_monotone_and_unrestricted() {
    let (j, m) = scenario();
    assert_eq!(m.releases(1), 2, "retry of frame 1 is idempotent; frame 2 is a second distinct release");
    let mut replay = Model::default();
    for e in &j.entries {
        let before: Vec<(u64, usize)> = replay.ids.iter().map(|(id, i)| (*id, i.releases.len())).collect();
        replay.apply(e).unwrap();
        for (id, n) in before {
            assert!(replay.releases(id) >= n, "release set shrank");
        }
    }
    let mut many = m.clone();
    for f in 10..60 {
        many.apply(&Event::Release { id: 2, commitment: 10, frame: f }).unwrap();
    }
    assert_eq!(many.releases(2), 51, "the model imposes no release limit (AUD2-HIST remains open)");
}

#[test]
fn slot_and_key_rules() {
    let (_, mut m) = scenario();
    assert_eq!(m.apply(&Event::Enroll { id: 2, commitment: 10, position: 0, key: 200 }), Err(Reject::SlotOccupied));
    assert_eq!(m.apply(&Event::Enroll { id: 1, commitment: 11, position: 0, key: 999 }), Err(Reject::KeyConflict));
    assert_eq!(m.apply(&Event::Release { id: 1, commitment: 99, frame: 7 }), Err(Reject::NotEnrolled));
    m.apply(&Event::Retire { id: 2 }).unwrap();
    m.apply(&Event::Provision { id: 4 }).unwrap();
    assert_eq!(m.apply(&Event::Enroll { id: 4, commitment: 10, position: 1, key: 400 }), Err(Reject::SlotOccupied), "retired slot reused");
}

#[test]
fn torn_writes_at_every_byte_offset() {
    let (j, _) = scenario();
    let text = j.serialize();
    let empty = snapshot(&Model::default());
    for cut in 0..=text.len() {
        let part = &text[..cut];
        let loaded = Journal::parse(part).unwrap();
        let complete = part.matches('\n').count().saturating_sub(1);
        assert_eq!(loaded.journal.entries, j.entries[..complete], "cut {cut}");
        assert_eq!(loaded.torn_bytes, cut - part.rfind('\n').map_or(0, |p| p + 1));
        let r = recover(&empty, part).unwrap();
        assert_eq!(r.journal.replay().unwrap(), r.model, "recovered model is journal-derived at cut {cut}");
        assert!(r.locked.iter().all(|id| r.model.state(*id) == Some(State::RecoveredLocked)));
    }
}

#[test]
fn corruption_is_not_treated_as_torn() {
    let (j, _) = scenario();
    let text = j.serialize();
    assert!(Journal::parse(&text.replacen("2 provision 2", "2 provisoin 2", 1)).is_err());
    assert!(matches!(Journal::parse(&text.replacen("3 provision 3", "4 provision 3", 1)), Err(Reject::Sequence { .. })));
    assert!(Journal::parse(&text.replacen("provision 1", "provision 01", 1)).is_err());
    assert!(Journal::parse(&text.replacen("lifecycle BQS-C2-LC/2", "lifecycle BQS-C2-LC/3", 1)).is_err());
    assert!(Journal::parse(&text.replacen("\n", "\r\n", 2)).is_err());
}

#[test]
fn restart_recover_and_reconcile() {
    let (j, m) = scenario();
    let mid = Journal { entries: j.entries[..6].to_vec() }.replay().unwrap();
    let mut r = recover(&snapshot(&mid), &j.serialize()).unwrap();
    assert_eq!(r.locked, vec![1, 2]);
    assert_eq!(r.model.apply(&Event::Release { id: 1, commitment: 10, frame: 9 }), Err(Reject::Locked));
    reconcile_all(&mut r).unwrap();
    assert_eq!(
        (r.model.state(1), r.model.state(2), r.model.state(3)),
        (Some(State::Enrolled), Some(State::Enrolled), Some(State::Retired))
    );
    assert_eq!(r.model.ids[&1].releases, m.ids[&1].releases);
    assert_eq!(r.journal.replay().unwrap(), r.model);
    let reloaded = recover(&snapshot(&Model::default()), &r.journal.serialize()).unwrap();
    assert_eq!(reloaded.journal.entries[..r.journal.entries.len()], r.journal.entries[..]);
}

#[test]
fn stale_reconcile_quarantines() {
    let (_, mut m) = scenario();
    m.apply(&Event::BeginRecovery { id: 1, snapshot: 3 }).unwrap();
    m.apply(&Event::Reconcile { id: 1, head: m.head - 1 }).unwrap();
    assert_eq!(m.state(1), Some(State::Quarantined));
    assert_eq!(m.releases(1), 2, "quarantine keeps release history");
}

#[test]
fn snapshot_ahead_and_mismatch_detected() {
    let (j, m) = scenario();
    let short = Journal { entries: j.entries[..4].to_vec() }.serialize();
    assert!(matches!(recover(&snapshot(&m), &short), Err(Reject::SnapshotAhead { snapshot: 11, journal: 4 })));
    let mut wrong = Journal { entries: j.entries[..8].to_vec() }.replay().unwrap();
    wrong.ids.get_mut(&1).unwrap().releases.remove(&2);
    wrong.ids.get_mut(&1).unwrap().releases.insert(77);
    assert_eq!(recover(&snapshot(&wrong), &j.serialize()), Err(Reject::SnapshotMismatch));
}

#[test]
fn clone_divergence_quarantines_and_preserves_releases() {
    let (base, m0) = scenario();
    let (mut a, mut ma) = (base.clone(), m0.clone());
    let (mut b, mut mb) = (base.clone(), m0);
    a.append(&mut ma, Event::Release { id: 1, commitment: 10, frame: 40 }).unwrap();
    b.append(&mut mb, Event::Release { id: 1, commitment: 10, frame: 50 }).unwrap();
    b.append(&mut mb, Event::Release { id: 2, commitment: 10, frame: 60 }).unwrap();
    assert_eq!(merge(&base, &base).unwrap(), Merge::Identical);
    assert_eq!(merge(&base, &a).unwrap(), Merge::FastForward(a.clone()));
    let Merge::Conflict(j) = merge(&a, &b).unwrap() else { panic!("expected conflict") };
    let mut m = j.replay().unwrap();
    assert_eq!((m.state(1), m.state(2)), (Some(State::Quarantined), Some(State::Quarantined)));
    for (id, f) in [(1, 1), (1, 2), (1, 40), (1, 50), (2, 3), (2, 60)] {
        assert!(m.ids[&id].releases.contains(&f), "release {id}/{f} lost");
    }
    assert_eq!(m.apply(&Event::Release { id: 1, commitment: 10, frame: 99 }), Err(Reject::Terminal));
    assert_eq!(merge(&a, &b), merge(&a, &b), "merge is deterministic");
}
