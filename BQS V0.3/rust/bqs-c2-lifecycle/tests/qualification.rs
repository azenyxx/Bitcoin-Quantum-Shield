//! ENGINEERING-006 structural qualification: bounded exhaustive agreement with an independent reference
//! representation, structural invariants at every reachable node, and targeted tests for SUP-LC-01..03.
//! Finite test evidence over a bounded alphabet; not a general proof (docs/INVARIANT-REGISTER.md).
use bqs_c2_lifecycle::Reject;
use bqs_c2_lifecycle::journal::Journal;
use bqs_c2_lifecycle::model::{Event, Model, Slot, State};
use bqs_c2_lifecycle::recovery::{Merge, merge, parse_snapshot, reconcile_all, recover, snapshot};

// Reference representation: sorted vectors and a pure transition function written from
// docs/LIFECYCLE-SPEC.md, independent of the BTreeMap-based implementation.
#[derive(Clone, Debug, PartialEq, Default)]
struct RefId {
    st: u8,
    keys: Vec<u64>,
    slots: Vec<Slot>,
    rel: Vec<u64>,
    prior: Option<u8>,
    from: Option<u64>,
}

#[derive(Clone, Debug, PartialEq, Default)]
struct RefModel {
    head: u64,
    ids: Vec<(u64, RefId)>,
    owner: Vec<(Slot, u64)>,
    contested: Vec<Slot>,
}

const PROV: u8 = 0;
const ENR: u8 = 1;
const LOCK: u8 = 2;
const QUAR: u8 = 3;
const RET: u8 = 4;

fn add<T: Ord>(v: &mut Vec<T>, x: T) {
    if let Err(p) = v.binary_search(&x) {
        v.insert(p, x);
    }
}

fn fresh(st: u8) -> RefId {
    RefId { st, ..RefId::default() }
}

impl RefModel {
    fn get(&self, id: u64) -> Option<RefId> {
        self.ids.iter().find(|(i, _)| *i == id).map(|(_, r)| r.clone())
    }

    fn put(&mut self, id: u64, r: RefId) {
        match self.ids.binary_search_by_key(&id, |(i, _)| *i) {
            Ok(p) => self.ids[p].1 = r,
            Err(p) => self.ids.insert(p, (id, r)),
        }
    }

    fn owner(&self, s: Slot) -> Option<u64> {
        self.owner.iter().find(|(x, _)| *x == s).map(|(_, o)| *o)
    }
}

fn ref_apply(m: &RefModel, e: &Event) -> Result<RefModel, &'static str> {
    let mut n = m.clone();
    let id = e.id();
    let cur = m.get(id);
    let terminal = cur.as_ref().is_some_and(|r| r.st == QUAR || r.st == RET);
    let live = |c: Option<RefId>| -> Result<RefId, &'static str> {
        let r = c.ok_or("Unknown")?;
        if terminal {
            Err("Terminal")
        } else if r.st == LOCK {
            Err("Locked")
        } else {
            Ok(r)
        }
    };
    match *e {
        Event::Provision { .. } => {
            if cur.is_some() {
                return Err("AlreadyExists");
            }
            n.put(id, fresh(PROV));
        }
        Event::Enroll { commitment, position, key, .. } => {
            let mut r = live(cur)?;
            let s = (commitment, position);
            if m.owner(s).is_some() {
                return Err("SlotOccupied");
            }
            if r.keys.iter().any(|k| *k != key) {
                return Err("KeyConflict");
            }
            add(&mut r.keys, key);
            add(&mut r.slots, s);
            r.st = ENR;
            add(&mut n.owner, (s, id));
            n.put(id, r);
        }
        Event::Release { commitment, frame, .. } => {
            let mut r = live(cur)?;
            if r.st != ENR || !r.slots.iter().any(|(c, _)| *c == commitment) {
                return Err("NotEnrolled");
            }
            add(&mut r.rel, frame);
            n.put(id, r);
        }
        Event::BeginRecovery { snapshot, .. } => {
            let mut r = cur.ok_or("Unknown")?;
            if terminal {
                return Err("Terminal");
            }
            if snapshot > m.head {
                return Err("SnapshotSeq");
            }
            if r.st != LOCK {
                r.prior = Some(r.st);
            }
            r.st = LOCK;
            r.from = Some(snapshot);
            n.put(id, r);
        }
        Event::Reconcile { head, .. } => {
            let mut r = cur.ok_or("Unknown")?;
            if terminal {
                return Err("Terminal");
            }
            let (Some(from), Some(prior), LOCK) = (r.from, r.prior, r.st) else { return Err("NotRecovering") };
            r.st = if head == m.head && head >= from { prior } else { QUAR };
            r.prior = None;
            r.from = None;
            n.put(id, r);
        }
        Event::Retire { .. } => {
            let mut r = cur.ok_or("Unknown")?;
            if terminal {
                return Err("Terminal");
            }
            r.st = RET;
            r.prior = None;
            r.from = None;
            n.put(id, r);
        }
        Event::Quarantine { .. } => {
            let mut r = cur.unwrap_or_else(|| fresh(QUAR));
            r.st = QUAR;
            r.prior = None;
            r.from = None;
            n.put(id, r);
        }
        Event::Notice { frame, .. } => {
            let mut r = cur.unwrap_or_else(|| fresh(QUAR));
            add(&mut r.rel, frame);
            n.put(id, r);
        }
        Event::Bind { commitment, position, key, .. } => {
            if cur.as_ref().is_some_and(|r| r.st != QUAR) {
                return Err("NotQuarantined");
            }
            let s = (commitment, position);
            match m.owner(s) {
                None => add(&mut n.owner, (s, id)),
                Some(o) if o != id => add(&mut n.contested, s),
                Some(_) => {}
            }
            let mut r = cur.unwrap_or_else(|| fresh(QUAR));
            add(&mut r.keys, key);
            add(&mut r.slots, s);
            n.put(id, r);
        }
    }
    n.head += 1;
    Ok(n)
}

fn code(s: State) -> u8 {
    match s {
        State::Provisioned => PROV,
        State::Enrolled => ENR,
        State::RecoveredLocked => LOCK,
        State::Quarantined => QUAR,
        State::Retired => RET,
    }
}

fn project(m: &Model) -> RefModel {
    RefModel {
        head: m.head,
        ids: m
            .ids
            .iter()
            .map(|(id, i)| {
                let r = RefId {
                    st: code(i.state),
                    keys: i.keys.iter().copied().collect(),
                    slots: i.slots.iter().copied().collect(),
                    rel: i.releases.iter().copied().collect(),
                    prior: i.prior.map(code),
                    from: i.recovery_from,
                };
                (*id, r)
            })
            .collect(),
        owner: m.slots.iter().map(|(s, o)| (*s, *o)).collect(),
        contested: m.contested.iter().copied().collect(),
    }
}

// Bounded alphabet: 2 identities, 1-2 commitments, 2 positions, 2 keys, 2 frames, head-relative markers.
fn alphabet(head: u64) -> Vec<Event> {
    let mut v = Vec::new();
    for id in [1u64, 2] {
        v.push(Event::Provision { id });
        for position in [0u32, 1] {
            for key in [1u64, 2] {
                v.push(Event::Enroll { id, commitment: 1, position, key });
                v.push(Event::Bind { id, commitment: 1, position, key });
            }
        }
        for commitment in [1u64, 2] {
            for frame in [1u64, 2] {
                v.push(Event::Release { id, commitment, frame });
            }
        }
        for snapshot in [0, head, head + 1] {
            v.push(Event::BeginRecovery { id, snapshot });
        }
        for h in [head, head.saturating_sub(1)] {
            v.push(Event::Reconcile { id, head: h });
        }
        v.push(Event::Retire { id });
        v.push(Event::Quarantine { id });
        v.push(Event::Notice { id, frame: 1 });
    }
    v
}

#[derive(Default)]
struct Stats {
    nodes: u64,
    rejected: u64,
    recoveries: u64,
}

fn structural(m: &Model) {
    for (s, o) in &m.slots {
        assert!(m.ids[o].slots.contains(s), "owner lacks its claim");
    }
    for (id, i) in &m.ids {
        if i.state != State::Quarantined {
            assert!(i.keys.len() <= 1, "OWN-3");
            assert!(i.slots.iter().all(|s| m.slots.get(s) == Some(id)), "claims outside quarantine are owned");
        }
        assert!(i.slots.iter().all(|s| m.slots.get(s) == Some(id) || m.contested.contains(s)), "unowned claim");
        assert_eq!(i.state == State::RecoveredLocked, i.prior.is_some(), "recovery marker");
        assert_eq!(i.state == State::RecoveredLocked, i.recovery_from.is_some(), "recovery marker");
        if i.state == State::Provisioned {
            assert!(i.slots.is_empty() && i.keys.is_empty());
        }
    }
    assert!(m.contested.iter().all(|s| m.slots.contains_key(s)), "contested slot keeps an owner");
}

fn check_step(p: &Model, c: &Model) {
    assert_eq!(c.head, p.head + 1);
    for (s, o) in &p.slots {
        assert_eq!(c.slots.get(s), Some(o), "OWN-2: reservation changed or lost");
    }
    assert!(p.contested.is_subset(&c.contested));
    for (id, pi) in &p.ids {
        let ci = &c.ids[id];
        assert!(pi.keys.is_subset(&ci.keys) && pi.slots.is_subset(&ci.slots) && pi.releases.is_subset(&ci.releases), "monotonicity");
        if pi.state == State::Quarantined {
            assert_eq!(ci.state, State::Quarantined, "terminal");
        }
        if pi.state == State::Retired {
            assert!(matches!(ci.state, State::Retired | State::Quarantined), "terminal");
        }
    }
    structural(c);
}

fn expect_restored(m: &Model, after: &Model) {
    for (id, i) in &m.ids {
        let a = &after.ids[id];
        let want = if i.state == State::RecoveredLocked { i.prior.expect("marker") } else { i.state };
        assert_eq!(a.state, want, "reconcile restores the prior state of {id}");
        assert_eq!((&a.keys, &a.slots, &a.releases), (&i.keys, &i.slots, &i.releases), "metadata preserved");
    }
    assert_eq!((&after.slots, &after.contested), (&m.slots, &m.contested));
}

fn node_checks(m: &Model, path: &[Event], st: &mut Stats) {
    let j = Journal { entries: path.to_vec() };
    assert_eq!(&j.replay().unwrap(), m, "replay");
    let text = j.serialize();
    assert_eq!(Journal::parse(&text).unwrap().journal, j, "journal round trip");
    let snap = snapshot(m);
    assert_eq!(&parse_snapshot(&snap).unwrap(), m, "snapshot round trip");
    let mut cuts = vec![0, path.len() / 2, path.len()];
    cuts.dedup();
    for k in cuts {
        let pre = Journal { entries: path[..k].to_vec() }.replay().unwrap();
        let mut r = recover(&snapshot(&pre), &text).unwrap();
        assert_eq!(r.journal.replay().unwrap(), r.model, "recover postcondition");
        structural(&r.model);
        if k == 0 {
            let mut twice = recover(&snapshot(&pre), &r.journal.serialize()).unwrap();
            assert_eq!(twice.locked, r.locked, "repeated recovery locks the same identities");
            reconcile_all(&mut twice).unwrap();
            expect_restored(m, &twice.model);
        }
        reconcile_all(&mut r).unwrap();
        expect_restored(m, &r.model);
        st.recoveries += 1;
    }
}

fn explore(m: &Model, r: &RefModel, path: &mut Vec<Event>, depth: usize, st: &mut Stats) {
    for e in alphabet(m.head) {
        let mut next = m.clone();
        match (next.apply(&e), ref_apply(r, &e)) {
            (Ok(()), Ok(rn)) => {
                assert_eq!(project(&next), rn, "divergence after {path:?} + {e:?}");
                check_step(m, &next);
                st.nodes += 1;
                path.push(e);
                node_checks(&next, path, st);
                if depth > 1 {
                    explore(&next, &rn, path, depth - 1, st);
                }
                path.pop();
            }
            (Err(x), Err(y)) => {
                assert_eq!(x.name(), y, "reason after {path:?} + {e:?}");
                assert_eq!(&next, m, "rejection mutated the model");
                st.rejected += 1;
            }
            (g, w) => panic!("disagreement after {path:?} + {e:?}: implementation {g:?}, reference {w:?}"),
        }
    }
}

#[test]
fn bounded_exhaustive_agreement_and_invariants() {
    let depth = if cfg!(debug_assertions) { 3 } else { 4 };
    let mut st = Stats::default();
    let root = Model::default();
    node_checks(&root, &[], &mut st);
    explore(&root, &RefModel::default(), &mut Vec::new(), depth, &mut st);
    println!(
        "EXPLORATION depth={depth} alphabet=42 accepted_nodes={} rejected_events={} recovery_checks={}",
        st.nodes, st.rejected, st.recoveries
    );
    assert!(st.nodes > 1_000 && st.rejected > 1_000);
}

fn journals_upto(depth: usize) -> Vec<Journal> {
    let mut out = vec![Journal::default()];
    let mut frontier = out.clone();
    for _ in 0..depth {
        let mut next = Vec::new();
        for j in &frontier {
            let m = j.replay().unwrap();
            for e in alphabet(m.head) {
                let mut k = j.clone();
                let mut mm = m.clone();
                if k.append(&mut mm, e).is_ok() {
                    next.push(k);
                }
            }
        }
        out.extend(next.iter().cloned());
        frontier = next;
    }
    out
}

#[test]
fn bounded_merge_commutativity_and_preservation() {
    let js = journals_upto(2);
    let mut pairs = 0u64;
    for a in &js {
        for b in &js {
            let ab = merge(a, b).unwrap();
            assert_eq!(ab, merge(b, a).unwrap(), "merge is order-independent");
            let mj = match ab {
                Merge::Identical => a.clone(),
                Merge::FastForward(j) | Merge::Conflict(j) => j,
            };
            let mm = mj.replay().unwrap();
            structural(&mm);
            for src in [a.replay().unwrap(), b.replay().unwrap()] {
                for (s, o) in &src.slots {
                    assert!(mm.slots.get(s) == Some(o) || mm.contested.contains(s), "reservation lost");
                }
                for (id, i) in &src.ids {
                    let t = &mm.ids[id];
                    assert!(i.keys.is_subset(&t.keys) && i.slots.is_subset(&t.slots) && i.releases.is_subset(&t.releases), "metadata lost");
                }
            }
            let c = a.entries.iter().zip(&b.entries).take_while(|(x, y)| x == y).count();
            if c < a.entries.len() && c < b.entries.len() {
                for e in a.entries[c..].iter().chain(&b.entries[c..]) {
                    assert_eq!(mm.state(e.id()), Some(State::Quarantined), "touched identity quarantined");
                }
            }
            pairs += 1;
        }
    }
    println!("MERGE journals={} ordered_pairs={pairs}", js.len());
}

#[test]
fn sup_lc_01_merge_preserves_ownership_metadata() {
    let mut base = Journal::default();
    let mut m = Model::default();
    for e in [Event::Provision { id: 1 }, Event::Enroll { id: 1, commitment: 10, position: 0, key: 100 }] {
        base.append(&mut m, e).unwrap();
    }
    let (mut a, mut ma) = (base.clone(), m.clone());
    let (mut b, mut mb) = (base, m);
    a.append(&mut ma, Event::Enroll { id: 1, commitment: 11, position: 0, key: 100 }).unwrap();
    b.append(&mut mb, Event::Provision { id: 8 }).unwrap();
    b.append(&mut mb, Event::Enroll { id: 8, commitment: 11, position: 0, key: 800 }).unwrap();
    b.append(&mut mb, Event::Enroll { id: 8, commitment: 12, position: 3, key: 800 }).unwrap();
    let Merge::Conflict(j) = merge(&a, &b).unwrap() else { panic!("expected conflict") };
    let r = j.replay().unwrap();
    assert_eq!(r.slots.get(&(10, 0)), Some(&1), "prefix reservation unchanged");
    assert_eq!(r.slots.get(&(11, 0)), Some(&1), "first binder keeps the contested slot");
    assert_eq!(r.slots.get(&(12, 3)), Some(&8), "clone-only reservation preserved");
    assert!(r.contested.contains(&(11, 0)));
    assert!(r.ids[&8].slots.contains(&(11, 0)) && r.ids[&8].keys.contains(&800));
    assert_eq!((r.state(1), r.state(8)), (Some(State::Quarantined), Some(State::Quarantined)));
    let snap = snapshot(&r);
    assert_eq!(parse_snapshot(&snap).unwrap(), r);
    assert!(snap.contains("11:0*"), "claim without ownership is explicit");
    let mut later = r;
    later.apply(&Event::Provision { id: 9 }).unwrap();
    assert_eq!(later.apply(&Event::Enroll { id: 9, commitment: 12, position: 3, key: 900 }), Err(Reject::SlotOccupied), "OWN-2");
}

#[test]
fn sup_lc_02_repeated_recovery_all_states() {
    let mut j = Journal::default();
    let mut m = Model::default();
    let events = [
        Event::Provision { id: 1 },
        Event::Provision { id: 2 },
        Event::Enroll { id: 2, commitment: 1, position: 0, key: 2 },
        Event::Provision { id: 3 },
        Event::Enroll { id: 3, commitment: 1, position: 1, key: 3 },
        Event::BeginRecovery { id: 3, snapshot: 0 },
        Event::Provision { id: 4 },
        Event::Quarantine { id: 4 },
        Event::Provision { id: 5 },
        Event::Retire { id: 5 },
    ];
    for e in events {
        j.append(&mut m, e).unwrap();
    }
    let snap0 = snapshot(&Model::default());
    let first = recover(&snap0, &j.serialize()).unwrap();
    assert_eq!(first.locked, vec![1, 2, 3]);
    let mut second = recover(&snap0, &first.journal.serialize()).unwrap();
    assert_eq!(second.locked, vec![1, 2, 3], "defined for every non-terminal state");
    assert_eq!(second.model.ids[&3].prior, Some(State::Enrolled), "prior survives repeated recovery");
    reconcile_all(&mut second).unwrap();
    let states: Vec<State> = (1..=5).map(|i| second.model.state(i).unwrap()).collect();
    assert_eq!(states, vec![State::Provisioned, State::Enrolled, State::Enrolled, State::Quarantined, State::Retired]);
}

#[test]
fn sup_lc_03_inputs_validated() {
    let mut j = Journal::default();
    let mut m = Model::default();
    j.append(&mut m, Event::Provision { id: 1 }).unwrap();
    let mut r = recover(&snapshot(&Model::default()), &j.serialize()).unwrap();
    let mut tampered = r.clone();
    tampered.model.ids.get_mut(&1).unwrap().releases.insert(5);
    assert_eq!(reconcile_all(&mut tampered), Err(Reject::InvalidInput("model is not the replay of the journal")));
    let mut wrong = r.clone();
    wrong.locked.push(2);
    assert!(matches!(reconcile_all(&mut wrong), Err(Reject::InvalidInput(_))));
    reconcile_all(&mut r).unwrap();
    let bad = Journal { entries: vec![Event::Release { id: 1, commitment: 1, frame: 1 }] };
    assert!(matches!(merge(&bad, &j), Err(Reject::InvalidInput(_))));
    assert!(matches!(merge(&j, &bad), Err(Reject::InvalidInput(_))));
    assert!(Journal::parse("lifecycle BQS-C2-LC/1\n1 provision 1\n").is_ok(), "LC/1 still read");
    assert!(Journal::parse("lifecycle BQS-C2-LC/1\n1 bind 1 1 0 1\n").is_err(), "bind requires LC/2");
    assert!(Journal::parse("lifecycle BQS-C2-LC/2\n1 bind 1 1 0 1\n").is_ok());
}
