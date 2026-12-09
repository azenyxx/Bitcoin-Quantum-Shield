//! WP8: focused boundary tests — maximum accepted collection lengths and nonzero metadata.
//! General-purpose structural checks on the synthetic fixture codec; no model semantics asserted.
use bqs_math::{
    codec::CodecError,
    diagnostic::{Change, Request, Snapshot},
    domain::*,
    lifecycle::{Device, Event},
    persistence::{self, Journal},
};

const MAX_RECORDS: usize = 1024;
const MAX_TAPE: usize = 4096;

/// Mirror of the accepted index construction (version == position, value carries epoch).
fn snapshot(history: u64, epoch: u64, actor: u64, changes: Vec<Change>) -> Snapshot {
    let mut journal = Journal::new(history, 0);
    let mut requests = Vec::new();
    for (i, change) in changes.into_iter().enumerate() {
        let version = i as u64;
        let id = 0x1000 + version;
        journal
            .commit(persistence::Event {
                id,
                expected: version,
                epoch: 0,
                value: epoch,
            })
            .unwrap();
        requests.push(Request {
            id,
            version,
            epoch,
            actor: Device(actor),
            change,
        });
    }
    Snapshot {
        index: journal.snapshot(),
        requests,
    }
}

fn admit(tape_len: usize) -> Change {
    Change::Admit(
        KeyId::try_from(9u128).unwrap(),
        GenerationId::try_from(8u128).unwrap(),
        LeafOccurrence::try_from(7u128).unwrap(),
        true,
        (0..tape_len as u32).collect(),
    )
}

#[test]
fn max_tape_round_trips() {
    let snap = snapshot(17, 0, 3, vec![admit(MAX_TAPE)]);
    let encoded = snap.encode_fixture().unwrap();
    assert_eq!(Snapshot::decode_fixture(&encoded).unwrap(), snap);
}

#[test]
fn oversize_tape_rejected() {
    // One past the maximum tape length is refused at encode time.
    let snap = snapshot(17, 0, 3, vec![admit(MAX_TAPE + 1)]);
    assert_eq!(snap.encode_fixture(), Err(CodecError::Limit));
}

#[test]
fn max_records_round_trips() {
    let changes: Vec<Change> = (0..MAX_RECORDS)
        .map(|i| Change::Lifecycle(Event::Disclose(KeyId::try_from(i as u128).unwrap())))
        .collect();
    let snap = snapshot(17, 0, 3, changes);
    let encoded = snap.encode_fixture().unwrap();
    assert_eq!(Snapshot::decode_fixture(&encoded).unwrap(), snap);
}

#[test]
fn oversize_records_rejected() {
    // The journal caps at MAX_RECORDS commits, so an over-capacity snapshot cannot be built
    // through it; the codec's own length guard runs before index validation, so an empty index
    // suffices to exercise the oversized-collection rejection directly.
    let requests: Vec<Request> = (0..MAX_RECORDS + 1)
        .map(|i| Request {
            id: i as u64,
            version: i as u64,
            epoch: 0,
            actor: Device(3),
            change: Change::Lifecycle(Event::Disclose(KeyId::try_from(0u128).unwrap())),
        })
        .collect();
    let snap = Snapshot {
        index: Vec::new(),
        requests,
    };
    assert_eq!(snap.encode_fixture(), Err(CodecError::Limit));
}

#[test]
fn nonzero_metadata_round_trips() {
    // Distinctive history, nonzero epoch, and large actor id all survive the round trip.
    let changes = vec![
        Change::Lifecycle(Event::Transfer(Device(u64::MAX))),
        admit(3),
    ];
    let snap = snapshot(0xDEAD_BEEF, 0x2A, 0xFEED, changes);
    let encoded = snap.encode_fixture().unwrap();
    let decoded = Snapshot::decode_fixture(&encoded).unwrap();
    assert_eq!(decoded, snap);
    assert_eq!(decoded.encode_fixture().unwrap(), encoded);
}
