//! CP10.5.1 targeted closure R2: synthetic request/input/chain/context metadata.
use bqs_math::{context::*, domain::*, lifecycle::Scope};

fn base() -> DiagnosticContext {
    let scope = Scope {
        key: KeyId::try_from(7u128).unwrap(),
        occurrence: LeafOccurrence::try_from(3u128).unwrap(),
        context: [0x33; 32],
    };
    DiagnosticContext::from_scope(
        RequestId::try_from(11u128).unwrap(),
        &scope,
        SyntheticInput([0x11; 32]),
        SyntheticChain([0x22; 32]),
    )
}

fn variants() -> Vec<DiagnosticContext> {
    let b = base();
    let mut input = b.clone();
    input.input = SyntheticInput([0x12; 32]);
    let mut chain = b.clone();
    chain.chain = SyntheticChain([0x23; 32]);
    let mut context = b.clone();
    context.context = OpaqueContext([0x34; 32]);
    let mut request = b.clone();
    request.request = RequestId::try_from(12u128).unwrap();
    vec![b, input, chain, context, request]
}

#[test]
fn input_chain_context_and_request_remain_distinguishable() {
    let v = variants();
    for (i, x) in v.iter().enumerate() {
        for (j, y) in v.iter().enumerate() {
            assert_eq!(i == j, x == y, "value equality {i},{j}");
            assert_eq!(
                i == j,
                x.encode() == y.encode(),
                "encoding equality {i},{j}"
            );
        }
    }
}

#[test]
fn version_one_scope_cannot_distinguish_input_or_chain() {
    let v = variants();
    // Documents the remaining gap: the unchanged v1 Scope drops request, input and chain.
    assert_eq!(v[0].scope(), v[1].scope());
    assert_eq!(v[0].scope(), v[2].scope());
    assert_eq!(v[0].scope(), v[4].scope());
    assert_ne!(v[0].scope(), v[3].scope());
}

#[test]
fn separate_representation_round_trips_and_rejects_malformed() {
    for x in variants() {
        let bytes = x.encode();
        assert_eq!(bytes.len(), ENCODED_LEN);
        assert_eq!(&bytes[0..4], b"BQSC");
        assert_eq!(DiagnosticContext::decode(&bytes), Ok(x));
        assert_eq!(
            DiagnosticContext::decode(&bytes[..ENCODED_LEN - 1]),
            Err(ContextError::Length)
        );
        let mut long = bytes.to_vec();
        long.push(0);
        assert_eq!(DiagnosticContext::decode(&long), Err(ContextError::Length));
        let mut magic = bytes;
        magic[0] ^= 1;
        assert_eq!(DiagnosticContext::decode(&magic), Err(ContextError::Magic));
        let mut version = bytes;
        version[4] = 2;
        assert_eq!(
            DiagnosticContext::decode(&version),
            Err(ContextError::Version)
        );
    }
}
