use crate::types::{SettledIntentOutput, SwapIntent, VelumCircuitError};

pub fn verify_intent_lock(
    intent: &SwapIntent,
    output: &SettledIntentOutput,
    current_block: u64,
    batch_clearing_price_num: u128,
    batch_clearing_price_den: u128,
) -> Result<(), VelumCircuitError> {
    if intent.amount_in_x == 0 || batch_clearing_price_den == 0 {
        return Err(VelumCircuitError::InsufficientLiquidityOrZeroInput);
    }

    if current_block > intent.expiry_block {
        return Err(VelumCircuitError::IntentExpired {
            current_block,
            expiry_block: intent.expiry_block,
        });
    }

    if intent.intent_id != output.intent_id || intent.owner_commitment != output.owner_commitment {
        return Err(VelumCircuitError::BatchMismatch);
    }

    let expected_out = intent
        .amount_in_x
        .checked_mul(batch_clearing_price_num)
        .ok_or(VelumCircuitError::InsufficientLiquidityOrZeroInput)?
        / batch_clearing_price_den;

    if output.actual_amount_out_y != expected_out {
        return Err(VelumCircuitError::NonUniformClearingPrice);
    }

    if output.actual_amount_out_y < intent.min_amount_out_y {
        return Err(VelumCircuitError::SlippageExceeded {
            actual: output.actual_amount_out_y,
            minimum: intent.min_amount_out_y,
        });
    }

    Ok(())
}
