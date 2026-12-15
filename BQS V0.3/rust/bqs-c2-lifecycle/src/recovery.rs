//! Deterministic mock recovery (docs/MOCK-RECOVERY-CONTRACT.md): snapshot format BQS-C2-LCS/2,
//! restore, reconcile and clone merge. Mock state only; no secret recovery.
use crate::Reject;
use crate::journal::{Journal, Loaded, decimal};
use crate::model::{Event, Identity, Model, Slot, State};
use std::collections::BTreeSet;

pub const SNAPSHOT_HEADER: &str = "snapshot BQS-C2-LCS/2";

fn opt(v: Option<u64>) -> String {
    v.map_or_else(|| "-".to_string(), |x| x.to_string())
}

fn list<T>(items: impl Iterator<Item = T>, f: impl Fn(T) -> String) -> String {
    let v: Vec<String> = items.map(f).collect();
    if v.is_empty() { "-".to_string() } else { v.join(",") }
}

pub fn snapshot(m: &Model) -> String {
    let mut out = format!("{SNAPSHOT_HEADER}\nhead {}\ncontested {}\n", m.head, list(m.contested.iter(), |(c, p)| format!("{c}:{p}")));
    for (id, i) in &m.ids {
        out.push_str(&format!(
            "identity {id} {} {} {} {} {} {}\n",
            i.state.name(),
            list(i.keys.iter(), |k| k.to_string()),
            i.prior.map_or("-", State::name),
            opt(i.recovery_from),
            list(i.slots.iter(), |s| format!("{}:{}{}", s.0, s.1, if m.slots.get(s) == Some(id) { "" } else { "*" })),
            list(i.releases.iter(), |f| f.to_string()),
        ));
    }
    out
}

pub fn parse_snapshot(text: &str) -> Result<Model, Reject> {
    let bad = |line, msg| Reject::Parse { line, msg };
    let body = text.strip_suffix('\n').ok_or(bad(0, "final LF"))?;
    let mut lines = body.split('\n');
    if lines.next() != Some(SNAPSHOT_HEADER) {
        return Err(bad(1, "header"));
    }
    let head = lines.next().and_then(|l| l.strip_prefix("head ")).and_then(decimal).ok_or(bad(2, "head"))?;
    let slot_of = |n: usize, s: &str| -> Result<Slot, Reject> {
        let (c, p) = s.split_once(':').ok_or(bad(n, "slot"))?;
        let c = decimal(c).ok_or(bad(n, "number"))?;
        Ok((c, u32::try_from(decimal(p).ok_or(bad(n, "number"))?).map_err(|_| bad(n, "position"))?))
    };
    let contested = lines.next().and_then(|l| l.strip_prefix("contested ")).ok_or(bad(3, "contested"))?;
    let mut m = Model { head, ..Model::default() };
    if contested != "-" {
        for s in contested.split(',') {
            m.contested.insert(slot_of(3, s)?);
        }
    }
    for (n, line) in lines.enumerate().map(|(i, l)| (i + 4, l)) {
        let f: Vec<&str> = line.split(' ').collect();
        if f.len() != 8 || f[0] != "identity" {
            return Err(bad(n, "identity line"));
        }
        let num = |s: &str| decimal(s).ok_or(bad(n, "number"));
        let optn = |s: &str| if s == "-" { Ok(None) } else { num(s).map(Some) };
        let id = num(f[1])?;
        let mut i = Identity::new(State::from_name(f[2]).ok_or(bad(n, "state"))?);
        if f[3] != "-" {
            for k in f[3].split(',') {
                i.keys.insert(num(k)?);
            }
        }
        i.prior = if f[4] == "-" { None } else { Some(State::from_name(f[4]).ok_or(bad(n, "prior"))?) };
        i.recovery_from = optn(f[5])?;
        if f[6] != "-" {
            for s in f[6].split(',') {
                let (s, claim_only) = s.strip_suffix('*').map_or((s, false), |x| (x, true));
                let slot = slot_of(n, s)?;
                if !claim_only && m.slots.insert(slot, id).is_some() {
                    return Err(bad(n, "slot bound twice"));
                }
                i.slots.insert(slot);
            }
        }
        if f[7] != "-" {
            for s in f[7].split(',') {
                i.releases.insert(num(s)?);
            }
        }
        m.ids.insert(id, i);
    }
    for (id, i) in &m.ids {
        if i.slots.iter().any(|s| m.slots.get(s) != Some(id) && !m.contested.contains(s)) {
            return Err(bad(0, "unowned claim"));
        }
    }
    if m.contested.iter().any(|s| !m.slots.contains_key(s)) {
        return Err(bad(0, "contested slot without owner"));
    }
    if snapshot(&m) != text {
        return Err(bad(0, "non-canonical snapshot"));
    }
    Ok(m)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recovered {
    pub model: Model,
    pub journal: Journal,
    pub torn_bytes: usize,
    pub locked: Vec<u64>,
}

pub fn recover(snapshot_text: &str, journal_text: &str) -> Result<Recovered, Reject> {
    let Loaded { mut journal, torn_bytes } = Journal::parse(journal_text)?;
    let snap = parse_snapshot(snapshot_text)?;
    if snap.head > journal.head() {
        return Err(Reject::SnapshotAhead { snapshot: snap.head, journal: journal.head() });
    }
    let cut = usize::try_from(snap.head).map_err(|_| Reject::SnapshotSeq)?;
    if (Journal { entries: journal.entries[..cut].to_vec() }).replay()? != snap {
        return Err(Reject::SnapshotMismatch);
    }
    let mut model = journal.replay()?;
    let locked: Vec<u64> = model
        .ids
        .iter()
        .filter(|(_, i)| matches!(i.state, State::Provisioned | State::Enrolled | State::RecoveredLocked))
        .map(|(id, _)| *id)
        .collect();
    for id in &locked {
        journal.append(&mut model, Event::BeginRecovery { id: *id, snapshot: snap.head })?;
    }
    Ok(Recovered { model, journal, torn_bytes, locked })
}

pub fn reconcile_all(r: &mut Recovered) -> Result<(), Reject> {
    // SUP-LC-03: reconcile only a validated, journal-derived state.
    if r.journal.replay().map_err(|_| Reject::InvalidInput("journal does not replay"))? != r.model {
        return Err(Reject::InvalidInput("model is not the replay of the journal"));
    }
    if r.locked.iter().any(|id| r.model.state(*id) != Some(State::RecoveredLocked)) {
        return Err(Reject::InvalidInput("locked identity is not recovered-locked"));
    }
    for id in r.locked.clone() {
        let head = r.model.head;
        r.journal.append(&mut r.model, Event::Reconcile { id, head })?;
    }
    r.locked.clear();
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Merge {
    Identical,
    FastForward(Journal),
    Conflict(Journal),
}

pub fn merge(a: &Journal, b: &Journal) -> Result<Merge, Reject> {
    // SUP-LC-03: both inputs must replay before any merge outcome is produced.
    for j in [a, b] {
        j.replay().map_err(|_| Reject::InvalidInput("journal does not replay"))?;
    }
    let common = a.entries.iter().zip(&b.entries).take_while(|(x, y)| x == y).count();
    if common == a.entries.len() && common == b.entries.len() {
        return Ok(Merge::Identical);
    }
    if common == a.entries.len() {
        return Ok(Merge::FastForward(b.clone()));
    }
    if common == b.entries.len() {
        return Ok(Merge::FastForward(a.clone()));
    }
    let mut j = Journal { entries: a.entries[..common].to_vec() };
    let mut m = j.replay()?;
    let suffix = || a.entries[common..].iter().chain(&b.entries[common..]);
    let touched: BTreeSet<u64> = suffix().map(Event::id).collect();
    let notices: BTreeSet<(u64, u64)> = suffix()
        .filter_map(|e| match *e {
            Event::Release { id, frame, .. } | Event::Notice { id, frame } => Some((id, frame)),
            _ => None,
        })
        .collect();
    // SUP-LC-01: every slot claim and key tag from either clone is carried as `bind` (OWN-2).
    let binds: BTreeSet<(u64, u64, u32, u64)> = suffix()
        .filter_map(|e| match *e {
            Event::Enroll { id, commitment, position, key } | Event::Bind { id, commitment, position, key } => {
                Some((id, commitment, position, key))
            }
            _ => None,
        })
        .collect();
    for id in touched {
        j.append(&mut m, Event::Quarantine { id })?;
    }
    for (id, commitment, position, key) in binds {
        j.append(&mut m, Event::Bind { id, commitment, position, key })?;
    }
    for (id, frame) in notices {
        j.append(&mut m, Event::Notice { id, frame })?;
    }
    Ok(Merge::Conflict(j))
}
