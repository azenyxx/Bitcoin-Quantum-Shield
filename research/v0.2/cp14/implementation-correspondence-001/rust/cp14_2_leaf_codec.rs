//! CP14.2 targeted evidence for LEAF-RT and ALG-RT. These are executed tests, not a proof.
//! Exhaustive over all 256 algorithm bytes; over key contents only three sample patterns per algorithm.
use bqs_native::{leaf_script, parse_leaf, OP_CHECKPQSIG_X};
use bqs_pqcrypto::AlgId;

#[test]
fn cp14_2_alg_codec_and_leaf_round_trip() {
    let (mut decodable, mut admitted) = (0usize, 0usize);
    for b in 0u8..=255 {
        let Ok(a) = AlgId::from_byte(b) else { continue };
        decodable += 1;
        assert!(a.to_byte() == b && AlgId::from_byte(a.to_byte()).ok() == Some(a), "ALG-RT fails at {b:#04x}");
        let pl = a.pk_len();
        let mut rt = true;
        for pat in [0x00u8, 0xff, 0x5a] {
            let pk: Vec<u8> = (0..pl).map(|i| pat ^ (i as u8)).collect();
            let leaf = leaf_script(a, &pk);
            rt &= *leaf.last().unwrap() == OP_CHECKPQSIG_X
                && matches!(parse_leaf(&leaf), Ok((a2, pk2)) if a2 == a && pk2 == &pk[..]);
        }
        println!("CP14.2 alg {b:#04x} pk_len {pl} fits_len_byte {} round_trip {rt}", pl < 256);
        if pl < 256 {
            admitted += 1;
            assert!(rt, "LEAF-RT fails on admitted alg {b:#04x}");
            if pl > 0 { assert!(parse_leaf(&leaf_script(a, &vec![0u8; pl - 1])).is_err()); }
        } else {
            assert!(!rt, "round trip beyond the one-byte length field");
        }
    }
    println!("CP14.2 decodable {decodable} admitted {admitted}");
    assert!(admitted > 0);
}
