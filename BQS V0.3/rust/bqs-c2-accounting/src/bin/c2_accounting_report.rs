//! Prints the deterministic reference accounting and illustrative fee table as JSON.
use bqs_c2_accounting::{
    ILLUSTRATIVE_FEE_RATES, STATELESS_WITNESS_CEILING_BYTES, TxDescriptor, WitnessMargin, account, fee_table, serialized_witness_len,
    witness_margin,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let tx = TxDescriptor::reference();
    let a = account(&tx)?;
    let w = serialized_witness_len(&tx.inputs[0].witness_item_lens)?;
    let margin = match witness_margin(w, STATELESS_WITNESS_CEILING_BYTES) {
        WitnessMargin::Within(m) => format!("{{\"within\":{m}}}"),
        WitnessMargin::Exceeds(m) => format!("{{\"exceeds\":{m}}}"),
    };
    let fees: Vec<String> = fee_table(&a, &ILLUSTRATIVE_FEE_RATES)?
        .iter()
        .map(|f| {
            format!(
                "{{\"rate_sat_per_vb\":{},\"vsize\":{},\"estimated_fee_sats\":{},\"per_input_sats\":{}}}",
                f.fee_rate_sat_per_vb, f.virtual_size, f.fee_sats, f.fee_per_input_sats
            )
        })
        .collect();
    println!(
        "{{\"kind\":\"ESTIMATE (not observed network fees)\",\"shape\":\"C2-EXP-1 reference: 1 input (scriptSig 0, 1 witness item 3065), 1 output (script 42)\",\"witness_item\":{},\"serialized_witness\":{w},\"stripped\":{},\"total\":{},\"weight\":{},\"vsize\":{},\"ceiling\":{},\"margin\":{margin},\"fees\":[{}]}}",
        tx.inputs[0].witness_item_lens[0],
        a.stripped_size,
        a.total_size,
        a.weight,
        a.virtual_size,
        STATELESS_WITNESS_CEILING_BYTES,
        fees.join(",")
    );
    Ok(())
}
