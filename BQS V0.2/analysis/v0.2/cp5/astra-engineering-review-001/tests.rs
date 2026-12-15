use super::*;
fn rec(n:u32, deps:&[u32]) -> Record {
    Record { id:Id(n), kind:Kind::Implementation, evidence:format!("synthetic-{n}"),
             dependencies:deps.iter().copied().map(Id).collect(), requests_qualification:false }
}
#[test] fn deterministic_diamond() {
    let mut v=vec![rec(4,&[3,2,2]),rec(3,&[1]),rec(2,&[1]),rec(1,&[])];
    v[0].kind=Kind::Regression;
    let (ordered,edges)=verify(&v).unwrap();
    assert_eq!(ordered,vec![(Id(1),Kind::Implementation),(Id(2),Kind::Implementation),(Id(3),Kind::Implementation),(Id(4),Kind::Regression)]);
    assert_eq!(edges,4); v.reverse(); assert_eq!(verify(&v),Ok((ordered,edges)));
}
#[test] fn duplicate(){assert_eq!(verify(&[rec(2,&[]),rec(2,&[])]),Err(Error::Duplicate(Id(2))));}
#[test] fn invalid_ref(){assert_eq!(verify(&[rec(2,&[3])]),Err(Error::InvalidReference(Id(2),Id(3))));}
#[test] fn missing_evidence(){let mut r=rec(1,&[]);r.evidence.clear();assert_eq!(verify(&[r]),Err(Error::MissingEvidence(Id(1))));}
#[test] fn missing_dependency(){let mut r=rec(1,&[]);r.kind=Kind::Regression;assert_eq!(verify(&[r]),Err(Error::MissingDependency(Id(1))));}
#[test] fn cycle(){assert_eq!(verify(&[rec(3,&[2]),rec(2,&[3])]),Err(Error::Cycle { groups: vec![vec![Id(2),Id(3)]], blocked: vec![] }));}
#[test] fn boundaries(){assert_eq!(add(usize::MAX,0),Ok(usize::MAX));assert_eq!(add(usize::MAX,1),Err(Error::Overflow));}
#[test] fn promotion(){let mut r=rec(1,&[]);r.kind=Kind::Mathematical;r.requests_qualification=true;assert_eq!(verify(&[r]),Err(Error::UnsupportedPromotion(Id(1))));}
#[test] fn empty(){assert_eq!(verify(&[]),Ok((vec![],0)));}

#[test]
fn cycle_groups_and_blocked_descendants() {
    let mut records = vec![rec(1,&[2]),rec(2,&[1]),rec(3,&[2]),rec(4,&[4]),
                           rec(5,&[3,4]),rec(6,&[])];
    let expected = Err(Error::Cycle {
        groups: vec![vec![Id(1),Id(2)],vec![Id(4)]],
        blocked: vec![Id(3),Id(5)],
    });
    assert_eq!(verify(&records), expected);
    records.reverse();
    assert_eq!(verify(&records), expected);
}
