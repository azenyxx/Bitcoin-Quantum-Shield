use bqs_math::persistence::{Error, Event, Journal};

#[test]
fn replay_and_restart() {
    let mut journal = Journal::new(1, 3);
    let before = journal.clone();
    let event = Event {
        id: 9,
        expected: 0,
        epoch: 3,
        value: 17,
    };
    assert_eq!(journal.commit(event), Ok(1));
    let bytes = journal.snapshot();
    assert_eq!(journal.commit(event), Ok(1));
    assert_eq!(
        journal.commit(Event { value: 4, ..event }),
        Err(Error::Conflict)
    );
    assert_eq!(journal.commit(Event { id: 10, ..event }), Err(Error::Stale));
    assert_eq!(journal.snapshot(), bytes);
    assert_eq!(Journal::recover(&bytes, None), Err(Error::Uncertain));
    assert_eq!(
        Journal::recover(&before.snapshot(), Some(&journal)),
        Err(Error::Uncertain)
    );
    for end in 0..bytes.len() {
        assert!(Journal::recover(&bytes[..end], Some(&journal)).is_err());
    }
    assert_eq!(
        Journal::recover(&bytes, Some(&journal)),
        Ok(journal.clone())
    );
}
