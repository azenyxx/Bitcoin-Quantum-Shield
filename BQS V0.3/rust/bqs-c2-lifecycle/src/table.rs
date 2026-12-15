//! Abstract transition table: an encoding independent of [`crate::model::Model::apply`].
//! The test suite checks that both agree on all 54 (state, event) cells.
use crate::model::{Kind, State};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Expect {
    To(State),
    Reject(&'static str),
}

pub fn expected(from: Option<State>, k: Kind) -> Expect {
    use Expect::{Reject, To};
    use State::*;
    match (from, k) {
        (None, Kind::Provision) => To(Provisioned),
        (None, Kind::Quarantine | Kind::Notice | Kind::Bind) => To(Quarantined),
        (None, _) => Reject("Unknown"),
        (Some(_), Kind::Provision) => Reject("AlreadyExists"),
        (Some(_), Kind::Quarantine) => To(Quarantined),
        (Some(s), Kind::Notice) => To(s),
        (Some(Quarantined), Kind::Bind) => To(Quarantined),
        (Some(_), Kind::Bind) => Reject("NotQuarantined"),
        (Some(Quarantined | Retired), _) => Reject("Terminal"),
        (Some(RecoveredLocked), Kind::Enroll | Kind::Release) => Reject("Locked"),
        (Some(RecoveredLocked), Kind::BeginRecovery) => To(RecoveredLocked),
        (Some(RecoveredLocked), Kind::Reconcile) => To(Enrolled),
        (Some(RecoveredLocked), Kind::Retire) => To(Retired),
        (Some(Provisioned), Kind::Enroll) => To(Enrolled),
        (Some(Provisioned), Kind::Release) => Reject("NotEnrolled"),
        (Some(Provisioned | Enrolled), Kind::BeginRecovery) => To(RecoveredLocked),
        (Some(Provisioned | Enrolled), Kind::Reconcile) => Reject("NotRecovering"),
        (Some(Provisioned | Enrolled), Kind::Retire) => To(Retired),
        (Some(Enrolled), Kind::Enroll | Kind::Release) => To(Enrolled),
    }
}

pub fn markdown() -> String {
    let mut out = String::from("| from \\ event |");
    for k in Kind::ALL {
        out.push_str(&format!(" {} |", k.name()));
    }
    out.push_str("\n|---|");
    out.push_str(&"---|".repeat(Kind::ALL.len()));
    out.push('\n');
    for s in std::iter::once(None).chain(State::ALL.map(Some)) {
        out.push_str(&format!("| {} |", s.map_or("absent", State::name)));
        for k in Kind::ALL {
            let cell = match expected(s, k) {
                Expect::To(t) => format!("→ {}", t.name()),
                Expect::Reject(r) => format!("✗ {r}"),
            };
            out.push_str(&format!(" {cell} |"));
        }
        out.push('\n');
    }
    out
}
