//! GENERATED from the table behind CANONICAL-ASSURANCE-REGISTER.json. Do not edit by hand.
use crate::{
    ClauseClass, Evidence, EvidenceClass, Obligation, ObligationKind, ObligationStatus, Register,
    SourceRef, SpecClause,
};

fn s(l: &str, h: &str) -> SourceRef {
    SourceRef {
        locator: l.into(),
        sha256: h.into(),
    }
}

/// The eleven canonical obligations and representative clauses; all OPEN.
pub fn canonical_register() -> Register {
    Register {
        obligations: vec![
            Obligation { id: r#"C2-INST"#.into(), kind: ObligationKind::Specification, status: ObligationStatus::Open, text: r#"Specification obligation: Controlled document covering C2-INST-1..4; independent consistency review. Definitions only; no proof is a precondition."#.into(), depends_on: vec![], evidence: vec![Evidence { id: r#"EV-OS1"#.into(), class: EvidenceClass::Established, statement: r#"O s1 identified as OBJ v0.2 section 1 (citation only)"#.into(), source: s("H2-MATHEMATICAL-QUALIFICATION.md", "c3ddb2cd7a688159a1ba56d8a33f8cc9ae5d59ae66f8a546f8b44c403bc41854") }], reviewer_acceptance: None },
            Obligation { id: r#"LC-A2-MAP"#.into(), kind: ObligationKind::Specification, status: ObligationStatus::Open, text: r#"Specification obligation: Controlled document covering LC-A2-MAP-1..4 with an explicit initial view; consistency review against C2-INST and the 9/15 Lean model scope. Definitions only."#.into(), depends_on: vec![r#"C2-INST"#.into()], evidence: vec![], reviewer_acceptance: None },
            Obligation { id: r#"AUD2-HIST"#.into(), kind: ObligationKind::Decision, status: ObligationStatus::Open, text: r#"Determine from O s1 and D whether an admissible A2 history can contain >=2 distinct released rank vectors for one effective c2 identity; keep A2, A3, A4 and stress distinct; T is a target-population limit, not a release cap"#.into(), depends_on: vec![r#"C2-INST"#.into(), r#"LC-A2-MAP"#.into()], evidence: vec![], reviewer_acceptance: None },
            Obligation { id: r#"AUD2-C1"#.into(), kind: ObligationKind::Proof, status: ObligationStatus::Open, text: r#"Bound equal 512-bit H_20 rank on distinct frames under shared oracle with an authenticated QROM theorem"#.into(), depends_on: vec![r#"C2-INST"#.into(), r#"AUD2-HIST"#.into()], evidence: vec![], reviewer_acceptance: None },
            Obligation { id: r#"AUD2-CN"#.into(), kind: ObligationKind::Proof, status: ObligationStatus::Open, text: r#"Bound Pr(C) for >=2 releases, if HIST admits them"#.into(), depends_on: vec![r#"AUD2-HIST"#.into()], evidence: vec![], reviewer_acceptance: None },
            Obligation { id: r#"AUD2-REC"#.into(), kind: ObligationKind::Proof, status: ObligationStatus::Open, text: r#"15264-bit start entropy or QROM expansion argument; authenticated backup, clone and rollback semantics"#.into(), depends_on: vec![r#"C2-INST"#.into(), r#"LC-A2-MAP"#.into()], evidence: vec![], reviewer_acceptance: None },
            Obligation { id: r#"AUD2-JOINT"#.into(), kind: ObligationKind::Proof, status: ObligationStatus::Open, text: r#"Independent proof of both kernel comparisons and c1->c2 membership transfer in one common experiment"#.into(), depends_on: vec![r#"C2-INST"#.into(), r#"LC-A2-MAP"#.into(), r#"AUD2-REC"#.into()], evidence: vec![Evidence { id: r#"EV-CR03"#.into(), class: EvidenceClass::Conditional, statement: r#"Kernel estimate Pr(E) <= Pr(C) + [4h^2+(2h+1)^2]/2^288 under unproved comparisons"#.into(), source: s("NATIVE-006 proof-obligations.json", "26bd48e1f1a13dda0f64569ab76ec325fcf30320df11e314444d1bfd620cfc4d") }], reviewer_acceptance: None },
            Obligation { id: r#"AUD2-RES"#.into(), kind: ObligationKind::Proof, status: ObligationStatus::Open, text: r#"Derive x+r <= 2^129-q and justify L; charge stopped-game discrepancies"#.into(), depends_on: vec![r#"C2-INST"#.into(), r#"LC-A2-MAP"#.into()], evidence: vec![], reviewer_acceptance: None },
            Obligation { id: r#"AUD2-WIN"#.into(), kind: ObligationKind::Proof, status: ObligationStatus::Open, text: r#"BQSF frame to BQSAM_v2 correspondence; frame freshness implies WinAt or nonfresh wins charged"#.into(), depends_on: vec![r#"C2-INST"#.into(), r#"LC-A2-MAP"#.into()], evidence: vec![Evidence { id: r#"EV-BQSAM"#.into(), class: EvidenceClass::Established, statement: r#"BQSAM_v2 138-byte reference located for BQS-320-HIGH (not a c2 specification)"#.into(), source: s("BQSAM-V2-SECURITY-ANALYSIS.md", "c50ae20ed8c7dff301420d60a054957c54fd2ad8d86e6339dd4f9fbde866d0c4") }], reviewer_acceptance: None },
            Obligation { id: r#"AUD2-FULL"#.into(), kind: ObligationKind::Proof, status: ObligationStatus::Open, text: r#"Same-game sum of explicit upper bounds at Q=2^128 strictly < 1/2"#.into(), depends_on: vec![r#"AUD2-HIST"#.into(), r#"AUD2-C1"#.into(), r#"AUD2-CN"#.into(), r#"AUD2-REC"#.into(), r#"AUD2-JOINT"#.into(), r#"AUD2-RES"#.into(), r#"AUD2-WIN"#.into(), r#"E_OTHER/PO-IMPL"#.into()], evidence: vec![], reviewer_acceptance: None },
            Obligation { id: r#"E_OTHER/PO-IMPL"#.into(), kind: ObligationKind::ImplementationLayer, status: ObligationStatus::Open, text: r#"Verifier deviation is not assumed negligible; explicit, currently unbounded term (OBJ §5)"#.into(), depends_on: vec![], evidence: vec![Evidence { id: r#"EV-IMPL"#.into(), class: EvidenceClass::Unresolved, statement: r#"Implementation contribution UNKNOWN; neither zero nor strict positivity established"#.into(), source: s("BQS-SECURITY-OBJECTIVE-V0.2.md", "84c6d26fb6a5d471f3a0e61597f6451605bcfb41f8ae57c65d8e9ecaa25f3a6a") }], reviewer_acceptance: None },
        ],
        clauses: vec![
            SpecClause { id: r#"C2-INST-1.1"#.into(), component: r#"C2-INST-1"#.into(), class: ClauseClass::Established, text: r#"O s1 = OBJ v0.2 section 1"#.into(), sources: vec![s("H2-MATHEMATICAL-QUALIFICATION.md", "c3ddb2cd7a688159a1ba56d8a33f8cc9ae5d59ae66f8a546f8b44c403bc41854")], approved_by: None },
            SpecClause { id: r#"C2-INST-1.3"#.into(), component: r#"C2-INST-1"#.into(), class: ClauseClass::Proposed, text: r#"OBJ governs objective; DEF governs mechanics; correspondence explicit"#.into(), sources: vec![], approved_by: None },
            SpecClause { id: r#"MC-01"#.into(), component: r#"C2-INST-1"#.into(), class: ClauseClass::Proposed, text: r#"Adjudication at adversary output over the full transcript"#.into(), sources: vec![], approved_by: None },
            SpecClause { id: r#"C2-INST-2.1"#.into(), component: r#"C2-INST-2"#.into(), class: ClauseClass::Established, text: r#"c2 layout per C2-EXP-1 sections 3-5"#.into(), sources: vec![s("C2-EXP-1-SPECIFICATION.md", "157f8826db6c8f3f48378e663794ed5fcad468c0fd35ed4586748dd4c96e0a5c")], approved_by: None },
            SpecClause { id: r#"MC-04"#.into(), component: r#"C2-INST-3"#.into(), class: ClauseClass::Assumption, text: r#"A-TRUNC-c2 shared H_512 prefix truncations"#.into(), sources: vec![], approved_by: None },
            SpecClause { id: r#"C2-INST-4.1"#.into(), component: r#"C2-INST-4"#.into(), class: ClauseClass::Established, text: r#"BQSAM_v2 138-byte BQS-320-HIGH message"#.into(), sources: vec![s("BQSAM-V2-SECURITY-ANALYSIS.md", "c50ae20ed8c7dff301420d60a054957c54fd2ad8d86e6339dd4f9fbde866d0c4")], approved_by: None },
            SpecClause { id: r#"MC-03"#.into(), component: r#"C2-INST-4"#.into(), class: ClauseClass::Proposed, text: r#"c2 win via EXP section 6 with BQSAM_v2 coverage reference"#.into(), sources: vec![], approved_by: None },
            SpecClause { id: r#"C2-INST-4.PD"#.into(), component: r#"C2-INST-4"#.into(), class: ClauseClass::ProofDependency, text: r#"BQSF coverage of BQSAM_v2 elements (AUD2-WIN)"#.into(), sources: vec![], approved_by: None },
        ],
    }
}
