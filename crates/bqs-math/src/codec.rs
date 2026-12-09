//! Version 1 of the portable synthetic snapshot fixture.
use crate::{
    diagnostic::{Change, Request, Snapshot},
    domain::{Bytes, CommitmentId},
    lifecycle::{CopyId, Device, Event, Scope},
    persistence::{self, Journal},
};
use std::collections::BTreeSet;

const MAX_RECORDS: usize = 1024;
const MAX_TAPE: usize = 4096;
// Largest request is an admission with a full tape.
const MAX_BYTES: usize = 18 + MAX_RECORDS * (32 + 1 + 24 + 1 + 4 + MAX_TAPE * 4);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum CodecError {
    Truncated = 1,
    Format = 2,
    Version = 3,
    Limit = 4,
    Trailing = 5,
    Inconsistent = 6,
}

type Result<T> = std::result::Result<T, CodecError>;

struct Reader<'a>(&'a [u8]);

impl Reader<'_> {
    fn bytes<const N: usize>(&mut self) -> Result<[u8; N]> {
        let data = self.0.get(..N).ok_or(CodecError::Truncated)?;
        let field = data.try_into().map_err(|_| CodecError::Truncated)?;
        self.0 = &self.0[N..];
        Ok(field)
    }

    fn word(&mut self) -> Result<u64> {
        Ok(u64::from_le_bytes(self.bytes()?))
    }

    fn count(&mut self, limit: usize) -> Result<usize> {
        let n =
            usize::try_from(u32::from_le_bytes(self.bytes()?)).map_err(|_| CodecError::Limit)?;
        if n > limit {
            return Err(CodecError::Limit);
        }
        Ok(n)
    }

    fn id<T: TryFrom<u128>>(&mut self) -> Result<T> {
        T::try_from(u128::from(self.word()?)).map_err(|_| CodecError::Format)
    }

    fn scope(&mut self) -> Result<Scope> {
        Ok(Scope {
            key: self.id()?,
            occurrence: self.id()?,
            context: self.bytes()?,
        })
    }

    fn change(&mut self) -> Result<Change> {
        let event = match self.bytes::<1>()?[0] {
            0 => Event::Register(self.id()?, self.id()?),
            1 => Event::Allocate(self.id()?, CommitmentId(Bytes(self.bytes()?)), self.id()?),
            2 => Event::Disclose(self.id()?),
            3 => Event::Retire(self.id()?),
            4 => Event::Uncertain(self.id()?),
            5 => Event::Backup(CopyId(self.word()?)),
            6 => Event::Restore(CopyId(self.word()?)),
            7 => Event::Transfer(Device(self.word()?)),
            8 => Event::Approve(self.id()?, self.scope()?),
            9 => Event::Request(self.id()?, self.id()?, self.scope()?),
            10 => Event::Complete(self.id()?, self.scope()?),
            11 => Event::Abandon(self.id()?),
            12 => Event::Replace(self.id()?, self.id()?, self.id()?, self.scope()?),
            13 => {
                let key = self.id()?;
                let generation = self.id()?;
                let occurrence = self.id()?;
                let known = match self.bytes::<1>()?[0] {
                    0 => false,
                    1 => true,
                    _ => return Err(CodecError::Format),
                };
                let count = self.count(MAX_TAPE)?;
                if count > self.0.len() / 4 {
                    return Err(CodecError::Truncated);
                }
                let mut tape = Vec::with_capacity(count);
                for _ in 0..count {
                    tape.push(u32::from_le_bytes(self.bytes()?));
                }
                return Ok(Change::Admit(key, generation, occurrence, known, tape));
            }
            _ => return Err(CodecError::Format),
        };
        Ok(Change::Lifecycle(event))
    }
}

fn words(out: &mut Vec<u8>, fields: &[u64]) {
    for field in fields {
        out.extend(field.to_le_bytes());
    }
}

fn scope(out: &mut Vec<u8>, s: &Scope) {
    words(out, &[s.key.value(), s.occurrence.value()]);
    out.extend(s.context);
}

fn tagged(out: &mut Vec<u8>, tag: u8, fields: &[u64]) {
    out.push(tag);
    words(out, fields);
}

fn encode_change(out: &mut Vec<u8>, change: &Change) -> Result<()> {
    match change {
        Change::Admit(k, g, l, known, tape) => {
            if tape.len() > MAX_TAPE {
                return Err(CodecError::Limit);
            }
            tagged(out, 13, &[k.value(), g.value(), l.value()]);
            out.push(u8::from(*known));
            out.extend(
                u32::try_from(tape.len())
                    .map_err(|_| CodecError::Limit)?
                    .to_le_bytes(),
            );
            for v in tape {
                out.extend(v.to_le_bytes());
            }
        }
        Change::Lifecycle(event) => match event {
            Event::Register(g, k) => tagged(out, 0, &[g.value(), k.value()]),
            Event::Allocate(k, c, l) => {
                tagged(out, 1, &[k.value()]);
                out.extend((c.0).0);
                words(out, &[l.value()]);
            }
            Event::Disclose(k) => tagged(out, 2, &[k.value()]),
            Event::Retire(k) => tagged(out, 3, &[k.value()]),
            Event::Uncertain(k) => tagged(out, 4, &[k.value()]),
            Event::Backup(c) => tagged(out, 5, &[c.0]),
            Event::Restore(c) => tagged(out, 6, &[c.0]),
            Event::Transfer(d) => tagged(out, 7, &[d.0]),
            Event::Approve(a, s) => {
                tagged(out, 8, &[a.value()]);
                scope(out, s);
            }
            Event::Request(r, a, s) => {
                tagged(out, 9, &[r.value(), a.value()]);
                scope(out, s);
            }
            Event::Complete(r, s) => {
                tagged(out, 10, &[r.value()]);
                scope(out, s);
            }
            Event::Abandon(r) => tagged(out, 11, &[r.value()]),
            Event::Replace(r, n, a, s) => {
                tagged(out, 12, &[r.value(), n.value(), a.value()]);
                scope(out, s);
            }
        },
    }
    Ok(())
}

// PB1 fixes the index epoch at zero. Rebuild and compare instead of storing redundant fields.
fn index(history: u64, requests: &[Request]) -> Result<Vec<u8>> {
    let mut journal = Journal::new(history, 0);
    let mut ids = BTreeSet::new();
    for (position, r) in requests.iter().enumerate() {
        if usize::try_from(r.version).ok() != Some(position) || !ids.insert(r.id) {
            return Err(CodecError::Inconsistent);
        }
        journal
            .commit(persistence::Event {
                id: r.id,
                expected: r.version,
                epoch: 0,
                value: r.epoch,
            })
            .map_err(|_| CodecError::Inconsistent)?;
    }
    Ok(journal.snapshot())
}

impl Snapshot {
    pub fn encode_fixture(&self) -> Result<Vec<u8>> {
        if self.requests.len() > MAX_RECORDS {
            return Err(CodecError::Limit);
        }
        let mut header = Reader(&self.index);
        if header.bytes::<4>()? != *b"BQS1" {
            return Err(CodecError::Format);
        }
        let history = header.word()?;
        if index(history, &self.requests)? != self.index {
            return Err(CodecError::Inconsistent);
        }
        let mut out = b"BQSD".to_vec();
        out.extend(1u16.to_le_bytes());
        words(&mut out, &[history]);
        out.extend(
            u32::try_from(self.requests.len())
                .map_err(|_| CodecError::Limit)?
                .to_le_bytes(),
        );
        for r in &self.requests {
            words(&mut out, &[r.id, r.version, r.epoch, r.actor.0]);
            encode_change(&mut out, &r.change)?;
        }
        Ok(out)
    }

    pub fn decode_fixture(input: &[u8]) -> Result<Self> {
        if input.len() > MAX_BYTES {
            return Err(CodecError::Limit);
        }
        let mut reader = Reader(input);
        if reader.bytes::<4>()? != *b"BQSD" {
            return Err(CodecError::Format);
        }
        if u16::from_le_bytes(reader.bytes()?) != 1 {
            return Err(CodecError::Version);
        }
        let history = reader.word()?;
        let count = reader.count(MAX_RECORDS)?;
        let mut requests = Vec::new();
        for _ in 0..count {
            requests.push(Request {
                id: reader.word()?,
                version: reader.word()?,
                epoch: reader.word()?,
                actor: Device(reader.word()?),
                change: reader.change()?,
            });
        }
        if !reader.0.is_empty() {
            return Err(CodecError::Trailing);
        }
        Ok(Self {
            index: index(history, &requests)?,
            requests,
        })
    }
}
