//! Deterministic transaction size, weight and fee accounting over synthetic public
//! size descriptors (BQS C2-EXP-1, experimental).
//!
//! No transaction bytes, keys, signatures or scripts are constructed. A descriptor
//! holds lengths only. Fees are estimates (`virtual_size × fee_rate`), never observed
//! network fees. Witness item lengths are complete stack items, not signature sizes.
#![forbid(unsafe_code)]

use std::fmt;

/// nVersion field.
pub const VERSION_BYTES: u64 = 4;
/// nLockTime field.
pub const LOCKTIME_BYTES: u64 = 4;
/// Previous outpoint (32-byte txid and 4-byte index).
pub const OUTPOINT_BYTES: u64 = 36;
/// nSequence field.
pub const SEQUENCE_BYTES: u64 = 4;
/// Output value field.
pub const VALUE_BYTES: u64 = 8;
/// Segregated-witness marker and flag bytes.
pub const MARKER_FLAG_BYTES: u64 = 2;
/// Weight units per non-witness byte.
pub const WITNESS_SCALE_FACTOR: u64 = 4;
/// C2-EXP-1 single witness stack item.
pub const REFERENCE_WITNESS_ITEM_BYTES: u64 = 3_065;
/// Reference output script: `OP_3 PUSH40 <program>`.
pub const REFERENCE_OUTPUT_SCRIPT_BYTES: u64 = 42;
/// Research objective: maximum stateless serialized witness.
pub const STATELESS_WITNESS_CEILING_BYTES: u64 = 5_776;
/// Illustrative fee rates in sat/vB (not market observations).
pub const ILLUSTRATIVE_FEE_RATES: [u64; 6] = [1, 5, 10, 25, 50, 100];

/// Structured accounting errors.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccountingError {
    /// A transaction descriptor needs at least one input.
    NoInputs,
    /// A transaction descriptor needs at least one output.
    NoOutputs,
    /// Checked arithmetic overflowed in the named quantity.
    Overflow(&'static str),
}

impl fmt::Display for AccountingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoInputs => f.write_str("descriptor has no inputs"),
            Self::NoOutputs => f.write_str("descriptor has no outputs"),
            Self::Overflow(what) => write!(f, "arithmetic overflow in {what}"),
        }
    }
}

impl std::error::Error for AccountingError {}

/// Result alias.
pub type Result<T> = std::result::Result<T, AccountingError>;

fn add(a: u64, b: u64, what: &'static str) -> Result<u64> {
    a.checked_add(b).ok_or(AccountingError::Overflow(what))
}

fn mul(a: u64, b: u64, what: &'static str) -> Result<u64> {
    a.checked_mul(b).ok_or(AccountingError::Overflow(what))
}

/// Length in bytes of the CompactSize encoding of `n`.
pub const fn compact_size_len(n: u64) -> u64 {
    match n {
        0..=0xfc => 1,
        0xfd..=0xffff => 3,
        0x1_0000..=0xffff_ffff => 5,
        _ => 9,
    }
}

fn len_u64(n: usize, what: &'static str) -> Result<u64> {
    u64::try_from(n).map_err(|_| AccountingError::Overflow(what))
}

/// Length-prefixed field: CompactSize(len) + len.
pub fn prefixed_len(len: u64, what: &'static str) -> Result<u64> {
    add(compact_size_len(len), len, what)
}

/// Input size descriptor.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct InputDescriptor {
    /// scriptSig length in bytes.
    pub script_sig_len: u64,
    /// Complete witness stack item lengths (empty: no witness for this input).
    pub witness_item_lens: Vec<u64>,
}

/// Output size descriptor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OutputDescriptor {
    /// scriptPubKey length in bytes.
    pub script_pubkey_len: u64,
}

/// Transaction size descriptor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TxDescriptor {
    /// Inputs in order.
    pub inputs: Vec<InputDescriptor>,
    /// Outputs in order.
    pub outputs: Vec<OutputDescriptor>,
}

impl TxDescriptor {
    /// The C2-EXP-1 reference shape: one input with an empty scriptSig and one
    /// 3,065-byte witness item, and one output with a 42-byte script.
    pub fn reference() -> Self {
        Self {
            inputs: vec![InputDescriptor {
                script_sig_len: 0,
                witness_item_lens: vec![REFERENCE_WITNESS_ITEM_BYTES],
            }],
            outputs: vec![OutputDescriptor {
                script_pubkey_len: REFERENCE_OUTPUT_SCRIPT_BYTES,
            }],
        }
    }
}

/// Size and weight accounting of one descriptor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Accounting {
    /// Number of inputs.
    pub input_count: u64,
    /// Serialization without marker, flag and witness data.
    pub stripped_size: u64,
    /// Whether any input carries witness items (marker and flag present).
    pub has_witness: bool,
    /// Serialized witness data of all inputs (excluding marker and flag).
    pub witness_size: u64,
    /// Full serialization.
    pub total_size: u64,
    /// `3 × stripped_size + total_size`.
    pub weight: u64,
    /// `ceil(weight / 4)`.
    pub virtual_size: u64,
}

/// Serialized witness of one input: CompactSize(count) + Σ(CompactSize(len) + len).
pub fn serialized_witness_len(items: &[u64]) -> Result<u64> {
    let mut size = compact_size_len(len_u64(items.len(), "witness item count")?);
    for &item in items {
        size = add(size, prefixed_len(item, "witness item")?, "serialized witness")?;
    }
    Ok(size)
}

/// Weight = 3 × stripped + total.
pub fn weight_from_sizes(stripped_size: u64, total_size: u64) -> Result<u64> {
    add(mul(stripped_size, WITNESS_SCALE_FACTOR - 1, "weight")?, total_size, "weight")
}

/// Virtual size = ceil(weight / 4).
pub const fn virtual_size_from_weight(weight: u64) -> u64 {
    weight.div_ceil(WITNESS_SCALE_FACTOR)
}

/// Account a descriptor with checked arithmetic.
pub fn account(tx: &TxDescriptor) -> Result<Accounting> {
    if tx.inputs.is_empty() {
        return Err(AccountingError::NoInputs);
    }
    if tx.outputs.is_empty() {
        return Err(AccountingError::NoOutputs);
    }
    let input_count = len_u64(tx.inputs.len(), "input count")?;
    let output_count = len_u64(tx.outputs.len(), "output count")?;
    let mut stripped = add(VERSION_BYTES, compact_size_len(input_count), "stripped size")?;
    for input in &tx.inputs {
        let one = add(
            OUTPOINT_BYTES + SEQUENCE_BYTES,
            prefixed_len(input.script_sig_len, "scriptSig")?,
            "input",
        )?;
        stripped = add(stripped, one, "stripped size")?;
    }
    stripped = add(stripped, compact_size_len(output_count), "stripped size")?;
    for output in &tx.outputs {
        let one = add(VALUE_BYTES, prefixed_len(output.script_pubkey_len, "scriptPubKey")?, "output")?;
        stripped = add(stripped, one, "stripped size")?;
    }
    stripped = add(stripped, LOCKTIME_BYTES, "stripped size")?;
    let has_witness = tx.inputs.iter().any(|i| !i.witness_item_lens.is_empty());
    let mut witness_size = 0;
    if has_witness {
        for input in &tx.inputs {
            witness_size = add(witness_size, serialized_witness_len(&input.witness_item_lens)?, "witness size")?;
        }
    }
    let total_size = if has_witness {
        add(stripped, add(MARKER_FLAG_BYTES, witness_size, "witness size")?, "total size")?
    } else {
        stripped
    };
    let weight = weight_from_sizes(stripped, total_size)?;
    Ok(Accounting {
        input_count,
        stripped_size: stripped,
        has_witness,
        witness_size,
        total_size,
        weight,
        virtual_size: virtual_size_from_weight(weight),
    })
}

/// Position of a serialized witness relative to a ceiling.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WitnessMargin {
    /// Bytes remaining below or at the ceiling.
    Within(u64),
    /// Bytes above the ceiling.
    Exceeds(u64),
}

/// Compare a serialized witness size with a ceiling.
pub const fn witness_margin(serialized_witness: u64, ceiling: u64) -> WitnessMargin {
    if serialized_witness <= ceiling {
        WitnessMargin::Within(ceiling - serialized_witness)
    } else {
        WitnessMargin::Exceeds(serialized_witness - ceiling)
    }
}

/// An estimated fee. Not an observed network fee.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FeeEstimate {
    /// Illustrative rate in sat/vB.
    pub fee_rate_sat_per_vb: u64,
    /// Virtual size used.
    pub virtual_size: u64,
    /// `virtual_size × fee_rate`.
    pub fee_sats: u64,
    /// Normalized per input: `ceil(fee_sats / input_count)`.
    pub fee_per_input_sats: u64,
}

/// Estimate a fee at one rate.
pub fn estimate_fee(acc: &Accounting, fee_rate_sat_per_vb: u64) -> Result<FeeEstimate> {
    if acc.input_count == 0 {
        return Err(AccountingError::NoInputs);
    }
    let fee_sats = mul(acc.virtual_size, fee_rate_sat_per_vb, "fee")?;
    Ok(FeeEstimate {
        fee_rate_sat_per_vb,
        virtual_size: acc.virtual_size,
        fee_sats,
        fee_per_input_sats: fee_sats.div_ceil(acc.input_count),
    })
}

/// Estimate fees at several rates, in the given order.
pub fn fee_table(acc: &Accounting, rates: &[u64]) -> Result<Vec<FeeEstimate>> {
    rates.iter().map(|&r| estimate_fee(acc, r)).collect()
}
