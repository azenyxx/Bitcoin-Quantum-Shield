//! Synthetic metadata registry: maps public byte strings to the u64 identifiers used by the lifecycle
//! model, in first-seen order. Mock bookkeeping only; it performs no hashing (LC-MAP stays open).
use std::collections::BTreeMap;

#[derive(Debug, Default, Clone)]
pub struct Registry {
    map: BTreeMap<Vec<u8>, u64>,
}

impl Registry {
    /// Existing id, or the next unused id starting at 1.
    pub fn id(&mut self, bytes: &[u8]) -> u64 {
        let next = self.map.len() as u64 + 1;
        *self.map.entry(bytes.to_vec()).or_insert(next)
    }

    pub fn get(&self, bytes: &[u8]) -> Option<u64> {
        self.map.get(bytes).copied()
    }
}
