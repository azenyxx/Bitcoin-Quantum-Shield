//! BQS CP7 — non-sensitive key-lifecycle metadata validation (synthetic records only).
//!
//! Traced requirements:
//! - research/mathematics/PQ-KEY-LIFECYCLE-POLICY.md (v0.1, F-98): q_policy <= 2^16
//!   (documentation only), counter-rollback hazard, key-reuse hazard.
//! - research/mathematics/PQ-KEY-LIFECYCLE-POLICY-V0.2.md: A1 -> A2 is permanent
//!   ("never relabelled A1"), items 2/11 (one commitment per UTXO, no reuse),
//!   items 8/10 (restore must not roll back counters).
//! - research/v0.2/cp2f/CP2F-SEED-POLICY-REQUIREMENTS.md SP-6 (no key in two leaves).
//!
//! Scope limits: holds no seeds, keys, signatures, messages, leaves or paths.
//! `SignatureCounted` is a lifecycle counter event only; it is NOT Auth(H), NOT
//! Signed(H), NOT W-OBJ/W-DEF and carries no authorization meaning (AMB-2 open).
//! No erasure, entropy or rollback-resistance property is claimed: the validator
//! only checks a supplied event log. Not wired into any workspace crate.
#![forbid(unsafe_code)]

use std::collections::BTreeMap;

/// q_policy from v0.1/v0.2: documentation only, not a proven threshold.
pub const Q_POLICY: u64 = 1 << 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct KeyId(pub u64);

/// Opaque synthetic commitment label (not a real root).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct CommitmentId(pub [u8; 32]);

/// The caller must select the revision; there is deliberately no default.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PolicyRevision {
    V0_1,
    V0_2,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ExposureStage {
    A1,
    A2,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DisclosureKind {
    Signature,
    LeafScriptOrPk,
    MerklePath,
    SeedOrLabel,
    Broadcast,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Created {
        key: KeyId,
        commitment: CommitmentId,
    },
    Disclosed {
        key: KeyId,
        kind: DisclosureKind,
    },
    SignatureCounted {
        key: KeyId,
        counter: u64,
    },
    Restored {
        key: KeyId,
        counter: u64,
        stage: ExposureStage,
    },
    Retired {
        key: KeyId,
    },
}

impl Event {
    pub fn key(&self) -> KeyId {
        match *self {
            Event::Created { key, .. }
            | Event::Disclosed { key, .. }
            | Event::SignatureCounted { key, .. }
            | Event::Restored { key, .. }
            | Event::Retired { key } => key,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Violation {
    UnknownKey {
        index: usize,
        key: KeyId,
    },
    DuplicateKey {
        index: usize,
        key: KeyId,
    },
    CommitmentReuse {
        index: usize,
        commitment: CommitmentId,
        first: KeyId,
    },
    EventAfterRetirement {
        index: usize,
        key: KeyId,
    },
    CounterNotSuccessor {
        index: usize,
        key: KeyId,
        expected: u64,
        got: u64,
    },
    CounterOverflow {
        index: usize,
        key: KeyId,
    },
    CounterRollback {
        index: usize,
        key: KeyId,
        last: u64,
        restored: u64,
    },
    StageRelabelledA1 {
        index: usize,
        key: KeyId,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Advisory {
    QPolicyExceeded {
        index: usize,
        key: KeyId,
        counter: u64,
    },
    CommitmentReuseV01 {
        index: usize,
        commitment: CommitmentId,
        first: KeyId,
    },
    CounterAdvancedByRestore {
        index: usize,
        key: KeyId,
        last: u64,
        restored: u64,
    },
    StageRuleNotInV01 {
        index: usize,
        key: KeyId,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyState {
    pub commitment: CommitmentId,
    pub stage: ExposureStage,
    pub counter: u64,
    pub retired: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Report {
    pub violations: Vec<Violation>,
    pub advisories: Vec<Advisory>,
    pub states: BTreeMap<KeyId, KeyState>,
}

pub fn validate(rev: PolicyRevision, events: &[Event]) -> Report {
    let mut r = Report::default();
    let mut commits: BTreeMap<CommitmentId, KeyId> = BTreeMap::new();
    for (index, ev) in events.iter().enumerate() {
        if let Event::Created { key, commitment } = *ev {
            if r.states.contains_key(&key) {
                r.violations.push(Violation::DuplicateKey { index, key });
                continue;
            }
            if let Some(&first) = commits.get(&commitment) {
                match rev {
                    PolicyRevision::V0_2 => r.violations.push(Violation::CommitmentReuse {
                        index,
                        commitment,
                        first,
                    }),
                    PolicyRevision::V0_1 => r.advisories.push(Advisory::CommitmentReuseV01 {
                        index,
                        commitment,
                        first,
                    }),
                }
            } else {
                commits.insert(commitment, key);
            }
            r.states.insert(
                key,
                KeyState {
                    commitment,
                    stage: ExposureStage::A1,
                    counter: 0,
                    retired: false,
                },
            );
            continue;
        }
        let key = ev.key();
        let st = match r.states.get_mut(&key) {
            Some(s) => s,
            None => {
                r.violations.push(Violation::UnknownKey { index, key });
                continue;
            }
        };
        if st.retired {
            r.violations
                .push(Violation::EventAfterRetirement { index, key });
            continue;
        }
        match *ev {
            Event::Disclosed { .. } => st.stage = ExposureStage::A2,
            Event::SignatureCounted { counter, .. } => match st.counter.checked_add(1) {
                None => r.violations.push(Violation::CounterOverflow { index, key }),
                Some(expected) if expected != counter => {
                    r.violations.push(Violation::CounterNotSuccessor {
                        index,
                        key,
                        expected,
                        got: counter,
                    })
                }
                Some(next) => {
                    st.counter = next;
                    if next > Q_POLICY {
                        r.advisories.push(Advisory::QPolicyExceeded {
                            index,
                            key,
                            counter: next,
                        });
                    }
                }
            },
            Event::Restored { counter, stage, .. } => {
                if counter < st.counter {
                    r.violations.push(Violation::CounterRollback {
                        index,
                        key,
                        last: st.counter,
                        restored: counter,
                    });
                } else if counter > st.counter {
                    r.advisories.push(Advisory::CounterAdvancedByRestore {
                        index,
                        key,
                        last: st.counter,
                        restored: counter,
                    });
                    st.counter = counter;
                }
                if stage < st.stage {
                    match rev {
                        PolicyRevision::V0_2 => r
                            .violations
                            .push(Violation::StageRelabelledA1 { index, key }),
                        PolicyRevision::V0_1 => r
                            .advisories
                            .push(Advisory::StageRuleNotInV01 { index, key }),
                    }
                } else {
                    st.stage = stage;
                }
            }
            Event::Retired { .. } => st.retired = true,
            Event::Created { .. } => {}
        }
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;
    use PolicyRevision::*;
    const K1: KeyId = KeyId(1);
    const K2: KeyId = KeyId(2);
    const C1: CommitmentId = CommitmentId([0x11; 32]);
    const C2: CommitmentId = CommitmentId([0x22; 32]);
    fn mk(k: KeyId, c: CommitmentId) -> Event {
        Event::Created {
            key: k,
            commitment: c,
        }
    }
    fn sig(k: KeyId, n: u64) -> Event {
        Event::SignatureCounted { key: k, counter: n }
    }
    fn rst(k: KeyId, n: u64, s: ExposureStage) -> Event {
        Event::Restored {
            key: k,
            counter: n,
            stage: s,
        }
    }

    #[test]
    fn empty_log_is_empty_report() {
        assert_eq!(validate(V0_2, &[]), Report::default());
    }
    #[test]
    fn valid_lifecycle_passes_both_revisions() {
        let log = [
            mk(K1, C1),
            Event::Disclosed {
                key: K1,
                kind: DisclosureKind::Broadcast,
            },
            sig(K1, 1),
            sig(K1, 2),
            rst(K1, 2, ExposureStage::A2),
            Event::Retired { key: K1 },
        ];
        for rev in [V0_1, V0_2] {
            let r = validate(rev, &log);
            assert!(r.violations.is_empty() && r.advisories.is_empty());
            assert_eq!(
                r.states[&K1],
                KeyState {
                    commitment: C1,
                    stage: ExposureStage::A2,
                    counter: 2,
                    retired: true
                }
            );
        }
    }
    #[test]
    fn duplicate_key_rejected() {
        let r = validate(V0_2, &[mk(K1, C1), mk(K1, C2)]);
        assert_eq!(
            r.violations,
            vec![Violation::DuplicateKey { index: 1, key: K1 }]
        );
        assert_eq!(r.states[&K1].commitment, C1);
    }
    #[test]
    fn commitment_reuse_is_violation_under_v02() {
        let r = validate(V0_2, &[mk(K1, C1), mk(K2, C1)]);
        assert_eq!(
            r.violations,
            vec![Violation::CommitmentReuse {
                index: 1,
                commitment: C1,
                first: K1
            }]
        );
    }
    #[test]
    fn commitment_reuse_is_advisory_only_under_v01() {
        let r = validate(V0_1, &[mk(K1, C1), mk(K2, C1)]);
        assert!(r.violations.is_empty());
        assert_eq!(
            r.advisories,
            vec![Advisory::CommitmentReuseV01 {
                index: 1,
                commitment: C1,
                first: K1
            }]
        );
    }
    #[test]
    fn unknown_key_rejected() {
        let r = validate(V0_2, &[sig(K2, 1)]);
        assert_eq!(
            r.violations,
            vec![Violation::UnknownKey { index: 0, key: K2 }]
        );
        assert!(r.states.is_empty());
    }
    #[test]
    fn counter_gap_and_repeat_rejected() {
        let r = validate(V0_2, &[mk(K1, C1), sig(K1, 2), sig(K1, 1), sig(K1, 1)]);
        assert_eq!(
            r.violations,
            vec![
                Violation::CounterNotSuccessor {
                    index: 1,
                    key: K1,
                    expected: 1,
                    got: 2
                },
                Violation::CounterNotSuccessor {
                    index: 3,
                    key: K1,
                    expected: 2,
                    got: 1
                },
            ]
        );
        assert_eq!(r.states[&K1].counter, 1);
    }
    #[test]
    fn restore_rollback_rejected_and_not_applied() {
        let r = validate(
            V0_2,
            &[
                mk(K1, C1),
                sig(K1, 1),
                sig(K1, 2),
                rst(K1, 1, ExposureStage::A1),
            ],
        );
        assert_eq!(
            r.violations,
            vec![Violation::CounterRollback {
                index: 3,
                key: K1,
                last: 2,
                restored: 1
            }]
        );
        assert_eq!(r.states[&K1].counter, 2);
    }
    #[test]
    fn restore_forward_is_advisory_and_adopted() {
        let r = validate(
            V0_2,
            &[mk(K1, C1), rst(K1, 5, ExposureStage::A1), sig(K1, 6)],
        );
        assert!(r.violations.is_empty());
        assert_eq!(
            r.advisories,
            vec![Advisory::CounterAdvancedByRestore {
                index: 1,
                key: K1,
                last: 0,
                restored: 5
            }]
        );
        assert_eq!(r.states[&K1].counter, 6);
    }
    #[test]
    fn stage_relabel_rejected_under_v02_and_stays_a2() {
        let log = [
            mk(K1, C1),
            Event::Disclosed {
                key: K1,
                kind: DisclosureKind::Signature,
            },
            rst(K1, 0, ExposureStage::A1),
        ];
        let r = validate(V0_2, &log);
        assert_eq!(
            r.violations,
            vec![Violation::StageRelabelledA1 { index: 2, key: K1 }]
        );
        assert_eq!(r.states[&K1].stage, ExposureStage::A2);
        let r1 = validate(V0_1, &log);
        assert!(r1.violations.is_empty());
        assert_eq!(
            r1.advisories,
            vec![Advisory::StageRuleNotInV01 { index: 2, key: K1 }]
        );
        assert_eq!(r1.states[&K1].stage, ExposureStage::A2);
    }
    #[test]
    fn events_after_retirement_rejected() {
        let r = validate(
            V0_2,
            &[
                mk(K1, C1),
                Event::Retired { key: K1 },
                sig(K1, 1),
                Event::Retired { key: K1 },
            ],
        );
        assert_eq!(
            r.violations,
            vec![
                Violation::EventAfterRetirement { index: 2, key: K1 },
                Violation::EventAfterRetirement { index: 3, key: K1 },
            ]
        );
        assert_eq!(r.states[&K1].counter, 0);
    }
    #[test]
    fn q_policy_boundary_is_advisory_only() {
        let r = validate(
            V0_2,
            &[
                mk(K1, C1),
                rst(K1, Q_POLICY - 1, ExposureStage::A2),
                sig(K1, Q_POLICY),
                sig(K1, Q_POLICY + 1),
            ],
        );
        assert!(r.violations.is_empty());
        assert_eq!(
            r.advisories[1..],
            [Advisory::QPolicyExceeded {
                index: 3,
                key: K1,
                counter: Q_POLICY + 1
            }]
        );
        assert_eq!(r.advisories.len(), 2);
    }
    #[test]
    fn counter_overflow_boundary_rejected() {
        let r = validate(
            V0_2,
            &[
                mk(K1, C1),
                rst(K1, u64::MAX - 1, ExposureStage::A2),
                sig(K1, u64::MAX),
                sig(K1, 0),
            ],
        );
        assert_eq!(
            r.violations,
            vec![Violation::CounterOverflow { index: 3, key: K1 }]
        );
        assert_eq!(r.states[&K1].counter, u64::MAX);
    }
    #[test]
    fn keys_are_independent() {
        let r = validate(
            V0_2,
            &[mk(K1, C1), mk(K2, C2), sig(K1, 1), sig(K2, 1), sig(K2, 2)],
        );
        assert!(r.violations.is_empty());
        assert_eq!((r.states[&K1].counter, r.states[&K2].counter), (1, 2));
    }
    #[test]
    fn validation_is_deterministic() {
        let log = [
            mk(K1, C1),
            mk(K2, C1),
            sig(K1, 3),
            rst(K1, 0, ExposureStage::A1),
            Event::Retired { key: K2 },
            sig(K2, 1),
        ];
        let a = validate(V0_2, &log);
        for _ in 0..100 {
            assert_eq!(validate(V0_2, &log), a);
        }
    }
}
