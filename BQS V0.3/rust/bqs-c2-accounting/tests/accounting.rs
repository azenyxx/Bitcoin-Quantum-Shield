use bqs_c2_accounting::*;

fn one_in(script_sig: u64, items: Vec<u64>, outs: &[u64]) -> TxDescriptor {
    TxDescriptor {
        inputs: vec![InputDescriptor {
            script_sig_len: script_sig,
            witness_item_lens: items,
        }],
        outputs: outs.iter().map(|&l| OutputDescriptor { script_pubkey_len: l }).collect(),
    }
}

#[test]
fn reference_accounting_exact() {
    let tx = TxDescriptor::reference();
    let a = account(&tx).unwrap();
    assert_eq!(tx.inputs[0].witness_item_lens, vec![3_065]);
    assert_eq!(serialized_witness_len(&[3_065]).unwrap(), 3_069);
    assert_eq!(a.witness_size, 3_069);
    assert_eq!(a.stripped_size, 102);
    assert_eq!(a.total_size, 3_173);
    assert_eq!(a.weight, 3_479);
    assert_eq!(a.virtual_size, 870);
    assert!(a.has_witness);
    assert_eq!(
        witness_margin(a.witness_size, STATELESS_WITNESS_CEILING_BYTES),
        WitnessMargin::Within(2_707)
    );
}

#[test]
fn reference_fee_table() {
    let a = account(&TxDescriptor::reference()).unwrap();
    let t = fee_table(&a, &ILLUSTRATIVE_FEE_RATES).unwrap();
    let fees: Vec<u64> = t.iter().map(|f| f.fee_sats).collect();
    assert_eq!(fees, vec![870, 4_350, 8_700, 21_750, 43_500, 87_000]);
    assert!(t.iter().all(|f| f.fee_per_input_sats == f.fee_sats && f.virtual_size == 870));
}

#[test]
fn formulas_hold_across_shapes() {
    for ss in [0u64, 1, 107, 252, 253] {
        for items in [vec![], vec![0], vec![72, 33], vec![3_065], vec![252, 253, 65_536]] {
            for outs in [vec![22u64], vec![42, 34, 0]] {
                let a = account(&one_in(ss, items.clone(), &outs)).unwrap();
                assert_eq!(a.weight, 3 * a.stripped_size + a.total_size);
                assert_eq!(a.virtual_size, a.weight.div_ceil(4));
                assert_eq!(a.total_size - a.stripped_size, if a.has_witness { 2 + a.witness_size } else { 0 });
            }
        }
    }
}

#[test]
fn single_input_spec_identities() {
    // SPECIFICATION.md §7: tx = s + 3,071 and WU = 4s + 3,071 for one C2 input.
    for out_len in [0u64, 22, 34, 42, 252, 253, 10_000] {
        let a = account(&one_in(0, vec![3_065], &[out_len])).unwrap();
        assert_eq!(a.total_size, a.stripped_size + 3_071);
        assert_eq!(a.weight, 4 * a.stripped_size + 3_071);
    }
}

#[test]
fn compact_size_boundaries() {
    let cases = [
        (0u64, 1u64),
        (0xfc, 1),
        (0xfd, 3),
        (0xffff, 3),
        (0x1_0000, 5),
        (0xffff_ffff, 5),
        (0x1_0000_0000, 9),
        (u64::MAX, 9),
    ];
    for (n, l) in cases {
        assert_eq!(compact_size_len(n), l, "n = {n}");
    }
    assert_eq!(serialized_witness_len(&[252]).unwrap(), 1 + 1 + 252);
    assert_eq!(serialized_witness_len(&[253]).unwrap(), 1 + 3 + 253);
    assert_eq!(serialized_witness_len(&[]).unwrap(), 1);
}

#[test]
fn virtual_size_rounding() {
    assert_eq!(virtual_size_from_weight(0), 0);
    assert_eq!(virtual_size_from_weight(3_476), 869);
    assert_eq!(virtual_size_from_weight(3_477), 870);
    assert_eq!(virtual_size_from_weight(3_479), 870);
    assert_eq!(virtual_size_from_weight(3_480), 870);
    assert_eq!(virtual_size_from_weight(3_481), 871);
    assert_eq!(virtual_size_from_weight(u64::MAX), u64::MAX / 4 + 1);
}

#[test]
fn non_witness_transaction() {
    let a = account(&one_in(107, vec![], &[25])).unwrap();
    assert!(!a.has_witness);
    assert_eq!(a.witness_size, 0);
    assert_eq!(a.total_size, a.stripped_size);
    assert_eq!(a.weight, 4 * a.stripped_size);
}

#[test]
fn mixed_inputs_count_empty_witness() {
    let mut tx = TxDescriptor::reference();
    tx.inputs.push(InputDescriptor {
        script_sig_len: 0,
        witness_item_lens: vec![],
    });
    let a = account(&tx).unwrap();
    assert_eq!(a.witness_size, 3_069 + 1);
    assert_eq!(a.stripped_size, 102 + 41);
    assert_eq!(a.input_count, 2);
    let f = estimate_fee(&a, 3).unwrap();
    assert_eq!(f.fee_per_input_sats, f.fee_sats.div_ceil(2));
}

#[test]
fn witness_ceiling_boundaries() {
    assert_eq!(witness_margin(5_776, STATELESS_WITNESS_CEILING_BYTES), WitnessMargin::Within(0));
    assert_eq!(witness_margin(5_777, STATELESS_WITNESS_CEILING_BYTES), WitnessMargin::Exceeds(1));
    assert_eq!(witness_margin(0, STATELESS_WITNESS_CEILING_BYTES), WitnessMargin::Within(5_776));
}

#[test]
fn structured_errors() {
    let no_in = TxDescriptor {
        inputs: vec![],
        outputs: vec![OutputDescriptor { script_pubkey_len: 42 }],
    };
    assert_eq!(account(&no_in), Err(AccountingError::NoInputs));
    let no_out = TxDescriptor {
        inputs: vec![InputDescriptor::default()],
        outputs: vec![],
    };
    assert_eq!(account(&no_out), Err(AccountingError::NoOutputs));
}

#[test]
fn checked_overflow() {
    assert!(matches!(
        account(&one_in(u64::MAX, vec![], &[42])),
        Err(AccountingError::Overflow(_))
    ));
    assert!(matches!(
        account(&one_in(0, vec![u64::MAX], &[42])),
        Err(AccountingError::Overflow(_))
    ));
    assert!(matches!(
        account(&one_in(0, vec![u64::MAX / 2, u64::MAX / 2], &[42])),
        Err(AccountingError::Overflow(_))
    ));
    assert!(matches!(
        account(&one_in(0, vec![], &[u64::MAX - 8])),
        Err(AccountingError::Overflow(_))
    ));
    assert!(matches!(weight_from_sizes(u64::MAX / 3 + 1, 0), Err(AccountingError::Overflow(_))));
    let a = account(&TxDescriptor::reference()).unwrap();
    assert!(matches!(estimate_fee(&a, u64::MAX), Err(AccountingError::Overflow(_))));
    assert_eq!(AccountingError::Overflow("fee").to_string(), "arithmetic overflow in fee");
}

#[test]
fn large_but_valid_lengths() {
    let a = account(&one_in(0, vec![1 << 40], &[42])).unwrap();
    assert_eq!(a.witness_size, 1 + 9 + (1 << 40));
}

#[test]
fn deterministic() {
    let x = account(&TxDescriptor::reference()).unwrap();
    for _ in 0..3 {
        assert_eq!(account(&TxDescriptor::reference()).unwrap(), x);
    }
}
