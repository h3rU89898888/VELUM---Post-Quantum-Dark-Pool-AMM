# Velum — The Post-Quantum Dark Pool AMM

> **A native, intent-based Automated Market Maker built on Neptune Cash that eliminates Maximal Extractable Value (MEV), shields liquidity pool reserves via recursive zk-STARK proofs, anchors ecosystem stability through `zUSD`, and delivers frictionless mobile light-wallet execution through the Mutator Infrastructure Program (`$MRT`).**

[![Protocol Version](https://img.shields.io/badge/Protocol-v1.0-blue.svg)](#)
[![Layer-1](https://img.shields.io/badge/Network-Neptune%20Cash-blueviolet.svg)](https://neptune.cash/)
[![Proving System](https://img.shields.io/badge/ZK--Proof-Triton%20VM%20zk--STARKs-success.svg)](#)
[![License](https://img.shields.io/badge/License-Apache%202.0-green.svg)](LICENSE)

---

## 📖 Overview

Contemporary decentralized exchanges (DEXs)—from Uniswap and Curve to high-speed order books like Hyperliquid, Lighter, and Aster—expose user intent, account balances, or pre-quantum cryptographic keys (ECDSA) on public ledgers. This radical transparency imposes a multi-billion dollar invisible tax on traders via predatory MEV bots (front-running and sandwich attacks) and leaves long-term liquidity vulnerable to *"Harvest Now, Decrypt Later"* quantum decryption.

**Velum** (Latin for *"curtain"*) draws a cryptographic veil over decentralized liquidity. By executing **Shielded Constant Product** math inside Neptune Cash's **Mutator Set**, enforcing invariant rules via **Triton VM** smart contracts, and delegating heavy recursive zk-STARK batch proving to **Mutator Sentinels** and **Triton Forgers**, Velum brings institutional-grade dark pool privacy to everyday desktop and mobile wallets.

---

## ✨ Core Innovations

- **100% MEV Immunity (Blind Mempool & Batch Clearing):** Encrypted swap intents are aggregated inside a blind batch window and settled at a single **Uniform Clearing Price**, eliminating front-running, sandwich attacks, and AI-MEV predictive traps.
- **Post-Quantum zk-STARK Security:** Powered natively by Neptune Cash (`$NPT`) and Triton VM (`TASM`) with zero trusted setup and quantum-resistant cryptographic primitives.
- **Shielded Constant Product Invariant:** Pool reserves (`X_old`, `Y_old`) remain encrypted inside the Mutator Set UTXO accumulator while Triton VM verifies constant product solvency (`k_new >= k_old`) and per-user slippage bounds (`Δy_i >= Δy_min`).
- **Mobile Light-Wallet Ready (<150 MB RAM):** Offloads heavy recursive `SingleProof` zk-STARK generation to **Triton Forgers** and UTXO indexing to **Mutator Sentinels** without sacrificing non-custodial key ownership.
- **Native Private Stablecoin (`zUSD`):** Over-collateralized, time-locked UTXO vaults mint censorship-resistant private liquidity so traders can hedge volatility without bridging to transparent chains.

---

## 🏗️ System Architecture & Tech Stack

### End-to-End Execution Flow

```mermaid
flowchart TD
    Wallet["Mobile / Desktop Light Wallet (<150 MB RAM)"] -->|1. Encrypted State Sync| Sentinel["Mutator Sentinel (--utxo-index RPC)"]
    Wallet -->|2. Local Intent Signing + Blind $MRT Voucher| Forger["Triton Forgers & ZK-Solver Network"]
    Forger -->|3. Blind Batch Matching (Uniform Clearing Price)| Forger
    Forger -->|4. Recursive SingleProof zk-STARK| TVM["Triton VM (Pool Type Script & Intent Lock Script)"]
    TVM -->|5. Verify Shielded Invariant & Slippage Floors| Neptune["Neptune Cash Layer-1 (Mutator Set)"]
    Neptune -->|6. Hard Finality & Instant Transaction Chaining| Wallet
```

### Technology Stack

| Stack Layer | Core Technology | Role & Operational Mechanism |
| :--- | :--- | :--- |
| **Layer-1 Settlement & State Privacy** | **Neptune Cash & Mutator Set** | Stores pool reserves and user balances as encrypted UTXOs; proves membership and prevents double-spending via cryptographic removal records without revealing account links. |
| **Smart Contract Execution Engine** | **Triton VM & TASM** | STARK-native virtual machine executing Velum's invariant verification scripts (`Lock Scripts` & `Type Scripts`) with zero trusted setup. |
| **Batch Matching & Clearing Engine** | **ZK-Solver Network (Rust / MPC)** | Aggregates encrypted user swap intents within a batch window, calculates a single Uniform Clearing Price, and eliminates intra-block front-running. |
| **Delegated Proving Layer** | **Triton Forgers (GPU / High-RAM)** | Offloads heavy recursive zk-STARK proof generation (`SingleProof` aggregation) from light mobile clients while preserving strict non-custodial security. |
| **Light-Wallet Data & Indexing** | **Mutator Sentinels (`--utxo-index`)** | Runs synchronized `neptune-core` nodes behind TLS proxies, serving encrypted Bloom-filtered Mutator Set updates without exposing user spending keys. |
| **Stable Liquidity Anchor** | **`zUSD` Private Vaults** | Over-collateralized, time-locked UTXO vaults minting a censorship-resistant private stablecoin. |

### Performance & Finality Profile

| Execution Stage | Target Latency | Execution Environment & Guarantee |
| :--- | :--- | :--- |
| **1. Local Intent Construction** | `< 1 second` | Mobile or desktop light wallet (`<150 MB` RAM); signs spending authorization locally. |
| **2. Off-Chain Batch Matching** | `1 – 3 seconds` | ZK-Solver Network; locks Uniform Clearing Price (Soft Finality / UX confirmation). |
| **3. Recursive STARK Proving** | `5 – 30 seconds` | Triton Forger worker cluster; generates `SingleProof` zk-STARK for the entire batch. |
| **4. Layer-1 Hard Finality** | `~9.8 minutes` | Neptune Cash L1 block (`~588.7s`); zero-confirmation **Transaction Chaining** enables immediate reuse of swapped UTXOs. |

---

## 🧮 Shielded Constant Product Invariant

Because Neptune Cash conceals all UTXO amounts inside the Mutator Set, Velum evaluates AMM pricing inside a zero-knowledge arithmetic circuit on Triton VM:

```math
(X_{	ext{old}} + \Delta x \cdot (1 - \phi)) \cdot (Y_{	ext{old}} - \Delta y) \ge k = X_{	ext{old}} \cdot Y_{	ext{old}}
```

- **`X_old, Y_old`**: Encrypted pool reserve UTXOs inside the Mutator Set (hidden from public view).
- **`Δx, Δy`**: Aggregated net batch input and output amounts across matched user intents.
- **`φ` (Phi)**: Protocol swap fee tier (`0.30%` standard / `0.05%` stable pairs).
- **Triton VM Proof**: Guarantees `X_new · Y_new >= k`, verifies every user receives `Δy_i >= Δy_min`, and enforces zero token inflation.

---

## ⚙️ Triton VM Smart Contract Design

Velum liquidity pools operate as specialized State UTXOs governed by two cooperating scripts compiled to Triton Assembly (**TASM**):

1. **Velum Pool Type Script (Invariant Enforcer):** Validates that every batch swap preserves the Shielded Constant Product inequality, enforces deterministic fee splits, and satisfies every user's minimum output constraint (`min_delta_y_out`).
2. **Intent Lock Script (Non-Custodial Escrow):** Locks a user's input UTXO so it can only be spent atomically inside a valid Velum batch delivering at least `Δy_min` to the user's stealth address, or reclaimed by the user's private spending key after expiration.

```rust
// Velum Pool State Transition & Invariant Script (Triton VM / TASM Logic Spec)
struct VelumPoolState {
    reserve_x: u128,          // Shielded reserve of Base Asset (e.g., NPT)
    reserve_y: u128,          // Shielded reserve of Quote Asset (e.g., zUSD)
    total_lp_supply: u128,    // Total minted LP UTXO commitments
    fee_bps: u16,             // Swap fee in basis points (default: 30 = 0.30%)
}

struct SwapIntentWitness {
    delta_x_in: u128,         // User input amount committed in Intent UTXO
    min_delta_y_out: u128,    // User slippage floor (enforced by Triton VM)
    recipient_digest: Digest, // Stealth output commitment hash
}

fn verify_batch_swap(
    old_pool: VelumPoolState,
    new_pool: VelumPoolState,
    intents: Vec<SwapIntentWitness>,
) {
    let mut net_dx: u128 = 0;
    let mut net_dy: u128 = 0;

    // 1. Verify every matched user intent satisfies its minimum output floor
    for intent in intents.iter() {
        let cleared_out = compute_uniform_clearing_output(intent.delta_x_in, old_pool);
        assert!(cleared_out >= intent.min_delta_y_out, "ERR_SLIPPAGE_FLOOR_VIOLATED");
        assert!(utxo_output_exists(intent.recipient_digest, cleared_out), "ERR_MISSING_USER_OUTPUT");
        net_dx += intent.delta_x_in;
        net_dy += cleared_out;
    }

    // 2. Enforce Shielded Constant Product Invariant (70% LP / 20% Solver / 10% Treasury)
    let fee_total = (net_dx * (old_pool.fee_bps as u128)) / 10_000;
    let lp_fee_retained = (fee_total * 70) / 100;
    let effective_dx = net_dx - fee_total + lp_fee_retained;

    let k_old = old_pool.reserve_x * old_pool.reserve_y;
    let k_new = (old_pool.reserve_x + effective_dx) * (old_pool.reserve_y - net_dy);
    assert!(k_new >= k_old, "ERR_CONSTANT_PRODUCT_INVARIANT_BROKEN");

    // 3. Verify state continuity and protocol fee vault outputs
    assert_eq!(new_pool.reserve_x, old_pool.reserve_x + effective_dx);
    assert_eq!(new_pool.reserve_y, old_pool.reserve_y - net_dy);
    assert!(verify_solver_and_treasury_fee_utxos(fee_total - lp_fee_retained));
}
```

---

## 💰 Tokenomics & Fee Architecture

Velum reinforces the monetary utility of **Neptune Cash (`$NPT`)** and the infrastructure coordination role of **The Mutator (`$MRT`)** without introducing an inflationary farm token:

- **`$NPT` (Base Settlement & Layer-1 Gas):** Exclusively powers Layer-1 block inclusion fees, miner rewards, and primary collateral backing for `zUSD` vaults.
- **`$MRT` (Infrastructure Staking & Fee Rebates — 42,000,000 Max Supply):** Staked as slashing collateral by ZK-Solvers and Triton Forgers; enables **Blind Prepaid Vouchers** for metadata-private RPC queries and grants traders tiered fee discounts.
- **Velum LP Shares:** Encrypted UTXO ownership commitments representing proportional pool reserves and compounded swap fees.

### Swap Fee Split (`0.30%` Volatile / `0.05%` Stable)

| Fee Recipient | Share (%) | Effective Rate (30 bps) | Economic Purpose & Alignment |
| :--- | :---: | :---: | :--- |
| **Liquidity Providers (LPs)** | `70.0%` | `21.0 bps` (`0.210%`) | Compounds directly into shielded pool reserves to reward capital depth and offset impermanent loss. |
| **ZK-Solvers & Triton Forgers** | `20.0%` | `6.0 bps` (`0.060%`) | Compensates off-chain batch matching and recursive zk-STARK proof generation on Triton VM. |
| **Protocol Treasury & Burn** | `10.0%` | `3.0 bps` (`0.030%`) | `5%` funds open-source security audits & grants; `5%` buys back and permanently burns `$MRT`. |

---

## 🆚 Competitive Positioning

| Protocol | Execution Engine | Privacy Level | MEV Defense | Cryptographic Security |
| :--- | :--- | :--- | :--- | :--- |
| **Uniswap v4** | CLMM + Hooks (EVM) | Public ledger & LP ticks | Vulnerable to JIT & sandwich | ECDSA (Pre-quantum) |
| **Hyperliquid** | On-Chain CLOB (HyperBFT) | Fully transparent positions | Speed-based; whale tracking open | ECDSA / BFT (Pre-quantum) |
| **Lighter** | ZK-Rollup CLOB (Ethereum) | Verifiable order book, public state | Prevents sequencer reordering | zk-SNARK (Pre-quantum) |
| **Aster** | Hybrid CLOB + Oracle AMM | Partial (Hidden Orders only) | Protects resting limit orders | ZK + External Oracles |
| **Velum** | **Shielded AMM + ZK-Solver Batch** | **Total privacy (UTXO Mutator Set)** | **100% immune (blind mempool)** | **Post-Quantum zk-STARK** |

---

## 🚀 Getting Started (Developer Setup)

### Prerequisites

- **Rust** (`1.80+`) & Cargo
- **Neptune Cash Core Node** (`neptune-core`) synchronized with `--utxo-index` enabled
- **Triton VM CLI / SDK**

### Local Build & Test

```bash
# 1. Clone the repository
git clone https://github.com/<your-username>/velum.git
cd velum

# 2. Build the workspace
cargo build --release

# 3. Run Triton VM invariant & batch settlement unit tests
cargo test --workspace
```

---

## 🗺️ Development Roadmap

- [ ] **Phase 1 (Q1 – Q2 2027) — Triton VM Circuits & Local Testnet:** Implement Velum Pool Type Script and Intent Lock Script in TASM; benchmark `SingleProof` batch proving latency for 10, 50, and 100 concurrent swaps; deploy closed testnet with single-node ZK-Solver.
- [ ] **Phase 2 (Q3 2027) — Mutator Infrastructure & Light-Wallet SDK:** Integrate Velum RPC queries into Mutator Sentinels (`--utxo-index`); launch Blind Prepaid Voucher (`$MRT`) channels; release Android/iOS mobile light-wallet SDK (`<150 MB` RAM intent signing).
- [ ] **Phase 3 (Q4 2027) — `zUSD` Private Vaults & Incentivized Beta:** Deploy over-collateralized `zUSD` time-locked UTXO vaults on testnet; launch incentivized liquidity mining and ZK-Solver stress-testing; complete independent cryptographic & TASM circuit audits.
- [ ] **Phase 4 (Q1 2028) — Velum Mainnet & Decentralized Solver Mesh:** Launch Velum Mainnet on Neptune Cash (`NPT/zUSD` and `MRT/NPT` pools); activate permissionless `$MRT` staking/slashing for Triton Forgers and ZK-Solvers; enable automated `70/20/10` fee splitting and `$MRT` buy-and-burn.

---

## 📚 Documentation & References

- **Full Protocol White Paper:** See [`WHITEPAPER.md`](WHITEPAPER.md) or the attached PDF specification (*Complete Protocol White Paper, Version 1.0, December 2026*).
- **Neptune Cash Protocol Specification:** [https://neptune.cash/](https://neptune.cash/)

---

## 🤝 Contributing

We welcome contributions from cryptography researchers, Rust/TASM engineers, and DeFi builders!

1. Fork the repository and create a feature branch (`git checkout -b feat/triton-pool-circuit`).
2. Commit your changes with clear, descriptive messages.
3. Ensure all TASM circuit assertions and Rust tests pass (`cargo test`).
4. Open a Pull Request referencing the relevant milestone or issue.

---

## 📄 License

This project is licensed under the **Apache-2.0 License** — see the [`LICENSE`](LICENSE) file for details.
