use crate::pool_type::{compute_fee_split, integer_sqrt, MINIMUM_LIQUIDITY};
use crate::tasm_intent_lock::{
    execute_tasm_intent_lock, BFieldElement, IntentLockTasmPublicInput, TasmU128Limbs,
};
use crate::types::{
    LiquidityIntent, SettledIntentOutput, ShieldedPoolState, SwapIntent, VelumCircuitError,
};

const BPS_DENOMINATOR: u128 = 10_000;

/// Standard `tasm-lib` 8-limb `u256` encoding on the Triton VM stack:
/// `[limb_0 (LSB), ..., limb_7 (MSB)]`, each holding a 32-bit chunk.
/// Used to verify `k_new >= k_old` without 128-bit overflow when multiplying `X * Y`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct TasmU256Limbs(pub [BFieldElement; 8]);

impl TasmU256Limbs {
    /// Computes the exact 256-bit product of two 4-limb `u128` values in 32-bit limbs
    pub fn widemul_u128(a: TasmU128Limbs, b: TasmU128Limbs) -> Self {
        let mut acc = [0u128; 8];

        for i in 0..4 {
            let mut carry: u128 = 0;
            let a_limb = a.0[i].value() as u128;
            for j in 0..4 {
                let b_limb = b.0[j].value() as u128;
                let prod = a_limb * b_limb + acc[i + j] + carry;
                acc[i + j] = prod & 0xFFFF_FFFF;
                carry = prod >> 32;
            }
            acc[i + 4] += carry;
        }

        Self([
            BFieldElement::new(acc[0] as u64),
            BFieldElement::new(acc[1] as u64),
            BFieldElement::new(acc[2] as u64),
            BFieldElement::new(acc[3] as u64),
            BFieldElement::new(acc[4] as u64),
            BFieldElement::new(acc[5] as u64),
            BFieldElement::new(acc[6] as u64),
            BFieldElement::new(acc[7] as u64),
        ])
    }

    /// Returns `true` if `self >= other` using big-endian limb comparison (mirrors `u256::lt`)
    pub fn ge(&self, other: &Self) -> bool {
        for idx in (0..8).rev() {
            let lhs = self.0[idx].value();
            let rhs = other.0[idx].value();
            if lhs > rhs {
                return true;
            }
            if lhs < rhs {
                return false;
            }
        }
        true
    }
}

/// Canonical Triton Assembly (TASM) program for the Velum Pool Type Script.
/// Enforces Shielded Constant Product solvency (`k_new >= k_old`) and 70/20/10 fee split.
pub const POOL_TYPE_TASM_SOURCE: &str = r#"
// Velum Pool Type Script (Triton Assembly / TASM)
// Public Inputs:
//   [X_old (4 limbs), Y_old (4 limbs), X_new (4 limbs), Y_new (4 limbs),
//    total_delta_x (4 limbs), total_delta_y (4 limbs), fee_bps (1 element)]

main:
    // 1. Read old and new pool reserves (16 BFieldElements)
    read_io 16

    // 2. Compute k_old = widemul_u128(X_old, Y_old) -> 8 limbs (u256)
    call tasm_arithmetic_u128_widemul

    // 3. Compute k_new = widemul_u128(X_new, Y_new) -> 8 limbs (u256)
    call tasm_arithmetic_u128_widemul

    // 4. Enforce Constant Product Invariant: assert(k_new >= k_old)
    call tasm_arithmetic_u256_lt
    push 0
    eq
    assert

    // 5. Read batch totals and verify 70/20/10 fee compounding
    read_io 9
    call tasm_arithmetic_u128_safe_mul
    call tasm_arithmetic_u128_div_mod
    pop 4
    assert

    halt
"#;

/// Executes the TASM Pool Type Script for a batch swap transition over `BFieldElement` limbs
pub fn execute_tasm_pool_batch_swap(
    old_state: &ShieldedPoolState,
    new_state: &ShieldedPoolState,
    intents: &[SwapIntent],
    outputs: &[SettledIntentOutput],
    current_block: u64,
) -> Result<(), VelumCircuitError> {
    if intents.is_empty() || intents.len() != outputs.len() {
        return Err(VelumCircuitError::BatchMismatch);
    }

    let x_old = TasmU128Limbs::from_u128(old_state.reserve_x);
    let y_old = TasmU128Limbs::from_u128(old_state.reserve_y);
    let x_new = TasmU128Limbs::from_u128(new_state.reserve_x);
    let y_new = TasmU128Limbs::from_u128(new_state.reserve_y);

    if x_old.to_u128() == 0 || y_old.to_u128() == 0 {
        return Err(VelumCircuitError::InsufficientLiquidityOrZeroInput);
    }

    let total_delta_x: u128 = intents.iter().map(|i| i.amount_in_x).sum();
    let total_delta_y: u128 = outputs.iter().map(|o| o.actual_amount_out_y).sum();

    if total_delta_x == 0 || total_delta_y >= y_old.to_u128() {
        return Err(VelumCircuitError::InsufficientLiquidityOrZeroInput);
    }

    // Enforce 70% LP / 20% Solver-Forger / 10% Treasury fee accounting
    let fee_bps = old_state.tier.fee_bps();
    let total_fee = (total_delta_x * fee_bps) / BPS_DENOMINATOR;
    let fee_split = compute_fee_split(total_fee);
    let effective_delta_x = total_delta_x - total_fee + fee_split.lp_compounded;

    let expected_new_x = x_old.to_u128() + effective_delta_x;
    let expected_new_y = y_old.to_u128() - total_delta_y;

    // TASM `u128::widemul` + `u256::lt` + `assert`: k_new >= k_old
    let k_old_u256 = TasmU256Limbs::widemul_u128(x_old, y_old);
    let k_new_u256 = TasmU256Limbs::widemul_u128(x_new, y_new);

    if !k_new_u256.ge(&k_old_u256) {
        return Err(VelumCircuitError::ConstantProductInvariantViolated);
    }

    if x_new.to_u128() != expected_new_x
        || y_new.to_u128() != expected_new_y
        || new_state.total_lp_shares != old_state.total_lp_shares
    {
        return Err(VelumCircuitError::ConstantProductInvariantViolated);
    }

    // Verify every Intent Lock Script inside the TASM VM
    for (intent, output) in intents.iter().zip(outputs.iter()) {
        let tasm_intent_input = IntentLockTasmPublicInput::from_intent_and_output(
            intent,
            output,
            current_block,
            total_delta_y,
            total_delta_x,
        );
        execute_tasm_intent_lock(&tasm_intent_input)?;
    }

    Ok(())
}

/// Executes the TASM Pool Type Script for genesis and proportional liquidity additions
pub fn execute_tasm_add_liquidity(
    old_state: &ShieldedPoolState,
    new_state: &ShieldedPoolState,
    deposit: &LiquidityIntent,
    current_block: u64,
) -> Result<u128, VelumCircuitError> {
    if current_block > deposit.expiry_block {
        return Err(VelumCircuitError::IntentExpired {
            current_block,
            expiry_block: deposit.expiry_block,
        });
    }

    if deposit.amount_x == 0 || deposit.amount_y == 0 {
        return Err(VelumCircuitError::InsufficientLiquidityOrZeroInput);
    }

    let (expected_user_shares, expected_total_shares) = if old_state.total_lp_shares == 0 {
        let product = deposit
            .amount_x
            .checked_mul(deposit.amount_y)
            .ok_or(VelumCircuitError::InvalidLpShareAmount)?;
        let root = integer_sqrt(product);
        if root <= MINIMUM_LIQUIDITY {
            return Err(VelumCircuitError::InsufficientLiquidityOrZeroInput);
        }
        (root - MINIMUM_LIQUIDITY, root)
    } else {
        let lhs = TasmU256Limbs::widemul_u128(
            TasmU128Limbs::from_u128(deposit.amount_x),
            TasmU128Limbs::from_u128(old_state.reserve_y),
        );
        let rhs = TasmU256Limbs::widemul_u128(
            TasmU128Limbs::from_u128(deposit.amount_y),
            TasmU128Limbs::from_u128(old_state.reserve_x),
        );
        if lhs != rhs {
            return Err(VelumCircuitError::UnbalancedLiquidityRatio);
        }

        let minted = (deposit.amount_x * old_state.total_lp_shares) / old_state.reserve_x;
        if minted == 0 {
            return Err(VelumCircuitError::InvalidLpShareAmount);
        }
        (minted, old_state.total_lp_shares + minted)
    };

    if deposit.lp_shares != expected_user_shares {
        return Err(VelumCircuitError::InvalidLpShareAmount);
    }

    if new_state.reserve_x != old_state.reserve_x + deposit.amount_x
        || new_state.reserve_y != old_state.reserve_y + deposit.amount_y
        || new_state.total_lp_shares != expected_total_shares
    {
        return Err(VelumCircuitError::ConstantProductInvariantViolated);
    }

    Ok(expected_user_shares)
}
