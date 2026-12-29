use thiserror::Error;

/// Representasi digest kriptografis (simulasi BFieldElement[5] pada Triton VM)
pub type Digest = [u64; 5];

/// Jenis pasangan kolam likuiditas untuk menentukan besaran fee (phi)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PoolTier {
    /// Pasangan volatil (misal: NPT/zUSD, MTR/NPT) -> fee 0.30% (30 bps)
    Volatile,
    /// Pasangan stabil -> fee 0.05% (5 bps)
    Stable,
}

impl PoolTier {
    /// Mengembalikan fee dalam basis points (1 bps = 0.01%)
    pub fn fee_bps(&self) -> u128 {
        match self {
            PoolTier::Volatile => 30, // 0.30%
            PoolTier::Stable => 5,    // 0.05%
        }
    }
}

/// Status cadangan kolam yang terenkripsi di dalam Mutator Set Neptune Cash
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShieldedPoolState {
    pub reserve_x: u128,
    pub reserve_y: u128,
    pub total_lp_shares: u128,
    pub tier: PoolTier,
}

/// Bukti kriptografis Blind Prepaid Voucher ($MTR) untuk akses RPC & Solver anonim
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MtrVoucherProof {
    pub nullifier: Digest,
    pub commitment: Digest,
    pub prepaid_credit_units: u64,
}

/// Intent pertukaran privat yang ditandatangani oleh Light Wallet pengguna
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SwapIntent {
    pub intent_id: Digest,
    pub owner_commitment: Digest,
    pub amount_in_x: u128,
    pub min_amount_out_y: u128,
    pub expiry_block: u64,
    /// Hash bukti pembayaran Blind Prepaid Voucher ($MTR)
    pub mtr_voucher_nullifier: Digest,
}

/// Hasil penyelesaian satu intent di dalam Uniform Clearing Price batch
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettledIntentOutput {
    pub intent_id: Digest,
    pub owner_commitment: Digest,
    pub actual_amount_out_y: u128,
}

/// Intent penyetoran atau penarikan likuiditas privat oleh Liquidity Provider (LP)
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

    #[error("Rasio penyetoran likuiditas tidak proporsional dengan cadangan kolam")]
    UnbalancedLiquidityRatio,

    #[error("Jumlah token LP yang dicetak atau dibakar tidak valid")]
    InvalidLpShareAmount,

    #[error("Tidak ada intent yang memenuhi syarat eksekusi pada batch ini")]
    NoExecutableIntentsInBatch,

    #[error("Nullifier voucher $MTR terdeteksi ganda (serangan replay ditolak)")]
    DuplicateVoucherNullifier,

    #[error("Bukti Blind Prepaid Voucher $MTR tidak valid atau saldo kredit nol")]
    InvalidVoucherProof,
}
