use thiserror::Error;

pub type Digest = [u64; 5];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PoolTier {
    Volatile,
    Stable,
}

impl PoolTier {
    pub fn fee_bps(&self) -> u128 {
        match self {
            PoolTier::Volatile => 30,
            PoolTier::Stable => 5,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShieldedPoolState {
    pub reserve_x: u128,
    pub reserve_y: u128,
    pub total_lp_shares: u128,
    pub tier: PoolTier,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SwapIntent {
    pub intent_id: Digest,
    pub owner_commitment: Digest,
    pub amount_in_x: u128,
    pub min_amount_out_y: u128,
    pub expiry_block: u64,
    pub mtr_voucher_nullifier: Digest,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettledIntentOutput {
    pub intent_id: Digest,
    pub owner_commitment: Digest,
    pub actual_amount_out_y: u128,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum VelumCircuitError {
    #[error("Intent telah kedaluwarsa pada blok {current_block} (batas: {expiry_block})")]
    IntentExpired { current_block: u64, expiry_block: u64 },

    #[error("Pelanggaran slippage: output {actual} lebih kecil dari minimum {minimum}")]
    SlippageExceeded { actual: u128, minimum: u128 },

    #[error("Pelanggaran Uniform Clearing Price: eksekusi harga tidak seragam antar-intent")]
    NonUniformClearingPrice,

    #[error("Pelanggaran invarian Constant Product (k_new < k_old)")]
    ConstantProductInvariantViolated,

    #[error("Likuiditas kolam tidak mencukupi atau input nol")]
    InsufficientLiquidityOrZeroInput,

    #[error("Ketidakcocokan jumlah input/output batch")]
    BatchMismatch,
}
