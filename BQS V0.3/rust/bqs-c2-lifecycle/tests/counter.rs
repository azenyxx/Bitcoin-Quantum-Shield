//! ENGINEERING-009: checked counter arithmetic. Head overflow is a rejection that leaves the model unchanged.
use bqs_c2_lifecycle::Reject;
use bqs_c2_lifecycle::model::{Event, Model};

#[test]
fn head_overflow_rejects_without_mutation() {
    let mut m = Model::default();
    m.apply(&Event::Provision { id: 1 }).unwrap();
    m.head = u64::MAX - 1;
    m.apply(&Event::Provision { id: 2 }).unwrap();
    assert_eq!(m.head, u64::MAX);
    let before = m.clone();
    for e in [Event::Provision { id: 3 }, Event::Quarantine { id: 1 }, Event::Notice { id: 9, frame: 1 }, Event::Retire { id: 2 }] {
        assert_eq!(m.apply(&e), Err(Reject::CounterOverflow));
        assert_eq!(m, before, "overflow rejection mutated the model");
    }
}
