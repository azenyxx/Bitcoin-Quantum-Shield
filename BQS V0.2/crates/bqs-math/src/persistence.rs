//! Bounded synthetic journal. Authority is supplied by the caller.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Event {
    pub id: u64,
    pub expected: u64,
    pub epoch: u64,
    pub value: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Conflict,
    Stale,
    Capacity,
    Encoding,
    Unsupported,
    Uncertain,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Journal {
    history: u64,
    epoch: u64,
    events: Vec<Event>,
}

impl Journal {
    pub fn new(history: u64, epoch: u64) -> Self {
        Self {
            history,
            epoch,
            events: Vec::new(),
        }
    }

    pub fn commit(&mut self, event: Event) -> Result<u64, Error> {
        if let Some(old) = self.events.iter().find(|old| old.id == event.id) {
            return if old == &event {
                Ok(old.expected + 1)
            } else {
                Err(Error::Conflict)
            };
        }
        if event.expected != self.events.len() as u64 || event.epoch != self.epoch {
            return Err(Error::Stale);
        }
        if self.events.len() >= 1024 {
            return Err(Error::Capacity);
        }
        self.events.push(event);
        Ok(self.events.len() as u64)
    }

    pub fn snapshot(&self) -> Vec<u8> {
        let mut bytes = b"BQS1".to_vec();
        for word in [self.history, self.epoch, self.events.len() as u64] {
            bytes.extend(word.to_le_bytes());
        }
        for event in &self.events {
            for word in [event.id, event.expected, event.epoch, event.value] {
                bytes.extend(word.to_le_bytes());
            }
        }
        bytes
    }

    pub fn recover(bytes: &[u8], authority: Option<&Self>) -> Result<Self, Error> {
        let header = bytes.get(..28).ok_or(Error::Encoding)?;
        if &header[..4] != b"BQS1" {
            return Err(Error::Unsupported);
        }
        fn word(data: &[u8]) -> u64 {
            let mut field = [0; 8];
            field.copy_from_slice(data);
            u64::from_le_bytes(field)
        }
        let count = word(&header[20..28]);
        if count > 1024 || bytes.len() != 28 + 32 * count as usize {
            return Err(Error::Encoding);
        }
        let mut journal = Self::new(word(&header[4..12]), word(&header[12..20]));
        for (index, record) in bytes[28..].chunks_exact(32).enumerate() {
            let event = Event {
                id: word(&record[..8]),
                expected: word(&record[8..16]),
                epoch: word(&record[16..24]),
                value: word(&record[24..]),
            };
            if event.expected != index as u64 {
                return Err(Error::Encoding);
            }
            journal.commit(event)?;
        }
        if Some(&journal) != authority {
            return Err(Error::Uncertain);
        }
        Ok(journal)
    }
}
