use crate::intent_lock::verify_intent_lock;
use crate::types::{
    LiquidityIntent, SettledIntentOutput, ShieldedPoolState, SwapIntent, VelumCircuitError,
};

const BPS_DENOMINATOR: u128 = 10_000;
/// Minimum liquidity locked permanently on genesis deposit to prevent LP share inflation attacks
pub const MINIMUM_LIQUIDITY: u128 = 1_000;

/// Swap fee breakdown (70% compounded to LPs, 20% Solver/Forger reward, 10% Protocol Treasury)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FeeDistribution {
    pub lp_compounded: u128,
    pub solver_and_forger_reward: u128,
    pub protocol_treasury: u128,
}

/// Computes the fee distribution according to the Velum White Paper specification
pub fn compute_fee_split(total_fee: u128) -> FeeDistribution {
    let lp_compounded = (total_fee * 70) / 100;
    let solver_and_forger_reward = (total_fee * 20) / 100;
    let protocol_treasury = total_fee - lp_compounded - solver_and_forger_reward;

    FeeDistribution {
        lp_compounded,
        solver_and_forger_reward,
        protocol_treasury,
    }
}

/// Deterministic integer square root (Newton's method) for Triton VM circuit compatibility
pub fn integer_sqrt(value: u128) -> u128 {
    if value == 0 {
        return 0;
    }
    let mut z = (value + 1) / 2;
    let mut y = value;
    while z < y {
        y = z;
        z = (value / z + z) / 2;
    }
    y
}

/// Simulates the Velum Pool Type Script on Triton VM (TASM) for batch swap transitions.
pub fn verify_pool_batch_transition(
    old_state: &ShieldedPoolState,
    new_state: &ShieldedPoolState,
    intents: &[SwapIntent],
    outputs: &[SettledIntentOutput],
    current_block: u64,
) -> Result<FeeDistribution, VelumCircuitError> {
    if intents.is_empty() || intents.len() != outputs.len() {
        return Err(VelumCircuitError::BatchMismatch);
    }

    if old_state.reserve_x == 0 || old_state.reserve_y == 0 {
        return Err(VelumCircuitError::InsufficientLiquidityOrZeroInput);
    }

    let total_delta_x: u128 = intents.iter().map(|i| i.amount_in_x).sum();
    let total_delta_y: u128 = outputs.iter().map(|o| o.actual_amount_out_y).sum();

    if total_delta_x == 0 || total_delta_y >= old_state.reserve_y {
        return Err(VelumCircuitError::InsufficientLiquidityOrZeroInput);
    }

    let fee_bps = old_state.tier.fee_bps();
    let total_fee = (total_delta_x * fee_bps) / BPS_DENOMINATOR;
    let fee_split = compute_fee_split(total_fee);

    let effective_delta_x = total_delta_x - total_fee + fee_split.lp_compounded;

    let k_old = old_state
        .reserve_x
        .checked_mul(old_state.reserve_y)
        .ok_or(VelumCircuitError::ConstantProductInvariantViolated)?;

    let expected_new_x = old_state.reserve_x + effective_delta_x;
    let expected_new_y = old_state.reserve_y - total_delta_y;

    let k_new = expected_new_x
        .checked_mul(expected_new_y)
        .ok_or(VelumCircuitError::ConstantProductInvariantViolated)?;

    if k_new < k_old {
        return Err(VelumCircuitError::ConstantProductInvariantViolated);
    }

    if new_state.reserve_x != expected_new_x
        || new_state.reserve_y != expected_new_y
        || new_state.total_lp_shares != old_state.total_lp_shares
    {
        return Err(VelumCircuitError::ConstantProductInvariantViolated);
    }

    for (intent, output) in intents.iter().zip(outputs.iter()) {
        verify_intent_lock(
            intent,
            output,
            current_block,
            total_delta_y,
            total_delta_x,
        )?;
    }

    Ok(fee_split)
}

/// Verifies shielded liquidity addition (Add Liquidity) and LP share minting
pub fn verify_add_liquidity(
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

    let (expected_minted_user_shares, expected_total_shares) = if old_state.total_lp_shares == 0 {
        // Genesis pool initialization: sqrt(x * y) - MINIMUM_LIQUIDITY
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
        // Subsequent deposits must preserve the pool ratio: amount_x * Y == amount_y * X
        let lhs = deposit
            .amount_x
            .checked_mul(old_state.reserve_y)
            .ok_or(VelumCircuitError::UnbalancedLiquidityRatio)?;
        let rhs = deposit
            .amount_y
            .checked_mul(old_state.reserve_x)
            .ok_or(VelumCircuitError::UnbalancedLiquidityRatio)?;

        if lhs != rhs {
            return Err(VelumCircuitError::UnbalancedLiquidityRatio);
        }

        let minted = (deposit.amount_x * old_state.total_lp_shares) / old_state.reserve_x;
        if minted == 0 {
            return Err(VelumCircuitError::InvalidLpShareAmount);
        }
        (minted, old_state.total_lp_shares + minted)
    };

    if deposit.lp_shares != expected_minted_user_shares {
        return Err(VelumCircuitError::InvalidLpShareAmount);
    }

    if new_state.reserve_x != old_state.reserve_x + deposit.amount_x
        || new_state.reserve_y != old_state.reserve_y + deposit.amount_y
        || new_state.total_lp_shares != expected_total_shares
    {
        return Err(VelumCircuitError::ConstantProductInvariantViolated);
    }

    Ok(expected_minted_user_shares)
}

/// Verifies shielded liquidity withdrawal (Remove Liquidity) and LP share burning
pub fn verify_remove_liquidity(
    old_state: &ShieldedPoolState,
    new_state: &ShieldedPoolState,
    withdraw: &LiquidityIntent,
    current_block: u64,
) -> Result<(u128, u128), VelumCircuitError> {
    if current_block > withdraw.expiry_block {
        return Err(VelumCircuitError::IntentExpired {
            current_block,
            expiry_block: withdraw.expiry_block,
        });
    }

    if withdraw.lp_shares == 0
        || old_state.total_lp_shares == 0
        || withdraw.lp_shares >= old_state.total_lp_shares
    {
        return Err(VelumCircuitError::InvalidLpShareAmount);
    }

    // Compute proportional share of X and Y reserves owed to the LP
    let expected_out_x = (withdraw.lp_shares * old_state.reserve_x) / old_state.total_lp_shares;
    let expected_out_y = (withdraw.lp_shares * old_state.reserve_y) / old_state.total_lp_shares;

    if expected_out_x == 0 || expected_out_y == 0 {
        return Err(VelumCircuitError::InsufficientLiquidityOrZeroInput);
    }

    if withdraw.amount_x != expected_out_x || withdraw.amount_y != expected_out_y {
        return Err(VelumCircuitError::UnbalancedLiquidityRatio);
    }

    if new_state.reserve_x != old_state.reserve_x - expected_out_x
        || new_state.reserve_y != old_state.reserve_y - expected_out_y
        || new_state.total_lp_shares != old_state.total_lp_shares - withdraw.lp_shares
    {
        return Err(VelumCircuitError::ConstantProductInvariantViolated);
    }

    Ok((expected_out_x, expected_out_y))
}
