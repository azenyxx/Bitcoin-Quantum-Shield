use crate::{
    math::{adverse_abort, bounded_sum, Probability},
    Error,
};
use num_bigint::BigUint;
use std::collections::BTreeSet;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unit {
    OracleQueries,
    SigningRequests,
    PrimitiveEvaluations,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Context {
    pub experiment: String,
    pub unit: Unit,
    pub budget: BigUint,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    Known(Probability),
    Unknown(String),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Status {
    Established,
    Conditional,
    Unqualified,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operation {
    Union,
    Transfer,
    JointMinimum,
}
#[derive(Clone, Debug)]
pub struct Bound {
    reasons: BTreeSet<String>,
    context: Context,
    value: Value,
    status: Status,
    sources: BTreeSet<String>,
    assumptions: BTreeSet<String>,
}
impl Bound {
    pub fn new(
        context: Context,
        value: Value,
        status: Status,
        source: &str,
        assumptions: BTreeSet<String>,
    ) -> Result<Self, Error> {
        if source.trim().is_empty()
            || context.experiment.trim().is_empty()
            || assumptions.iter().any(|s| s.trim().is_empty())
            || (status == Status::Conditional && assumptions.is_empty())
            || matches!(&value,Value::Unknown(s) if s.trim().is_empty())
        {
            return Err(Error::MissingEvidence);
        }
        let status = if !assumptions.is_empty() {
            status.max(Status::Conditional)
        } else {
            status
        };
        let mut reasons = BTreeSet::new();
        let status = if let Value::Unknown(reason) = &value {
            reasons.insert(reason.clone());
            Status::Unqualified
        } else {
            status
        };
        Ok(Self {
            reasons,
            context,
            value,
            status,
            sources: [source.to_owned()].into(),
            assumptions,
        })
    }
    pub fn value(&self) -> &Value {
        &self.value
    }
    pub fn unknown_reasons(&self) -> &BTreeSet<String> {
        &self.reasons
    }
    pub fn status(&self) -> Status {
        self.status
    }
    pub fn sources(&self) -> &BTreeSet<String> {
        &self.sources
    }
    pub fn assumptions(&self) -> &BTreeSet<String> {
        &self.assumptions
    }
    pub fn meets_established_threshold(&self) -> bool {
        self.status == Status::Established
            && matches!(&self.value,Value::Known(p) if p.below_half())
    }
    /// An exact completion probability (or certified lower endpoint) is required.
    /// An upper bound on completion would reverse the conservative direction.
    pub fn with_adverse_abort(
        &self,
        completion: &CompletionEvidence,
        premise: &str,
    ) -> Result<Self, Error> {
        if premise.trim().is_empty() {
            return Err(Error::MissingEvidence);
        }
        let completion_lower = match completion {
            CompletionEvidence::Exact(p) => p,
            CompletionEvidence::CertifiedLower(p, source) if !source.trim().is_empty() => p,
            _ => return Err(Error::MissingEvidence),
        };
        let mut result = self.clone();
        if let CompletionEvidence::CertifiedLower(_, source) = completion {
            result.sources.insert(source.clone());
        }
        if let Value::Known(b) = &self.value {
            result.value = Value::Known(adverse_abort(completion_lower, b));
        }
        result.assumptions.insert(premise.to_owned());
        result.status = result.status.max(Status::Conditional);
        Ok(result)
    }
    /// The caller supplies the event inclusion or coupling as an explicit premise.
    pub fn compose(&self, other: &Self, op: Operation, premise: &str) -> Result<Self, Error> {
        if self.context != other.context {
            return Err(Error::Context);
        }
        if premise.trim().is_empty() {
            return Err(Error::MissingEvidence);
        }
        let value = match (&self.value, &other.value) {
            (Value::Known(a), Value::Known(b)) => Value::Known(match op {
                Operation::Union | Operation::Transfer => bounded_sum(a, b),
                Operation::JointMinimum => a.min(b).clone(),
            }),
            (Value::Unknown(s), _) | (_, Value::Unknown(s)) => Value::Unknown(s.clone()),
        };
        let mut result = self.clone();
        result.reasons.extend(other.reasons.iter().cloned());
        result.value = value;
        result.status = self.status.max(other.status).max(Status::Conditional);
        result.sources.extend(other.sources.iter().cloned());
        result.assumptions.extend(other.assumptions.iter().cloned());
        result.assumptions.insert(premise.to_owned());
        Ok(result)
    }
}
/// Add one common simulation charge and all independently charged event bounds.
/// For separate simulations include each loss in the corresponding branch before calling.
pub fn account(common: &Bound, branches: &[Bound], coverage: &str) -> Result<Bound, Error> {
    if coverage.trim().is_empty() {
        return Err(Error::MissingEvidence);
    }
    let mut total = common.clone();
    total.assumptions.insert(coverage.to_owned());
    total.status = total.status.max(Status::Conditional);
    for branch in branches {
        total = total.compose(branch, Operation::Union, coverage)?;
    }
    Ok(total)
}

#[derive(Clone, Debug)]
pub enum CompletionEvidence {
    Exact(Probability),
    CertifiedLower(Probability, String),
    Upper(Probability),
}
