use bqs_math::{
    codec::CodecError,
    diagnostic::{Boundary, Change, Request, Snapshot, Store},
    domain::*,
    lifecycle::{CopyId, Device, Event, Scope},
    persistence::{self, Journal},
};

fn fixture(changes: Vec<Change>) -> Snapshot {
    let mut journal = Journal::new(17, 0);
    let mut requests = Vec::new();
    for (i, change) in changes.into_iter().enumerate() {
        let version = i as u64;
        let id = 100 + version;
        journal
            .commit(persistence::Event {
                id,
                expected: version,
                epoch: 0,
                value: 0,
            })
            .unwrap();
        requests.push(Request {
            id,
            version,
            epoch: 0,
            actor: Device(3),
            change,
        });
    }
    Snapshot {
        index: journal.snapshot(),
        requests,
    }
}

fn admit() -> Change {
    Change::Admit(
        KeyId::try_from(9u128).unwrap(),
        GenerationId::try_from(8u128).unwrap(),
        LeafOccurrence::try_from(7u128).unwrap(),
        true,
        vec![0x01020304, 0],
    )
}

#[test]
fn every_record_round_trips() {
    let k = KeyId::try_from(u128::from(u64::MAX)).unwrap();
    let g = GenerationId::try_from(12u128).unwrap();
    let l = LeafOccurrence::try_from(13u128).unwrap();
    let a = ApprovalId::try_from(14u128).unwrap();
    let r = RequestId::try_from(15u128).unwrap();
    let n = RequestId::try_from(16u128).unwrap();
    let s = Scope {
        key: k,
        occurrence: l,
        context: [0x57; 32],
    };
    let events = vec![
        Event::Register(g, k),
        Event::Allocate(k, CommitmentId(Bytes([0xa3; 32])), l),
        Event::Disclose(k),
        Event::Retire(k),
        Event::Uncertain(k),
        Event::Backup(CopyId(21)),
        Event::Restore(CopyId(22)),
        Event::Transfer(Device(23)),
        Event::Approve(a, s.clone()),
        Event::Request(r, a, s.clone()),
        Event::Complete(r, s.clone()),
        Event::Abandon(r),
        Event::Replace(r, n, a, s),
    ];
    let mut changes: Vec<_> = events.into_iter().map(Change::Lifecycle).collect();
    changes.push(admit());
    changes.push(Change::Admit(k, g, l, false, vec![]));
    let snapshot = fixture(changes);
    let encoded = snapshot.encode_fixture().unwrap();
    let decoded = Snapshot::decode_fixture(&encoded).unwrap();
    assert_eq!(decoded, snapshot);
    assert_eq!(decoded.encode_fixture().unwrap(), encoded);
}

#[test]
fn canonical_empty_header() {
    let wire = [66, 81, 83, 68, 1, 0, 17, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    let empty = fixture(vec![]);
    assert_eq!(empty.encode_fixture().unwrap().as_slice(), wire.as_slice());
    assert_eq!(Snapshot::decode_fixture(&wire).unwrap(), empty);
}

#[test]
fn malformed_fixtures() {
    let wire = fixture(vec![admit()]).encode_fixture().unwrap();
    for end in 0..wire.len() {
        assert_eq!(
            Snapshot::decode_fixture(&wire[..end]),
            Err(CodecError::Truncated)
        );
    }
    for (offset, byte, error) in [
        (0, 0, CodecError::Format),
        (4, 2, CodecError::Version),
        (50, 255, CodecError::Format),
        (75, 2, CodecError::Format),
        (26, 1, CodecError::Inconsistent),
    ] {
        let mut bad = wire.clone();
        bad[offset] = byte;
        assert_eq!(Snapshot::decode_fixture(&bad), Err(error));
    }
    for (offset, count, error) in [
        (14, 1025u32, CodecError::Limit),
        (76, 4097, CodecError::Limit),
        (76, 3, CodecError::Truncated),
    ] {
        let mut bad = wire.clone();
        bad[offset..offset + 4].copy_from_slice(&count.to_le_bytes());
        assert_eq!(Snapshot::decode_fixture(&bad), Err(error));
    }
    let mut trailing = wire;
    trailing.push(0);
    assert_eq!(
        Snapshot::decode_fixture(&trailing),
        Err(CodecError::Trailing)
    );
}

#[test]
fn index_and_authority_checks() {
    let mut store = Store::new(17, Device(3), 1, 1).unwrap();
    let event = Change::Lifecycle(Event::Register(
        GenerationId::try_from(1u128).unwrap(),
        KeyId::try_from(1u128).unwrap(),
    ));
    let snapshot = fixture(vec![event]);
    store
        .commit(snapshot.requests[0].clone(), Boundary::Normal)
        .unwrap();
    let before = store.clone();
    let decoded = Snapshot::decode_fixture(&snapshot.encode_fixture().unwrap()).unwrap();
    assert_eq!(Store::recover(&decoded, Some(&store)).unwrap(), store);
    assert!(Store::recover(&decoded, None).is_err());
    let mut different = decoded.clone();
    different.requests[0].actor = Device(4);
    assert!(Store::recover(&different, Some(&store)).is_err());
    let mut inconsistent = decoded;
    inconsistent.index[28] ^= 1;
    assert_eq!(inconsistent.encode_fixture(), Err(CodecError::Inconsistent));
    let mut duplicate = fixture(vec![admit(), admit()]).encode_fixture().unwrap();
    // The first admission occupies 70 bytes (32 + 1 + 24 + 1 + 4 + 8).
    duplicate[88..96].copy_from_slice(&100u64.to_le_bytes());
    assert_eq!(
        Snapshot::decode_fixture(&duplicate),
        Err(CodecError::Inconsistent)
    );
    assert_eq!(before, store);
}
