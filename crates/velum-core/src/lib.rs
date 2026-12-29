pub mod intent_lock;
pub mod pool_type;
pub mod types;

#[cfg(test)]
mod tests {
    use super::pool_type::{compute_fee_split, verify_pool_batch_transition};
    use super::types::*;

    fn dummy_digest(seed: u64) -> Digest {
        [seed, seed + 1, seed + 2, seed + 3, seed + 4]
    }

    #[test]
    fn test_valid_uniform_clearing_batch_swap() {
        let old_state = ShieldedPoolState {
            reserve_x: 1_000_000,
            reserve_y: 1_000_000,
            total_lp_shares: 1_000_000,
            tier: PoolTier::Volatile,
        };

        let intent_1 = SwapIntent {
            intent_id: dummy_digest(1),
            owner_commitment: dummy_digest(10),
            amount_in_x: 10_000,
            min_amount_out_y: 9_500,
            expiry_block: 500,
            mtr_voucher_nullifier: dummy_digest(100),
        };

        let intent_2 = SwapIntent {
            intent_id: dummy_digest(2),
            owner_commitment: dummy_digest(20),
            amount_in_x: 30_000,
            min_amount_out_y: 28_500,
            expiry_block: 500,
            mtr_voucher_nullifier: dummy_digest(200),
        };

        let total_delta_x = 40_000;
        let total_fee = (total_delta_x * 30) / 10_000;
        let fee_split = compute_fee_split(total_fee);
        let effective_x = total_delta_x - total_fee + fee_split.lp_compounded;
        let total_delta_y = 38_340;

        let out_1 = SettledIntentOutput {
            intent_id: dummy_digest(1),
            owner_commitment: dummy_digest(10),
            actual_amount_out_y: (10_000 * total_delta_y) / total_delta_x,
        };

        let out_2 = SettledIntentOutput {
            intent_id: dummy_digest(2),
            owner_commitment: dummy_digest(20),
            actual_amount_out_y: (30_000 * total_delta_y) / total_delta_x,
        };

        let new_state = ShieldedPoolState {
            reserve_x: old_state.reserve_x + effective_x,
            reserve_y: old_state.reserve_y - total_delta_y,
            total_lp_shares: old_state.total_lp_shares,
            tier: PoolTier::Volatile,
        };

        let result = verify_pool_batch_transition(
            &old_state,
            &new_state,
            &[intent_1, intent_2],
            &[out_1, out_2],
            450,
        );

        assert!(result.is_ok());
    }

    #[test]
    fn test_reject_sandwich_or_non_uniform_price() {
        let old_state = ShieldedPoolState {
            reserve_x: 1_000_000,
            reserve_y: 1_000_000,
            total_lp_shares: 1_000_000,
            tier: PoolTier::Volatile,
        };

        let intent_1 = SwapIntent {
            intent_id: dummy_digest(1),
            owner_commitment: dummy_digest(10),
            amount_in_x: 10_000,
            min_amount_out_y: 9_000,
            expiry_block: 500,
            mtr_voucher_nullifier: dummy_digest(100),
        };

        let intent_2 = SwapIntent {
            intent_id: dummy_digest(2),
            owner_commitment: dummy_digest(20),
            amount_in_x: 10_000,
            min_amount_out_y: 9_000,
            expiry_block: 500,
            mtr_voucher_nullifier: dummy_digest(200),
        };

        let out_1 = SettledIntentOutput {
            intent_id: dummy_digest(1),
            owner_commitment: dummy_digest(10),
            actual_amount_out_y: 9_900,
        };
        let out_2 = SettledIntentOutput {
            intent_id: dummy_digest(2),
            owner_commitment: dummy_digest(20),
            actual_amount_out_y: 9_500,
        };

        let total_fee = (20_000 * 30) / 10_000;
        let fee_split = compute_fee_split(total_fee);
        let new_state = ShieldedPoolState {
            reserve_x: old_state.reserve_x + 20_000 - total_fee + fee_split.lp_compounded,
            reserve_y: old_state.reserve_y - (9_900 + 9_500),
            total_lp_shares: old_state.total_lp_shares,
            tier: PoolTier::Volatile,
        };

        let err = verify_pool_batch_transition(
            &old_state,
            &new_state,
            &[intent_1, intent_2],
            &[out_1, out_2],
            450,
        )
        .unwrap_err();

        assert_eq!(err, VelumCircuitError::NonUniformClearingPrice);
    }
}
