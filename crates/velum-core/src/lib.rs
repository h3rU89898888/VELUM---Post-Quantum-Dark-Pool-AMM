pub mod intent_lock;
pub mod pool_type;
pub mod solver;
pub mod tasm_intent_lock;
pub mod tasm_pool_type;
pub mod types;

#[cfg(test)]
mod tests {
    use super::intent_lock::{
        verify_batch_voucher_uniqueness, verify_intent_lock, VoucherNullifierRegistry,
    };
    use super::pool_type::{
        compute_fee_split, verify_add_liquidity, verify_pool_batch_transition,
        verify_remove_liquidity, MINIMUM_LIQUIDITY,
    };
    use super::solver::compute_batch_settlement;
    use super::tasm_intent_lock::{
        execute_tasm_intent_lock, IntentLockTasmPublicInput, TasmU128Limbs,
        INTENT_LOCK_TASM_SOURCE,
    };
    use super::tasm_pool_type::{
        execute_tasm_add_liquidity, execute_tasm_pool_batch_swap, TasmU256Limbs,
        POOL_TYPE_TASM_SOURCE,
    };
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

    #[test]
    fn test_genesis_add_liquidity_and_mint_lp() {
        let empty_pool = ShieldedPoolState {
            reserve_x: 0,
            reserve_y: 0,
            total_lp_shares: 0,
            tier: PoolTier::Volatile,
        };

        let expected_user_shares = 2_000_000 - MINIMUM_LIQUIDITY;
        let deposit = LiquidityIntent {
            intent_id: dummy_digest(3),
            owner_commitment: dummy_digest(30),
            amount_x: 1_000_000,
            amount_y: 4_000_000,
            lp_shares: expected_user_shares,
            expiry_block: 600,
        };

        let initialized_pool = ShieldedPoolState {
            reserve_x: 1_000_000,
            reserve_y: 4_000_000,
            total_lp_shares: 2_000_000,
            tier: PoolTier::Volatile,
        };

        let minted = verify_add_liquidity(&empty_pool, &initialized_pool, &deposit, 550).unwrap();
        assert_eq!(minted, expected_user_shares);
    }

    #[test]
    fn test_reject_unbalanced_subsequent_deposit() {
        let active_pool = ShieldedPoolState {
            reserve_x: 1_000_000,
            reserve_y: 2_000_000,
            total_lp_shares: 1_414_213,
            tier: PoolTier::Volatile,
        };

        let bad_deposit = LiquidityIntent {
            intent_id: dummy_digest(4),
            owner_commitment: dummy_digest(40),
            amount_x: 100_000,
            amount_y: 150_000,
            lp_shares: 141_421,
            expiry_block: 600,
        };

        let next_pool = ShieldedPoolState {
            reserve_x: 1_100_000,
            reserve_y: 2_150_000,
            total_lp_shares: 1_414_213 + 141_421,
            tier: PoolTier::Volatile,
        };

        let err = verify_add_liquidity(&active_pool, &next_pool, &bad_deposit, 550).unwrap_err();
        assert_eq!(err, VelumCircuitError::UnbalancedLiquidityRatio);
    }

    #[test]
    fn test_valid_remove_liquidity_and_burn_lp() {
        let active_pool = ShieldedPoolState {
            reserve_x: 1_000_000,
            reserve_y: 2_000_000,
            total_lp_shares: 1_000_000,
            tier: PoolTier::Volatile,
        };

        let withdraw = LiquidityIntent {
            intent_id: dummy_digest(5),
            owner_commitment: dummy_digest(50),
            amount_x: 250_000,
            amount_y: 500_000,
            lp_shares: 250_000,
            expiry_block: 700,
        };

        let post_withdraw_pool = ShieldedPoolState {
            reserve_x: 750_000,
            reserve_y: 1_500_000,
            total_lp_shares: 750_000,
            tier: PoolTier::Volatile,
        };

        let (out_x, out_y) =
            verify_remove_liquidity(&active_pool, &post_withdraw_pool, &withdraw, 650).unwrap();
        assert_eq!((out_x, out_y), (250_000, 500_000));
    }

    #[test]
    fn test_solver_automatic_batch_clearing_and_slippage_filtering() {
        let pool = ShieldedPoolState {
            reserve_x: 1_000_000,
            reserve_y: 1_000_000,
            total_lp_shares: 1_000_000,
            tier: PoolTier::Volatile,
        };

        let intent_1 = SwapIntent {
            intent_id: dummy_digest(11),
            owner_commitment: dummy_digest(110),
            amount_in_x: 10_000,
            min_amount_out_y: 9_500,
            expiry_block: 500,
            mtr_voucher_nullifier: dummy_digest(1100),
        };

        let intent_2 = SwapIntent {
            intent_id: dummy_digest(12),
            owner_commitment: dummy_digest(120),
            amount_in_x: 20_000,
            min_amount_out_y: 19_000,
            expiry_block: 500,
            mtr_voucher_nullifier: dummy_digest(1200),
        };

        let unrealistic_intent = SwapIntent {
            intent_id: dummy_digest(13),
            owner_commitment: dummy_digest(130),
            amount_in_x: 50_000,
            min_amount_out_y: 49_999,
            expiry_block: 500,
            mtr_voucher_nullifier: dummy_digest(1300),
        };

        let expired_intent = SwapIntent {
            intent_id: dummy_digest(14),
            owner_commitment: dummy_digest(140),
            amount_in_x: 5_000,
            min_amount_out_y: 4_000,
            expiry_block: 400,
            mtr_voucher_nullifier: dummy_digest(1400),
        };

        let settlement = compute_batch_settlement(
            &pool,
            &[intent_1, intent_2, unrealistic_intent, expired_intent],
            450,
        )
        .unwrap();

        assert_eq!(settlement.accepted_intents.len(), 2);
        assert_eq!(settlement.rejected_intent_ids.len(), 2);
        assert!(settlement.new_pool_state.reserve_x > pool.reserve_x);
        assert!(settlement.new_pool_state.reserve_y < pool.reserve_y);
    }

    #[test]
    fn test_mtr_voucher_registry_consumption_and_replay_rejection() {
        let mut registry = VoucherNullifierRegistry::new();
        let commitment = dummy_digest(777);
        let nullifier = dummy_digest(888);

        registry.register_minted_voucher(commitment);

        let proof = MtrVoucherProof {
            nullifier,
            commitment,
            prepaid_credit_units: 100,
        };

        assert!(registry.verify_and_consume_voucher(&proof).is_ok());
        assert!(registry.is_spent(&nullifier));

        let replay_err = registry.verify_and_consume_voucher(&proof).unwrap_err();
        assert_eq!(replay_err, VelumCircuitError::DuplicateVoucherNullifier);
    }

    #[test]
    fn test_reject_duplicate_mtr_voucher_within_same_batch() {
        let shared_nullifier = dummy_digest(999);

        let intent_a = SwapIntent {
            intent_id: dummy_digest(21),
            owner_commitment: dummy_digest(210),
            amount_in_x: 5_000,
            min_amount_out_y: 4_500,
            expiry_block: 600,
            mtr_voucher_nullifier: shared_nullifier,
        };

        let intent_b = SwapIntent {
            intent_id: dummy_digest(22),
            owner_commitment: dummy_digest(220),
            amount_in_x: 7_000,
            min_amount_out_y: 6_500,
            expiry_block: 600,
            mtr_voucher_nullifier: shared_nullifier,
        };

        let err = verify_batch_voucher_uniqueness(&[intent_a, intent_b]).unwrap_err();
        assert_eq!(err, VelumCircuitError::DuplicateVoucherNullifier);
    }

    #[test]
    fn test_tasm_u128_four_limb_roundtrip_encoding() {
        let sample_values: [u128; 4] = [
            0,
            42_000_000,
            u64::MAX as u128 + 123_456_789,
            u128::MAX,
        ];

        for val in sample_values {
            let limbs = TasmU128Limbs::from_u128(val);
            assert_eq!(limbs.to_u128(), val);
        }
        assert!(INTENT_LOCK_TASM_SOURCE.contains("tasm_arithmetic_u128_safe_mul"));
    }

    #[test]
    fn test_differential_rust_vs_tasm_intent_lock_equivalence() {
        let intent = SwapIntent {
            intent_id: dummy_digest(31),
            owner_commitment: dummy_digest(310),
            amount_in_x: 25_000,
            min_amount_out_y: 23_750,
            expiry_block: 1_000,
            mtr_voucher_nullifier: dummy_digest(3100),
        };

        let valid_output = SettledIntentOutput {
            intent_id: dummy_digest(31),
            owner_commitment: dummy_digest(310),
            actual_amount_out_y: 24_000,
        };

        let rust_ok = verify_intent_lock(&intent, &valid_output, 900, 96_000, 100_000);
        let tasm_input_ok = IntentLockTasmPublicInput::from_intent_and_output(
            &intent,
            &valid_output,
            900,
            96_000,
            100_000,
        );
        let tasm_ok = execute_tasm_intent_lock(&tasm_input_ok);
        assert_eq!(rust_ok, tasm_ok);
        assert!(tasm_ok.is_ok());

        let low_output = SettledIntentOutput {
            intent_id: dummy_digest(31),
            owner_commitment: dummy_digest(310),
            actual_amount_out_y: 23_000,
        };
        let rust_slippage = verify_intent_lock(&intent, &low_output, 900, 92_000, 100_000);
        let tasm_input_slippage = IntentLockTasmPublicInput::from_intent_and_output(
            &intent,
            &low_output,
            900,
            92_000,
            100_000,
        );
        let tasm_slippage = execute_tasm_intent_lock(&tasm_input_slippage);
        assert_eq!(rust_slippage, tasm_slippage);

        let rust_expired = verify_intent_lock(&intent, &valid_output, 1_001, 96_000, 100_000);
        let tasm_input_expired = IntentLockTasmPublicInput::from_intent_and_output(
            &intent,
            &valid_output,
            1_001,
            96_000,
            100_000,
        );
        let tasm_expired = execute_tasm_intent_lock(&tasm_input_expired);
        assert_eq!(rust_expired, tasm_expired);
    }

    #[test]
    fn test_tasm_u256_widemul_and_pool_type_differential_equivalence() {
        // Verify 8-limb u256 widemul handles reserves exceeding u64::MAX without overflow
        let large_reserve_x = TasmU128Limbs::from_u128(1u128 << 80);
        let large_reserve_y = TasmU128Limbs::from_u128(1u128 << 80);
        let k_product = TasmU256Limbs::widemul_u128(large_reserve_x, large_reserve_y);
        // 2^80 * 2^80 = 2^160 -> limb_5 (160 / 32 = 5) must equal 1
        assert_eq!(k_product.0[5].value(), 1);
        assert!(POOL_TYPE_TASM_SOURCE.contains("tasm_arithmetic_u256_lt"));

        // Differential check: valid batch settlement must pass both Rust and TASM Pool Type Script
        let pool = ShieldedPoolState {
            reserve_x: 1_000_000,
            reserve_y: 1_000_000,
            total_lp_shares: 1_000_000,
            tier: PoolTier::Volatile,
        };
        let intent = SwapIntent {
            intent_id: dummy_digest(41),
            owner_commitment: dummy_digest(410),
            amount_in_x: 10_000,
            min_amount_out_y: 9_500,
            expiry_block: 800,
            mtr_voucher_nullifier: dummy_digest(4100),
        };
        let settlement = compute_batch_settlement(&pool, &[intent], 750).unwrap();

        let tasm_res = execute_tasm_pool_batch_swap(
            &pool,
            &settlement.new_pool_state,
            &settlement.accepted_intents,
            &settlement.settled_outputs,
            750,
        );
        assert!(tasm_res.is_ok());

        // Negative check: draining extra Y so k_new < k_old must halt both Rust and TASM
        let insolvent_state = ShieldedPoolState {
            reserve_x: settlement.new_pool_state.reserve_x,
            reserve_y: settlement.new_pool_state.reserve_y - 500,
            total_lp_shares: pool.total_lp_shares,
            tier: PoolTier::Volatile,
        };
        let rust_err = verify_pool_batch_transition(
            &pool,
            &insolvent_state,
            &settlement.accepted_intents,
            &settlement.settled_outputs,
            750,
        )
        .unwrap_err();
        let tasm_err = execute_tasm_pool_batch_swap(
            &pool,
            &insolvent_state,
            &settlement.accepted_intents,
            &settlement.settled_outputs,
            750,
        )
        .unwrap_err();
        assert_eq!(rust_err, VelumCircuitError::ConstantProductInvariantViolated);
        assert_eq!(rust_err, tasm_err);

        // Differential check on genesis add_liquidity
        let empty = ShieldedPoolState {
            reserve_x: 0,
            reserve_y: 0,
            total_lp_shares: 0,
            tier: PoolTier::Volatile,
        };
        let deposit = LiquidityIntent {
            intent_id: dummy_digest(42),
            owner_commitment: dummy_digest(420),
            amount_x: 1_000_000,
            amount_y: 1_000_000,
            lp_shares: 1_000_000 - MINIMUM_LIQUIDITY,
            expiry_block: 800,
        };
        let next = ShieldedPoolState {
            reserve_x: 1_000_000,
            reserve_y: 1_000_000,
            total_lp_shares: 1_000_000,
            tier: PoolTier::Volatile,
        };
        assert_eq!(
            verify_add_liquidity(&empty, &next, &deposit, 750),
            execute_tasm_add_liquidity(&empty, &next, &deposit, 750)
        );
    }
}
