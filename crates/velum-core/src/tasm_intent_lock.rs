use crate::types::{SettledIntentOutput, SwapIntent, VelumCircuitError};

/// Triton VM prime field modulus: p = 2^64 - 2^32 + 1 (Goldilocks field)
pub const TRITON_PRIME_MODULUS: u64 = 0xFFFF_FFFF_0000_0001;

/// Represents a Triton VM `BFieldElement` within the Goldilocks prime field
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BFieldElement(pub u64);

impl BFieldElement {
    pub fn new(value: u64) -> Self {
        Self(value % TRITON_PRIME_MODULUS)
    }

    pub fn value(&self) -> u64 {
        self.0
    }
}

/// Standard `tasm-lib` 4-limb `u128` encoding on the Triton VM stack:
/// `[limb_0 (LSB), limb_1, limb_2, limb_3 (MSB)]`, each holding a 32-bit chunk.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TasmU128Limbs(pub [BFieldElement; 4]);

impl TasmU128Limbs {
    /// Encodes a native Rust `u128` into four 32-bit `BFieldElement` limbs
    pub fn from_u128(value: u128) -> Self {
        let l0 = (value & 0xFFFF_FFFF) as u64;
        let l1 = ((value >> 32) & 0xFFFF_FFFF) as u64;
        let l2 = ((value >> 64) & 0xFFFF_FFFF) as u64;
        let l3 = ((value >> 96) & 0xFFFF_FFFF) as u64;
        Self([
            BFieldElement::new(l0),
            BFieldElement::new(l1),
            BFieldElement::new(l2),
            BFieldElement::new(l3),
        ])
    }

    /// Reconstructs a native `u128` from four 32-bit `BFieldElement` limbs
    pub fn to_u128(&self) -> u128 {
        let l0 = (self.0[0].value() as u128) & 0xFFFF_FFFF;
        let l1 = ((self.0[1].value() as u128) & 0xFFFF_FFFF) << 32;
        let l2 = ((self.0[2].value() as u128) & 0xFFFF_FFFF) << 64;
        let l3 = ((self.0[3].value() as u128) & 0xFFFF_FFFF) << 96;
        l0 | l1 | l2 | l3
    }
}

/// Canonical Triton Assembly (TASM) program for the Velum Intent Lock Script.
/// Compatible with `triton-vm` and `tasm-lib` standard library calls.
pub const INTENT_LOCK_TASM_SOURCE: &str = r#"
// Velum Intent Lock Script (Triton Assembly / TASM)
// Public Inputs (Standard Input Tape):
//   [current_block, expiry_block, amount_in_x (4 limbs), min_amount_out_y (4 limbs),
//    actual_amount_out_y (4 limbs), batch_price_num (4 limbs), batch_price_den (4 limbs)]

main:
    // 1. Read current_block and expiry_block, assert current_block <= expiry_block
    read_io 2
    // Stack: [current_block, expiry_block]
    swap 1
    lt
    push 0
    eq
    assert

    // 2. Read amount_in_x (4 limbs) and min_amount_out_y (4 limbs)
    read_io 8

    // 3. Read actual_amount_out_y (4 limbs), batch_price_num (4 limbs), batch_price_den (4 limbs)
    read_io 12

    // 4. Enforce Uniform Clearing Price:
    //    expected_out = (amount_in_x * batch_price_num) / batch_price_den
    //    assert(actual_amount_out_y == expected_out)
    call tasm_arithmetic_u128_safe_mul
    call tasm_arithmetic_u128_div_mod
    pop 4 // discard remainder
    call tasm_arithmetic_u128_eq
    assert

    // 5. Enforce user slippage floor:
    //    assert(actual_amount_out_y >= min_amount_out_y)
    call tasm_arithmetic_u128_lt
    push 0
    eq
    assert

    halt
"#;

/// Public input tape passed into the Triton VM execution environment
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IntentLockTasmPublicInput {
    pub current_block: BFieldElement,
    pub expiry_block: BFieldElement,
    pub voucher_nullifier: [BFieldElement; 5],
    pub intent_id: [BFieldElement; 5],
    pub output_intent_id: [BFieldElement; 5],
    pub owner_commitment: [BFieldElement; 5],
    pub output_owner_commitment: [BFieldElement; 5],
    pub amount_in_x: TasmU128Limbs,
    pub min_amount_out_y: TasmU128Limbs,
    pub actual_amount_out_y: TasmU128Limbs,
    pub batch_price_num: TasmU128Limbs,
    pub batch_price_den: TasmU128Limbs,
}

impl IntentLockTasmPublicInput {
    /// Encodes Rust domain structs into Triton VM `BFieldElement` public inputs
    pub fn from_intent_and_output(
        intent: &SwapIntent,
        output: &SettledIntentOutput,
        current_block: u64,
        batch_price_num: u128,
        batch_price_den: u128,
    ) -> Self {
        let encode_digest = |d: [u64; 5]| [
            BFieldElement::new(d[0]),
            BFieldElement::new(d[1]),
            BFieldElement::new(d[2]),
            BFieldElement::new(d[3]),
            BFieldElement::new(d[4]),
        ];

        Self {
            current_block: BFieldElement::new(current_block),
            expiry_block: BFieldElement::new(intent.expiry_block),
            voucher_nullifier: encode_digest(intent.mtr_voucher_nullifier),
            intent_id: encode_digest(intent.intent_id),
            output_intent_id: encode_digest(output.intent_id),
            owner_commitment: encode_digest(intent.owner_commitment),
            output_owner_commitment: encode_digest(output.owner_commitment),
            amount_in_x: TasmU128Limbs::from_u128(intent.amount_in_x),
            min_amount_out_y: TasmU128Limbs::from_u128(intent.min_amount_out_y),
            actual_amount_out_y: TasmU128Limbs::from_u128(output.actual_amount_out_y),
            batch_price_num: TasmU128Limbs::from_u128(batch_price_num),
            batch_price_den: TasmU128Limbs::from_u128(batch_price_den),
        }
    }
}

/// Executes the TASM Intent Lock Script over `BFieldElement` limbs, mirroring Triton VM
/// instruction semantics and `assert` halts.
pub fn execute_tasm_intent_lock(
    input: &IntentLockTasmPublicInput,
) -> Result<(), VelumCircuitError> {
    // 1. Verify non-zero $MTR voucher nullifier digest
    if input.voucher_nullifier.iter().all(|b| b.value() == 0) {
        return Err(VelumCircuitError::InvalidVoucherProof);
    }

    // 2. Decode u128 limbs and verify non-zero input/denominator
    let amount_in = input.amount_in_x.to_u128();
    let min_out = input.min_amount_out_y.to_u128();
    let actual_out = input.actual_amount_out_y.to_u128();
    let price_num = input.batch_price_num.to_u128();
    let price_den = input.batch_price_den.to_u128();

    if amount_in == 0 || price_den == 0 {
        return Err(VelumCircuitError::InsufficientLiquidityOrZeroInput);
    }

    // 3. TASM `lt` + `assert`: current_block <= expiry_block
    if input.current_block.value() > input.expiry_block.value() {
        return Err(VelumCircuitError::IntentExpired {
            current_block: input.current_block.value(),
            expiry_block: input.expiry_block.value(),
        });
    }

    // 4. Verify UTXO commitment & intent ID binding
    if input.intent_id != input.output_intent_id
        || input.owner_commitment != input.output_owner_commitment
    {
        return Err(VelumCircuitError::BatchMismatch);
    }

    // 5. TASM `u128::safe_mul` + `u128::div_mod` + `u128::eq`: Uniform Clearing Price
    let expected_out = amount_in
        .checked_mul(price_num)
        .ok_or(VelumCircuitError::InsufficientLiquidityOrZeroInput)?
        / price_den;

    if actual_out != expected_out {
        return Err(VelumCircuitError::NonUniformClearingPrice);
    }

    // 6. TASM `u128::lt` + `assert`: Slippage floor check
    if actual_out < min_out {
        return Err(VelumCircuitError::SlippageExceeded {
            actual: actual_out,
            minimum: min_out,
        });
    }

    Ok(())
}
