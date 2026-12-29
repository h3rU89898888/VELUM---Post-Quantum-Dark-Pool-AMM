# Velum — The Post-Quantum Dark Pool AMM

> **An intent-based Automated Market Maker built natively on Neptune Cash that eliminates Maximal Extractable Value (MEV), shields liquidity pool reserves via recursive zk-STARK proofs, anchors ecosystem stability through `zUSD`, and delivers frictionless mobile light-wallet execution through the Mutator Infrastructure Program (`$MTR`).**

![Protocol](https://img.shields.io/badge/Protocol-v1.0-blue)
[![Network](https://img.shields.io/badge/Network-Neptune_Cash-blueviolet)](https://neptune.cash/)
![Proofs](https://img.shields.io/badge/ZK_Proof-Triton_VM_zk--STARKs-brightgreen)
[![License](https://img.shields.io/badge/License-Apache_2.0-green)](LICENSE)
[![Velum Core Rust CI](https://github.com/h3rU89898888/VELUM---Post-Quantum-Dark-Pool-AMM/actions/workflows/rust.yml/badge.svg)](https://github.com/h3rU89898888/VELUM---Post-Quantum-Dark-Pool-AMM/actions/workflows/rust.yml)

---

## 📖 Overview

Modern decentralized exchanges leak trade intents, wallet balances, and pre-quantum cryptographic keys (ECDSA) onto transparent public mempools—exposing traders to predatory MEV extraction and *"Harvest Now, Decrypt Later"* quantum threats.

**Velum** (Latin for *"curtain"*) is an intent-based Dark Pool AMM built natively on **Neptune Cash**. By executing **Shielded Constant Product** math inside Neptune's **Mutator Set** and enforcing state invariants via **Triton VM (`TASM`)** smart contracts, Velum eliminates front-running and sandwich attacks at the cryptographic root. Heavy recursive `SingleProof` zk-STARK generation and UTXO indexing are delegated to **Triton Forgers** and **Mutator Sentinels** (`$MTR`), bringing institutional-grade dark pool privacy to mobile light wallets using under `150 MB` of RAM.

---

## ✨ Key Features

- **100% MEV Immunity:** Blind batch clearing settles matched intents at a single **Uniform Clearing Price**, eliminating front-running, sandwich attacks, and AI-MEV predictive traps.
- **Post-Quantum Security:** Built natively on **Neptune Cash (`$NPT`)** and **Triton VM (`TASM`)** using transparent zk-STARKs with zero trusted setup.
- **Shielded Pool Reserves:** Pool balances (`X_old`, `Y_old`) remain encrypted inside the Mutator Set UTXO accumulator while Triton VM enforces constant-product solvency and per-user slippage bounds.
- **Mobile Light-Wallet Ready (`<150 MB` RAM):** Offloads UTXO indexing and recursive `SingleProof` zk-STARK generation without compromising non-custodial key ownership.
- **Native Private Stablecoin (`zUSD`):** Over-collateralized, time-locked UTXO vaults mint censorship-resistant private liquidity without bridging to transparent chains.

---

## 🏗️ System Architecture

```mermaid
flowchart TD
    Wallet["Mobile / Desktop Light Wallet - Under 150 MB RAM"] -->|"1. Encrypted State Sync"| Sentinel["Mutator Sentinel --utxo-index"]
    Wallet -->|"2. Local Intent Signing and Blind MTR Voucher"| Solver["ZK-Solver Network - Blind Batch Matching"]
    Solver -->|"3. Uniform Clearing Price Batch"| Forger["Triton Forger Worker Cluster"]
    Forger -->|"4. Recursive SingleProof zk-STARK"| TVM["Triton VM - Pool Type and Intent Lock Scripts"]
    TVM -->|"5. Post-Quantum UTXO Settlement"| Neptune["Neptune Cash L1"]
```

### Core Stack

| Layer | Technology | Function |
| :--- | :--- | :--- |
| **L1 & State Privacy** | Neptune Cash & Mutator Set | Encrypted UTXO reserves & unlinkable membership proofs |
| **Smart Contracts** | Triton VM (`TASM`) | Enforces **Velum Pool Type Script** & **Intent Lock Script** |
| **Batch Clearing** | ZK-Solver Network (Rust / MPC) | Aggregates blind intents into a Uniform Clearing Price |
| **Delegated Proving** | Triton Forgers (GPU / High-RAM) | Generates recursive `SingleProof` zk-STARKs (`5–30s`) |
| **Light-Wallet Sync** | Mutator Sentinels (`--utxo-index`) | Serves encrypted Bloom-filtered Mutator Set updates |

---

## 🧮 Shielded Invariant & Fee Split

Velum verifies constant-product solvency inside a Triton VM arithmetic circuit:

$$
(X_{	ext{old}} + \Delta x \cdot (1 - \phi)) \cdot (Y_{	ext{old}} - \Delta y) \ge k = X_{	ext{old}} \cdot Y_{	ext{old}}
$$

- **Swap Fee (`φ`):** `0.30%` on volatile pairs (`NPT/zUSD`, `MTR/NPT`) and `0.05%` on stable pairs.
- **Fee Distribution:** **70%** Liquidity Providers (compounded into shielded reserves) · **20%** ZK-Solvers & Triton Forgers · **10%** Protocol Treasury (`5%` security audits/grants, `5%` `$MTR` buy-and-burn).
- **Asset Roles:** `$NPT` powers L1 gas and `zUSD` vault collateral; `$MTR` (`42,000,000` max supply) powers solver staking/slashing, fee rebates, and Blind Prepaid RPC Vouchers.

---

## 🚀 Quick Start

```bash
# Clone the repository
git clone https://github.com/h3rU89898888/VELUM---Post-Quantum-Dark-Pool-AMM.git
cd VELUM---Post-Quantum-Dark-Pool-AMM

# Build & run unit tests (requires Rust 1.80+ & Triton VM SDK)
cargo build --release
cargo test --workspace
```

---

## 🗺️ Roadmap

- **Phase 1 (Q1–Q2 2027):** Triton VM TASM circuits, `SingleProof` batch benchmarks, and closed testnet.
- **Phase 2 (Q3 2027):** Mutator Sentinel RPC integration, `$MTR` Blind Prepaid Vouchers, and mobile light-wallet SDK (`<150 MB` RAM).
- **Phase 3 (Q4 2027):** `zUSD` private UTXO vaults, incentivized beta, and independent TASM circuit audits.
- **Phase 4 (Q1 2028):** Velum Mainnet launch on Neptune Cash (`NPT/zUSD`, `MTR/NPT`) with permissionless solver staking.

---

## 📚 Documentation & License

- **White Paper:** [`White Paper.md`](White%20Paper.md) (*Complete Protocol White Paper, Version 1.0, December 2026*)
- **Neptune Cash:** [neptune.cash](https://neptune.cash/)
- **License:** [Apache-2.0](LICENSE)
