//! Versioned public-metadata journal, format BQS-C2-LC/2; LC/1 is still read (docs/LIFECYCLE-SPEC.md).
//! An entry is committed iff its line is complete (LF-terminated) and its sequence number is
//! consecutive. A torn trailing fragment is discarded and never interpreted.
use crate::Reject;
use crate::model::{Event, Model};

pub const HEADER: &str = "lifecycle BQS-C2-LC/2";
pub const HEADER_V1: &str = "lifecycle BQS-C2-LC/1";

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Journal {
    pub entries: Vec<Event>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Loaded {
    pub journal: Journal,
    pub torn_bytes: usize,
}

pub fn decimal(s: &str) -> Option<u64> {
    let ok = !s.is_empty() && s.bytes().all(|c| c.is_ascii_digit()) && (s == "0" || !s.starts_with('0'));
    if ok { s.parse().ok() } else { None }
}

fn encode(e: &Event) -> String {
    match *e {
        Event::Provision { id } => format!("provision {id}"),
        Event::Enroll { id, commitment, position, key } => format!("enroll {id} {commitment} {position} {key}"),
        Event::Release { id, commitment, frame } => format!("release {id} {commitment} {frame}"),
        Event::BeginRecovery { id, snapshot } => format!("recover {id} {snapshot}"),
        Event::Reconcile { id, head } => format!("reconcile {id} {head}"),
        Event::Retire { id } => format!("retire {id}"),
        Event::Quarantine { id } => format!("quarantine {id}"),
        Event::Notice { id, frame } => format!("notice {id} {frame}"),
        Event::Bind { id, commitment, position, key } => format!("bind {id} {commitment} {position} {key}"),
    }
}

fn decode(line: usize, s: &str, v2: bool) -> Result<(u64, Event), Reject> {
    let f: Vec<&str> = s.split(' ').collect();
    let bad = |msg| Reject::Parse { line, msg };
    let n = |i: usize| f.get(i).and_then(|x| decimal(x)).ok_or(bad("number"));
    let seq = n(0)?;
    let (e, arity) = match f.get(1).copied() {
        Some("provision") => (Event::Provision { id: n(2)? }, 3),
        Some("enroll") => {
            let position = u32::try_from(n(4)?).map_err(|_| bad("position"))?;
            (Event::Enroll { id: n(2)?, commitment: n(3)?, position, key: n(5)? }, 6)
        }
        Some("release") => (Event::Release { id: n(2)?, commitment: n(3)?, frame: n(4)? }, 5),
        Some("recover") => (Event::BeginRecovery { id: n(2)?, snapshot: n(3)? }, 4),
        Some("reconcile") => (Event::Reconcile { id: n(2)?, head: n(3)? }, 4),
        Some("retire") => (Event::Retire { id: n(2)? }, 3),
        Some("quarantine") => (Event::Quarantine { id: n(2)? }, 3),
        Some("notice") => (Event::Notice { id: n(2)?, frame: n(3)? }, 4),
        Some("bind") if v2 => {
            let position = u32::try_from(n(4)?).map_err(|_| bad("position"))?;
            (Event::Bind { id: n(2)?, commitment: n(3)?, position, key: n(5)? }, 6)
        }
        _ => return Err(bad("kind")),
    };
    if f.len() != arity {
        return Err(bad("arity"));
    }
    Ok((seq, e))
}

impl Journal {
    pub fn head(&self) -> u64 {
        self.entries.len() as u64
    }

    pub fn append(&mut self, model: &mut Model, e: Event) -> Result<(), Reject> {
        model.apply(&e)?;
        self.entries.push(e);
        Ok(())
    }

    pub fn serialize(&self) -> String {
        let mut out = format!("{HEADER}\n");
        for (i, e) in self.entries.iter().enumerate() {
            out.push_str(&format!("{} {}\n", i + 1, encode(e)));
        }
        out
    }

    pub fn parse(text: &str) -> Result<Loaded, Reject> {
        if !text.is_ascii() {
            return Err(Reject::Parse { line: 0, msg: "non-ASCII" });
        }
        let complete = text.rfind('\n').map_or(0, |p| p + 1);
        let torn_bytes = text.len() - complete;
        if complete == 0 {
            return if format!("{HEADER}\n").starts_with(text) || format!("{HEADER_V1}\n").starts_with(text) {
                Ok(Loaded { journal: Journal::default(), torn_bytes })
            } else {
                Err(Reject::Parse { line: 1, msg: "header" })
            };
        }
        let mut lines = text[..complete - 1].split('\n');
        let v2 = match lines.next() {
            Some(HEADER) => true,
            Some(HEADER_V1) => false,
            _ => return Err(Reject::Parse { line: 1, msg: "header" }),
        };
        let mut entries = Vec::new();
        for (i, line) in lines.enumerate() {
            let (seq, e) = decode(i + 2, line, v2)?;
            let expected = entries.len() as u64 + 1;
            if seq != expected {
                return Err(Reject::Sequence { expected, got: seq });
            }
            entries.push(e);
        }
        Ok(Loaded { journal: Journal { entries }, torn_bytes })
    }

    pub fn replay(&self) -> Result<Model, Reject> {
        let mut m = Model::default();
        for (i, e) in self.entries.iter().enumerate() {
            m.apply(e).map_err(|r| Reject::Replay { seq: i as u64 + 1, reason: Box::new(r) })?;
        }
        Ok(m)
    }
}
