use crate::intent_lock::verify_intent_lock;
use crate::types::{
    SettledIntentOutput, ShieldedPoolState, SwapIntent, VelumCircuitError,
};

const BPS_DENOMINATOR: u128 = 10_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FeeDistribution {
    pub lp_compounded: u128,
    pub solver_and_forger_reward: u128,
    pub protocol_treasury: u128,
}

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

    if new_state.reserve_x != expected_new_x || new_state.reserve_y != expected_new_y {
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
