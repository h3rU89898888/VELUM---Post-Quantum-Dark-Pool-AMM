use std::collections::HashSet;

use crate::types::{
    Digest, MtrVoucherProof, SettledIntentOutput, SwapIntent, VelumCircuitError,
};

const ZERO_DIGEST: Digest = [0, 0, 0, 0, 0];

/// Nullifier registry for $MTR Blind Prepaid Vouchers to prevent double-spends and replay attacks
#[derive(Debug, Default, Clone)]
pub struct VoucherNullifierRegistry {
    spent_nullifiers: HashSet<Digest>,
    valid_commitments: HashSet<Digest>,
}

impl VoucherNullifierRegistry {
    pub fn new() -> Self {
        Self {
            spent_nullifiers: HashSet::new(),
            valid_commitments: HashSet::new(),
        }
    }

    /// Registers a minted $MTR voucher commitment when a user locks $MTR on-chain
    pub fn register_minted_voucher(&mut self, commitment: Digest) {
        if commitment != ZERO_DIGEST {
            self.valid_commitments.insert(commitment);
        }
    }

    /// Checks whether a voucher nullifier has already been consumed
    pub fn is_spent(&self, nullifier: &Digest) -> bool {
        self.spent_nullifiers.contains(nullifier)
    }

    /// Verifies a blind voucher proof and marks its nullifier as spent
    pub fn verify_and_consume_voucher(
        &mut self,
        proof: &MtrVoucherProof,
    ) -> Result<(), VelumCircuitError> {
        if proof.nullifier == ZERO_DIGEST
            || proof.commitment == ZERO_DIGEST
            || proof.prepaid_credit_units == 0
        {
            return Err(VelumCircuitError::InvalidVoucherProof);
        }

        if !self.valid_commitments.contains(&proof.commitment) {
            return Err(VelumCircuitError::InvalidVoucherProof);
        }

        if self.spent_nullifiers.contains(&proof.nullifier) {
            return Err(VelumCircuitError::DuplicateVoucherNullifier);
        }

        self.spent_nullifiers.insert(proof.nullifier);
        Ok(())
    }
}

/// Enforces uniqueness of all $MTR voucher nullifiers within a single clearing batch
pub fn verify_batch_voucher_uniqueness(
    intents: &[SwapIntent],
) -> Result<(), VelumCircuitError> {
    let mut batch_nullifiers: HashSet<Digest> = HashSet::with_capacity(intents.len());

    for intent in intents {
        if intent.mtr_voucher_nullifier == ZERO_DIGEST {
            return Err(VelumCircuitError::InvalidVoucherProof);
        }
        if !batch_nullifiers.insert(intent.mtr_voucher_nullifier) {
            return Err(VelumCircuitError::DuplicateVoucherNullifier);
        }
    }

    Ok(())
}

/// Simulates the Intent Lock Script inside Triton VM (TASM).
/// Ensures each shielded intent UTXO can only be spent if:
/// 1. It carries a non-zero $MTR Blind Prepaid Voucher nullifier.
/// 2. The current block has not exceeded the intent's expiry block.
/// 3. The output amount satisfies the user's minimum slippage floor.
/// 4. Execution matches the batch's Uniform Clearing Price.
pub fn verify_intent_lock(
    intent: &SwapIntent,
    output: &SettledIntentOutput,
    current_block: u64,
    batch_clearing_price_num: u128,
    batch_clearing_price_den: u128,
) -> Result<(), VelumCircuitError> {
    if intent.mtr_voucher_nullifier == ZERO_DIGEST {
        return Err(VelumCircuitError::InvalidVoucherProof);
    }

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
