//! BQS V0.2 CP7 — DIAGNOSTIC-ONLY key-lifecycle metadata validation (synthetic records only).
//!
//! Derived from research/v0.2/cp7/rust-key-lifecycle-001/rust/lifecycle_metadata.rs
//! (SHA-256 47cab50789268db6…, preserved unchanged) under
//! BQS-V0.2-CP7-RUST-LIFECYCLE-INTEGRATION-001. Changes:
//! - F-V02-081: private report fields; explicit `Status`; authoritative-looking state is only
//!   available as `ValidatedStates` when `Status::Validated`; otherwise only a non-authoritative
//!   `DiagnosticTrace`.
//! - F-V02-082: a restore that advances the counter beyond Q_POLICY emits the same
//!   `QPolicyExceeded` advisory as `SignatureCounted`.
//! - Unobserved counter or stage advances introduced by `Restored` are reported as `Incomplete`.
//! - D1: `CONTROLLING_REVISION` = v0.2; v0.1 remains selectable for historical traceability.
//!
//! Traced requirements: PQ-KEY-LIFECYCLE-POLICY.md (v0.1, historical), PQ-KEY-LIFECYCLE-POLICY-V0.2.md
//! (controlling, D1), CP2F SP-6. Q_POLICY is advisory only (D9).
//!
//! Scope limits: no seeds, keys, signatures, messages, leaves or paths. No production call sites.
//! `SignatureCounted` is a counter event only: not Auth(H), not Signed(H), not W-OBJ/W-DEF (AMB-2 open).
//! No persistence, erasure, entropy, rollback-resistance or authorization property is claimed.
#![forbid(unsafe_code)]

use std::collections::BTreeMap;

/// q_policy (v0.1/v0.2): documentation and advisory diagnostics only, not a proven threshold.
pub const Q_POLICY: u64 = 1 << 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct KeyId(pub u64);

/// Opaque synthetic commitment label (not a real root).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct CommitmentId(pub [u8; 32]);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PolicyRevision {
    /// Historical (traceability only).
    V0_1,
    /// Controlling for current diagnostic engineering (Owner decision D1).
    V0_2,
}

/// Owner decision D1. Selection does not establish mathematical sufficiency of v0.2.
pub const CONTROLLING_REVISION: PolicyRevision = PolicyRevision::V0_2;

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

/// Invalid input: any violation makes the report `Status::Invalid`.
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

/// Diagnostic observations. They never change `Status` (D9: advisory only).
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

/// Information the log asserts but does not itself account for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Incomplete {
    UnobservedCounterAdvance {
        index: usize,
        key: KeyId,
        last: u64,
        restored: u64,
    },
    UnobservedStageAdvance {
        index: usize,
        key: KeyId,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    /// At least one violation. No validated state is available.
    Invalid,
    /// No violation, but the log contains unaccounted-for advances. No validated state is available.
    Incomplete,
    /// No violation and nothing incomplete. Validated synthetic metadata only; grants no authority.
    Validated,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyState {
    pub commitment: CommitmentId,
    pub stage: ExposureStage,
    pub counter: u64,
    pub retired: bool,
}

/// Non-authoritative reconstruction of the log, available for every status.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiagnosticTrace(BTreeMap<KeyId, KeyState>);

/// Key states of a log with `Status::Validated` only.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValidatedStates(BTreeMap<KeyId, KeyState>);

impl DiagnosticTrace {
    pub fn get(&self, key: &KeyId) -> Option<&KeyState> {
        self.0.get(key)
    }
    pub fn len(&self) -> usize {
        self.0.len()
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl ValidatedStates {
    pub fn get(&self, key: &KeyId) -> Option<&KeyState> {
        self.0.get(key)
    }
    pub fn len(&self) -> usize {
        self.0.len()
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report {
    revision: PolicyRevision,
    violations: Vec<Violation>,
    advisories: Vec<Advisory>,
    incomplete: Vec<Incomplete>,
    states: BTreeMap<KeyId, KeyState>,
}

impl Report {
    pub fn revision(&self) -> PolicyRevision {
        self.revision
    }
    pub fn status(&self) -> Status {
        if !self.violations.is_empty() {
            Status::Invalid
        } else if !self.incomplete.is_empty() {
            Status::Incomplete
        } else {
            Status::Validated
        }
    }
    pub fn violations(&self) -> &[Violation] {
        &self.violations
    }
    pub fn advisories(&self) -> &[Advisory] {
        &self.advisories
    }
    pub fn incomplete(&self) -> &[Incomplete] {
        &self.incomplete
    }
    /// `Some` only when `status() == Status::Validated`.
    pub fn validated_states(&self) -> Option<ValidatedStates> {
        match self.status() {
            Status::Validated => Some(ValidatedStates(self.states.clone())),
            Status::Invalid | Status::Incomplete => None,
        }
    }
    /// Always available; never authoritative.
    pub fn diagnostic_trace(&self) -> DiagnosticTrace {
        DiagnosticTrace(self.states.clone())
    }
}

/// Validate under the Owner-approved controlling revision (D1: v0.2).
pub fn validate_controlling(events: &[Event]) -> Report {
    validate(CONTROLLING_REVISION, events)
}

/// Validate under an explicitly selected revision (v0.1 retained for traceability).
pub fn validate(rev: PolicyRevision, events: &[Event]) -> Report {
    let mut r = Report {
        revision: rev,
        violations: Vec::new(),
        advisories: Vec::new(),
        incomplete: Vec::new(),
        states: BTreeMap::new(),
    };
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
                    let last = st.counter;
                    r.advisories.push(Advisory::CounterAdvancedByRestore {
                        index,
                        key,
                        last,
                        restored: counter,
                    });
                    r.incomplete.push(Incomplete::UnobservedCounterAdvance {
                        index,
                        key,
                        last,
                        restored: counter,
                    });
                    st.counter = counter;
                    if counter > Q_POLICY {
                        r.advisories.push(Advisory::QPolicyExceeded {
                            index,
                            key,
                            counter,
                        });
                    }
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
                    if stage > st.stage {
                        r.incomplete
                            .push(Incomplete::UnobservedStageAdvance { index, key });
                    }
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
    fn tr(r: &Report, k: KeyId) -> KeyState {
        *r.diagnostic_trace().get(&k).unwrap()
    }
    fn q_adv(r: &Report) -> Vec<Advisory> {
        r.advisories()
            .iter()
            .filter(|a| matches!(a, Advisory::QPolicyExceeded { .. }))
            .cloned()
            .collect()
    }

    // ---- Original 15 scenarios (assertion values unchanged; access via accessors) ----
    #[test]
    fn empty_log_is_empty_report() {
        let r = validate(V0_2, &[]);
        assert_eq!(r.status(), Status::Validated);
        assert!(
            r.violations().is_empty() && r.advisories().is_empty() && r.incomplete().is_empty()
        );
        assert!(r.diagnostic_trace().is_empty() && r.validated_states().unwrap().is_empty());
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
            assert!(r.violations().is_empty() && r.advisories().is_empty());
            assert_eq!(
                *r.validated_states().unwrap().get(&K1).unwrap(),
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
            r.violations().to_vec(),
            vec![Violation::DuplicateKey { index: 1, key: K1 }]
        );
        assert_eq!(tr(&r, K1).commitment, C1);
    }
    #[test]
    fn commitment_reuse_is_violation_under_v02() {
        let r = validate(V0_2, &[mk(K1, C1), mk(K2, C1)]);
        assert_eq!(
            r.violations().to_vec(),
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
        assert!(r.violations().is_empty());
        assert_eq!(
            r.advisories().to_vec(),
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
            r.violations().to_vec(),
            vec![Violation::UnknownKey { index: 0, key: K2 }]
        );
        assert!(r.diagnostic_trace().is_empty());
    }
    #[test]
    fn counter_gap_and_repeat_rejected() {
        let r = validate(V0_2, &[mk(K1, C1), sig(K1, 2), sig(K1, 1), sig(K1, 1)]);
        assert_eq!(
            r.violations().to_vec(),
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
        assert_eq!(tr(&r, K1).counter, 1);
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
            r.violations().to_vec(),
            vec![Violation::CounterRollback {
                index: 3,
                key: K1,
                last: 2,
                restored: 1
            }]
        );
        assert_eq!(tr(&r, K1).counter, 2);
    }
    #[test]
    fn restore_forward_is_advisory_and_adopted() {
        let r = validate(
            V0_2,
            &[mk(K1, C1), rst(K1, 5, ExposureStage::A1), sig(K1, 6)],
        );
        assert!(r.violations().is_empty());
        assert_eq!(
            r.advisories().to_vec(),
            vec![Advisory::CounterAdvancedByRestore {
                index: 1,
                key: K1,
                last: 0,
                restored: 5
            }]
        );
        assert_eq!(tr(&r, K1).counter, 6);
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
            r.violations().to_vec(),
            vec![Violation::StageRelabelledA1 { index: 2, key: K1 }]
        );
        assert_eq!(tr(&r, K1).stage, ExposureStage::A2);
        let r1 = validate(V0_1, &log);
        assert!(r1.violations().is_empty());
        assert_eq!(
            r1.advisories().to_vec(),
            vec![Advisory::StageRuleNotInV01 { index: 2, key: K1 }]
        );
        assert_eq!(tr(&r1, K1).stage, ExposureStage::A2);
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
            r.violations().to_vec(),
            vec![
                Violation::EventAfterRetirement { index: 2, key: K1 },
                Violation::EventAfterRetirement { index: 3, key: K1 },
            ]
        );
        assert_eq!(tr(&r, K1).counter, 0);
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
        assert!(r.violations().is_empty());
        assert_eq!(
            r.advisories()[1..],
            [Advisory::QPolicyExceeded {
                index: 3,
                key: K1,
                counter: Q_POLICY + 1
            }]
        );
        assert_eq!(r.advisories().len(), 2);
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
            r.violations().to_vec(),
            vec![Violation::CounterOverflow { index: 3, key: K1 }]
        );
        assert_eq!(tr(&r, K1).counter, u64::MAX);
    }
    #[test]
    fn keys_are_independent() {
        let r = validate(
            V0_2,
            &[mk(K1, C1), mk(K2, C2), sig(K1, 1), sig(K2, 1), sig(K2, 2)],
        );
        assert!(r.violations().is_empty());
        assert_eq!((tr(&r, K1).counter, tr(&r, K2).counter), (1, 2));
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

    // ---- New targeted cases (F-V02-081, F-V02-082, D1) ----
    #[test]
    fn f081_invalid_report_exposes_no_validated_state() {
        let r = validate(
            V0_2,
            &[
                mk(K1, C1),
                sig(K1, 1),
                rst(K1, 0, ExposureStage::A1),
                sig(K1, 5),
            ],
        );
        assert_eq!(r.status(), Status::Invalid);
        assert_eq!(r.violations().len(), 2);
        assert!(r.validated_states().is_none());
        assert_eq!(tr(&r, K1).counter, 1); // still visible, as a non-authoritative trace only
    }
    #[test]
    fn f081_incomplete_report_exposes_no_validated_state() {
        let r = validate(V0_2, &[mk(K1, C1), rst(K1, 3, ExposureStage::A1)]);
        assert_eq!(r.status(), Status::Incomplete);
        assert_eq!(
            r.incomplete().to_vec(),
            vec![Incomplete::UnobservedCounterAdvance {
                index: 1,
                key: K1,
                last: 0,
                restored: 3
            }]
        );
        assert!(r.validated_states().is_none());
    }
    #[test]
    fn f081_validated_states_match_trace_only_when_validated() {
        let r = validate(V0_2, &[mk(K1, C1), sig(K1, 1)]);
        assert_eq!(r.status(), Status::Validated);
        let v = r.validated_states().unwrap();
        assert_eq!(v.get(&K1), r.diagnostic_trace().get(&K1));
        assert_eq!(v.len(), 1);
    }
    #[test]
    fn f081_unobserved_stage_advance_is_incomplete() {
        let r = validate(V0_2, &[mk(K1, C1), rst(K1, 0, ExposureStage::A2)]);
        assert_eq!(
            r.incomplete().to_vec(),
            vec![Incomplete::UnobservedStageAdvance { index: 1, key: K1 }]
        );
        assert_eq!(r.status(), Status::Incomplete);
        assert_eq!(tr(&r, K1).stage, ExposureStage::A2);
    }
    #[test]
    fn f082_restore_beyond_q_policy_emits_advisory() {
        let r = validate(
            V0_2,
            &[mk(K1, C1), rst(K1, Q_POLICY + 5, ExposureStage::A2)],
        );
        assert_eq!(
            q_adv(&r),
            vec![Advisory::QPolicyExceeded {
                index: 1,
                key: K1,
                counter: Q_POLICY + 5
            }]
        );
        assert!(r.violations().is_empty());
    }
    #[test]
    fn f082_restore_to_exactly_q_policy_emits_no_advisory() {
        let r = validate(V0_2, &[mk(K1, C1), rst(K1, Q_POLICY, ExposureStage::A2)]);
        assert!(q_adv(&r).is_empty());
    }
    #[test]
    fn f082_signature_and_restore_paths_are_consistent() {
        let a = validate(
            V0_2,
            &[
                mk(K1, C1),
                rst(K1, Q_POLICY, ExposureStage::A2),
                sig(K1, Q_POLICY + 1),
            ],
        );
        let b = validate(
            V0_2,
            &[mk(K1, C1), rst(K1, Q_POLICY + 1, ExposureStage::A2)],
        );
        assert_eq!(
            q_adv(&a),
            vec![Advisory::QPolicyExceeded {
                index: 2,
                key: K1,
                counter: Q_POLICY + 1
            }]
        );
        assert_eq!(
            q_adv(&b),
            vec![Advisory::QPolicyExceeded {
                index: 1,
                key: K1,
                counter: Q_POLICY + 1
            }]
        );
    }
    #[test]
    fn f082_advisories_never_change_status() {
        let r = validate(V0_2, &[mk(K1, C1), sig(K1, 1)]);
        let mut log = vec![mk(K1, C1)];
        for n in 1..=Q_POLICY + 2 {
            log.push(sig(K1, n));
        }
        let q = validate(V0_2, &log);
        assert_eq!(q.status(), Status::Validated);
        assert_eq!(q_adv(&q).len(), 2);
        assert_eq!(r.status(), Status::Validated);
    }
    #[test]
    fn d1_controlling_revision_is_v02_and_recorded() {
        assert_eq!(CONTROLLING_REVISION, V0_2);
        let r = validate_controlling(&[mk(K1, C1), mk(K2, C1)]);
        assert_eq!(r.revision(), V0_2);
        assert_eq!(r.status(), Status::Invalid);
        let h = validate(V0_1, &[mk(K1, C1), mk(K2, C1)]);
        assert_eq!(h.revision(), V0_1);
        assert_eq!(h.status(), Status::Validated);
    }
    #[test]
    fn determinism_across_all_statuses() {
        let logs: [&[Event]; 3] = [
            &[mk(K1, C1), sig(K1, 1)],
            &[mk(K1, C1), rst(K1, Q_POLICY + 9, ExposureStage::A2)],
            &[mk(K1, C1), sig(K1, 1), rst(K1, 0, ExposureStage::A1)],
        ];
        for log in logs {
            let a = validate_controlling(log);
            for _ in 0..100 {
                assert_eq!(validate_controlling(log), a);
            }
        }
    }
}
