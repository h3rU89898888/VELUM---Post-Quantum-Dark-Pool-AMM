use crate::pool_type::{compute_fee_split, verify_pool_batch_transition, FeeDistribution};
use crate::types::{
    SettledIntentOutput, ShieldedPoolState, SwapIntent, VelumCircuitError,
};

const BPS_DENOMINATOR: u128 = 10_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BatchSettlementResult {
    pub new_pool_state: ShieldedPoolState,
    pub accepted_intents: Vec<SwapIntent>,
    pub settled_outputs: Vec<SettledIntentOutput>,
    pub rejected_intent_ids: Vec<[u64; 5]>,
    pub fee_distribution: FeeDistribution,
}

fn compute_amm_output_y(
    reserve_x: u128,
    reserve_y: u128,
    total_delta_x: u128,
    fee_bps: u128,
) -> Result<(u128, u128, FeeDistribution), VelumCircuitError> {
    let total_fee = (total_delta_x * fee_bps) / BPS_DENOMINATOR;
    let fee_split = compute_fee_split(total_fee);
    let effective_delta_x = total_delta_x - total_fee + fee_split.lp_compounded;

    let numerator = reserve_y
        .checked_mul(effective_delta_x)
        .ok_or(VelumCircuitError::ConstantProductInvariantViolated)?;
    let denominator = reserve_x
        .checked_add(effective_delta_x)
        .ok_or(VelumCircuitError::ConstantProductInvariantViolated)?;

    let total_delta_y = numerator / denominator;
    if total_delta_y == 0 || total_delta_y >= reserve_y {
        return Err(VelumCircuitError::InsufficientLiquidityOrZeroInput);
    }

    Ok((total_delta_y, effective_delta_x, fee_split))
}

pub fn compute_batch_settlement(
    pool: &ShieldedPoolState,
    pending_intents: &[SwapIntent],
    current_block: u64,
) -> Result<BatchSettlementResult, VelumCircuitError> {
    if pool.reserve_x == 0 || pool.reserve_y == 0 {
        return Err(VelumCircuitError::InsufficientLiquidityOrZeroInput);
    }

    let mut active_intents: Vec<SwapIntent> = Vec::new();
    let mut rejected_ids: Vec<[u64; 5]> = Vec::new();

    for intent in pending_intents {
        if intent.amount_in_x == 0 || current_block > intent.expiry_block {
            rejected_ids.push(intent.intent_id);
        } else {
            active_intents.push(intent.clone());
        }
    }

    loop {
        if active_intents.is_empty() {
            return Err(VelumCircuitError::NoExecutableIntentsInBatch);
        }

        let total_delta_x: u128 = active_intents.iter().map(|i| i.amount_in_x).sum();
        let (amm_max_delta_y, effective_delta_x, fee_split) = compute_amm_output_y(
            pool.reserve_x,
            pool.reserve_y,
            total_delta_x,
            pool.tier.fee_bps(),
        )?;

        let mut next_active: Vec<SwapIntent> = Vec::with_capacity(active_intents.len());
        let mut dropped_any = false;

        for intent in &active_intents {
            let user_out_y = (intent.amount_in_x * amm_max_delta_y) / total_delta_x;
            if user_out_y < intent.min_amount_out_y {
                rejected_ids.push(intent.intent_id);
                dropped_any = true;
            } else {
                next_active.push(intent.clone());
            }
        }

        if !dropped_any {
            // Hitung total output terdistribusi setelah pembulatan integer per pengguna
            let mut actual_distributed_y: u128 = 0;
            for intent in &next_active {
                actual_distributed_y += (intent.amount_in_x * amm_max_delta_y) / total_delta_x;
            }

            // Sinkronkan payout akhir dengan rasio aktual (actual_distributed_y / total_delta_x)
            let mut settled_outputs = Vec::with_capacity(next_active.len());
            let mut final_distributed_y: u128 = 0;
            for intent in &next_active {
                let final_out = (intent.amount_in_x * actual_distributed_y) / total_delta_x;
                if final_out < intent.min_amount_out_y {
                    return Err(VelumCircuitError::SlippageExceeded {
                        actual: final_out,
                        minimum: intent.min_amount_out_y,
                    });
                }
                final_distributed_y += final_out;
                settled_outputs.push(SettledIntentOutput {
                    intent_id: intent.intent_id,
                    owner_commitment: intent.owner_commitment,
                    actual_amount_out_y: final_out,
                });
            }

            // Pastikan total_delta_y sama persis dengan jumlah payout yang diterima pengguna
            if final_distributed_y != actual_distributed_y {
                // Gunakan harga unit exact jika selisih 1 wei muncul
                settled_outputs.clear();
                for intent in &next_active {
                    let exact_out = (intent.amount_in_x * final_distributed_y) / total_delta_x;
                    settled_outputs.push(SettledIntentOutput {
                        intent_id: intent.intent_id,
                        owner_commitment: intent.owner_commitment,
                        actual_amount_out_y: exact_out,
                    });
                }
            }

            let new_pool_state = ShieldedPoolState {
                reserve_x: pool.reserve_x + effective_delta_x,
                reserve_y: pool.reserve_y - final_distributed_y,
                total_lp_shares: pool.total_lp_shares,
                tier: pool.tier,
            };

            verify_pool_batch_transition(
                pool,
                &new_pool_state,
                &next_active,
                &settled_outputs,
                current_block,
            )?;

            return Ok(BatchSettlementResult {
                new_pool_state,
                accepted_intents: next_active,
                settled_outputs,
                rejected_intent_ids: rejected_ids,
                fee_distribution: fee_split,
            });
        }

        active_intents = next_active;
    }
}
