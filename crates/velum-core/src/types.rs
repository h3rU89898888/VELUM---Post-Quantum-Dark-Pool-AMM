use thiserror::Error;

/// Cryptographic digest representation (simulating BFieldElement[5] on Triton VM)
pub type Digest = [u64; 5];

/// Liquidity pool pair tier determining the swap fee rate (phi)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PoolTier {
    /// Volatile pairs (e.g., NPT/zUSD, MTR/NPT) -> 0.30% fee (30 bps)
    Volatile,
    /// Stable pairs -> 0.05% fee (5 bps)
    Stable,
}

impl PoolTier {
    /// Returns the swap fee in basis points (1 bps = 0.01%)
    pub fn fee_bps(&self) -> u128 {
        match self {
            PoolTier::Volatile => 30, // 0.30%
            PoolTier::Stable => 5,    // 0.05%
        }
    }
}

/// Shielded pool reserve state stored inside the Neptune Cash Mutator Set
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShieldedPoolState {
    pub reserve_x: u128,
    pub reserve_y: u128,
    pub total_lp_shares: u128,
    pub tier: PoolTier,
}

/// Cryptographic proof for a $MTR Blind Prepaid Voucher used for anonymous RPC & solver access
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MtrVoucherProof {
    pub nullifier: Digest,
    pub commitment: Digest,
    pub prepaid_credit_units: u64,
}

/// Shielded swap intent signed by a user's Light Wallet
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SwapIntent {
    pub intent_id: Digest,
    pub owner_commitment: Digest,
    pub amount_in_x: u128,
    pub min_amount_out_y: u128,
    pub expiry_block: u64,
    /// Nullifier hash proving payment via a $MTR Blind Prepaid Voucher
    pub mtr_voucher_nullifier: Digest,
}

/// Settled output for a single intent within a Uniform Clearing Price batch
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettledIntentOutput {
    pub intent_id: Digest,
    pub owner_commitment: Digest,
    pub actual_amount_out_y: u128,
}

/// Shielded deposit or withdrawal intent submitted by a Liquidity Provider (LP)
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiquidityIntent {
    pub intent_id: Digest,
    pub owner_commitment: Digest,
    pub amount_x: u128,
    pub amount_y: u128,
    pub lp_shares: u128,
    pub expiry_block: u64,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum VelumCircuitError {
    #[error("Intent expired at block {current_block} (expiry limit: {expiry_block})")]
    IntentExpired { current_block: u64, expiry_block: u64 },

    #[error("Slippage limit exceeded: actual output {actual} is below minimum {minimum}")]
    SlippageExceeded { actual: u128, minimum: u128 },

    #[error("Uniform Clearing Price violated: non-uniform execution rate across batch intents")]
    NonUniformClearingPrice,

    #[error("Constant Product invariant violated (k_new < k_old)")]
    ConstantProductInvariantViolated,

    #[error("Insufficient pool liquidity or zero input amount")]
    InsufficientLiquidityOrZeroInput,

    #[error("Batch input/output count or commitment mismatch")]
    BatchMismatch,

    #[error("Liquidity deposit/withdrawal ratio is unbalanced relative to pool reserves")]
    UnbalancedLiquidityRatio,

    #[error("Invalid LP share amount minted or burned")]
    InvalidLpShareAmount,

    #[error("No executable intents satisfied clearing conditions in this batch")]
    NoExecutableIntentsInBatch,

    #[error("Duplicate $MTR voucher nullifier detected (replay attack rejected)")]
    DuplicateVoucherNullifier,

    #[error("Invalid $MTR Blind Prepaid Voucher proof or zero credit balance")]
    InvalidVoucherProof,
}
