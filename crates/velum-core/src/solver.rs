use crate::pool_type::{compute_fee_split, verify_pool_batch_transition, FeeDistribution};
use crate::types::{
    SettledIntentOutput, ShieldedPoolState, SwapIntent, VelumCircuitError,
};

const BPS_DENOMINATOR: u128 = 10_000;

/// Hasil lengkap komputasi ZK-Solver untuk satu batch transaksi
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BatchSettlementResult {
    pub new_pool_state: ShieldedPoolState,
    pub accepted_intents: Vec<SwapIntent>,
    pub settled_outputs: Vec<SettledIntentOutput>,
    pub rejected_intent_ids: Vec<[u64; 5]>,
    pub fee_distribution: FeeDistribution,
}

/// Menghitung total output Y maksimum dari kolam AMM berdasarkan rumus Constant Product:
/// delta_y = floor((Y_old * delta_x_net) / (X_old + delta_x_net))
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

/// Mesin Pencocokan ZK-Solver (Off-Chain Batch Matcher) dengan Greedy Worst-Price Eviction.
/// Mengeliminasi satu per satu intent dengan tuntutan harga paling tidak realistis
/// hingga seluruh intent tersisa memenuhi batas slippage pada Uniform Clearing Price.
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

    // Tahap 1: Saring intent bernilai nol atau yang sudah kedaluwarsa
    for intent in pending_intents {
        if intent.amount_in_x == 0 || current_block > intent.expiry_block {
            rejected_ids.push(intent.intent_id);
        } else {
            active_intents.push(intent.clone());
        }
    }

    // Tahap 2: Iterasi harga kliring seragam dengan eliminasi bertahap (greedy eviction)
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

        // Cari satu intent yang melanggar batas slippage dengan selisih (deficit) paling besar
        let mut worst_violator_idx: Option<usize> = None;
        let mut worst_deficit: u128 = 0;

        for (idx, intent) in active_intents.iter().enumerate() {
            let user_out_y = (intent.amount_in_x * amm_max_delta_y) / total_delta_x;
            if user_out_y < intent.min_amount_out_y {
                let deficit = intent.min_amount_out_y - user_out_y;
                if worst_violator_idx.is_none() || deficit > worst_deficit {
                    worst_violator_idx = Some(idx);
                    worst_deficit = deficit;
                }
            }
        }

        // Buang satu intent terburuk terlebih dahulu lalu hitung ulang harga batch
        if let Some(idx) = worst_violator_idx {
            let removed = active_intents.remove(idx);
            rejected_ids.push(removed.intent_id);
            continue;
        }

        // Selaraskan total_delta_y agar jumlah pembagian integer per pengguna
        // tepat sama dengan total_delta_y (zero rounding dust mismatch)
        let mut candidate_y = amm_max_delta_y;
        loop {
            if candidate_y == 0 {
                return Err(VelumCircuitError::InsufficientLiquidityOrZeroInput);
            }

            let mut sum_distributed: u128 = 0;
            for intent in &active_intents {
                sum_distributed += (intent.amount_in_x * candidate_y) / total_delta_x;
            }

            if sum_distributed == candidate_y {
                break;
            }
            candidate_y -= 1;
        }

        let mut settled_outputs = Vec::with_capacity(active_intents.len());
        for intent in &active_intents {
            let final_out = (intent.amount_in_x * candidate_y) / total_delta_x;
            if final_out < intent.min_amount_out_y {
                return Err(VelumCircuitError::SlippageExceeded {
                    actual: final_out,
                    minimum: intent.min_amount_out_y,
                });
            }
            settled_outputs.push(SettledIntentOutput {
                intent_id: intent.intent_id,
                owner_commitment: intent.owner_commitment,
                actual_amount_out_y: final_out,
            });
        }

        let new_pool_state = ShieldedPoolState {
            reserve_x: pool.reserve_x + effective_delta_x,
            reserve_y: pool.reserve_y - candidate_y,
            total_lp_shares: pool.total_lp_shares,
            tier: pool.tier,
        };

        verify_pool_batch_transition(
            pool,
            &new_pool_state,
            &active_intents,
            &settled_outputs,
            current_block,
        )?;

        return Ok(BatchSettlementResult {
            new_pool_state,
            accepted_intents: active_intents,
            settled_outputs,
            rejected_intent_ids: rejected_ids,
            fee_distribution: fee_split,
        });
    }
}
