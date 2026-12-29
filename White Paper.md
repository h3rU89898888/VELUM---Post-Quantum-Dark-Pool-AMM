# VELUM: The Post-Quantum Dark Pool AMM

**Complete Protocol White Paper • Version 1.0 • December 2026**

> **A native, intent-based Automated Market Maker built on Neptune Cash that eliminates Maximal Extractable Value (MEV), shields liquidity pool reserves via recursive zk-STARK proofs, anchors ecosystem stability through `zUSD`, and delivers frictionless mobile light-wallet execution through the Mutator Infrastructure Program (`$MRT`).**

---

## Table of Contents

- [Executive Summary](#executive-summary)
- [Section 01 | The Burning Platform: Why Contemporary DeFi Is Broken](#section-01--the-burning-platform-why-contemporary-defi-is-broken)
  - [1.1 Understanding Predatory MEV in Plain Terms](#11-understanding-predatory-mev-in-plain-terms)
  - [1.2 Empirical Evidence: The Multi-Billion Dollar Invisible Tax](#12-empirical-evidence-the-multi-billion-dollar-invisible-tax)
  - [1.3 Emerging Threats: Autonomous AI-MEV & Quantum Decryption](#13-emerging-threats-autonomous-ai-mev--quantum-decryption)
- [Section 02 | Technical Architecture, Tech Stack & Pricing Formula](#section-02--technical-architecture-tech-stack--pricing-formula)
  - [2.1 End-to-End Velum Technology Stack](#21-end-to-end-velum-technology-stack)
  - [2.2 Performance & Finality Profile](#22-performance--finality-profile)
  - [2.3 The Shielded Constant Product Formula](#23-the-shielded-constant-product-formula)
  - [2.4 Competitive Positioning Against Contemporary DEXs](#24-competitive-positioning-against-contemporary-dexs)
- [Section 03 | Initial Smart Contract Design on Triton VM](#section-03--initial-smart-contract-design-on-triton-vm)
  - [3.1 Triton VM Invariant & Batch Settlement Blueprint (Rust / TASM Spec)](#31-triton-vm-invariant--batch-settlement-blueprint-rust--tasm-spec)
- [Section 04 | Tokenomics & Swap Fee Architecture](#section-04--tokenomics--swap-fee-architecture)
  - [4.1 Asset Roles Within Velum](#41-asset-roles-within-velum)
  - [4.2 Dynamic Swap Fee Tiers & Revenue Allocation](#42-dynamic-swap-fee-tiers--revenue-allocation)
- [Section 05 | Mobile Light-Wallet Infrastructure & Mutator Integration](#section-05--mobile-light-wallet-infrastructure--mutator-integration)
  - [5.1 Integration with the Mutator Infrastructure Program](#51-integration-with-the-mutator-infrastructure-program)
  - [5.2 End-to-End Mobile Light-Wallet Swap Workflow](#52-end-to-end-mobile-light-wallet-swap-workflow)
- [Section 06 | Velum Development Roadmap](#section-06--velum-development-roadmap)
- [Section 07 | Citations & References](#section-07--citations--references)

---

## Executive Summary

Contemporary decentralized exchanges (DEXs)—from Uniswap and Curve to high-speed order books like Hyperliquid, Lighter, and Aster—expose user intent, account balances, or cryptographic keys on public ledgers. This radical transparency acts as an invisible tax on traders through predatory MEV bots and exposes long-term liquidity to future quantum decryption.

**Velum** draws a cryptographic curtain (Latin: *Velum*) over decentralized liquidity. By executing **Shielded Constant Product** math inside Neptune Cash's **Mutator Set**, enforcing invariant rules via **Triton VM** smart contracts, and delegating heavy zk-STARK batch proving to **Mutator Sentinels** and **Triton Forgers**, Velum brings institutional-grade dark pool privacy to everyday desktop and mobile wallets.

---

## Section 01 | The Burning Platform: Why Contemporary DeFi Is Broken

Decentralized Finance promised open, fair, and permissionless financial markets. In practice, however, almost every modern DEX operates on a transparent public waiting room (mempool) and pre-quantum elliptic curve cryptography (ECDSA) [[1]](#ref-1), [[2]](#ref-2). When every pending trade is broadcast to the world before settlement, sophisticated predators exploit ordinary users before their transactions are even confirmed.

### 1.1 Understanding Predatory MEV in Plain Terms

**Maximal Extractable Value (MEV)** occurs when block builders, validators, or automated bots reorder, insert, or censor transactions inside a block to extract risk-free profit from regular traders [[1]](#ref-1), [[8]](#ref-8). Two specific attacks account for the vast majority of retail losses:

* **Front-Running (Cutting in Line):** Imagine walking into a currency exchange counter to buy a rare coin for `$100`. Before you reach the teller, a high-speed runner overhears your order, sprints ahead of you, buys the last coin at `$100`, and immediately resells it to you at `$103`. On public blockchains, MEV bots monitor the mempool, copy profitable trades, and pay higher gas fees so validators execute their transaction first [[2]](#ref-2).
* **Sandwich Attacks (The Digital Trap):** This is the most destructive form of MEV on AMMs like Uniswap and Raydium [[1]](#ref-1), [[6]](#ref-6). Suppose you submit a swap to buy `$10,000` worth of Token A with a `3%` slippage tolerance. A bot spots your pending transaction and traps it between two of its own trades:
  1. **Front-run Buy:** The bot buys `$50,000` of Token A milliseconds before you, artificially pushing the price up by `2.8%`.
  2. **Victim Execution:** Your swap executes at the inflated price, giving you `2.8%` fewer tokens.
  3. **Back-run Sell:** Milliseconds after your trade pushes the price slightly higher, the bot dumps all its Token A for an instant, risk-free profit paid directly out of your pocket [[1]](#ref-1), [[2]](#ref-2).

### 1.2 Empirical Evidence: The Multi-Billion Dollar Invisible Tax

On-chain forensic investigations from CoW DAO, EigenPhi, Bitquery, and Chainalysis prove that MEV is no longer an edge-case anomaly—it has industrialized into a systemic drain on DeFi capital:

| Metric / Ecosystem | Empirical Data | Operational Impact & Source |
| :--- | :--- | :--- |
| **Cumulative Ethereum MEV** | `> $1.30 Billion` extracted | Over `$1M` drained weekly; `>50%` stems from front-running and sandwich attacks [[1]](#ref-1), [[2]](#ref-2). |
| **Q1 2026 DeFi Sandwich Drain** | `$180.0 Million` in 90 days | Extracted from DeFi traders in Q1 2026 alone (vs. `$95M` from arbitrage) [[3]](#ref-3). |
| **Solana Retail Sandwich Wave** | `6.85 Million` attacks (11 mos) | `2,545` bots hit `2.15M` wallets (`$29.7M` drained); daily attacks surged `15x` to `51,900/day` by Sept 2026 [[6]](#ref-6). |
| **Single Predator Monopoly** | `117,007 ETH` (`~$295M`) | One bot (`jaredfromsubway.eth`) drove `~70%` of monthly Ethereum sandwich volume before losing `$7.5M` to a counter-MEV honeypot in June 2026 [[4]](#ref-4), [[5]](#ref-5). |
| **Stable & Institutional Pools** | `~12%` hit stable swaps | `38%` of sandwich attacks target low-volatility pools; even the Ethereum Foundation lost `$9,100` on a `1,700 ETH` sale [[4]](#ref-4), [[9]](#ref-9). |

### 1.3 Emerging Threats: Autonomous AI-MEV & Quantum Decryption

* **Autonomous AI-MEV Agents:** Legacy MEV bots follow static rules triggered after a transaction enters the mempool. Modern deep-learning and reinforcement-learning agents analyze on-chain wallet graphs, cross-chain bridge latency, and liquidity depth to predict large swaps before users even sign them—executing multi-block, cross-chain traps that conventional private RPCs cannot stop [[7]](#ref-7), [[8]](#ref-8).
* **Post-Quantum Vulnerability (*"Harvest Now, Decrypt Later"*):** High-speed CLOB DEXs (Hyperliquid, Lighter) and hybrid venues (Aster) rely on elliptic curve signatures (ECDSA) or zk-SNARKs requiring trusted setups [[10]](#ref-10). Adversaries can archive public ledger histories today and decrypt private keys or expose historical positions once fault-tolerant quantum computers mature.

---

## Section 02 | Technical Architecture, Tech Stack & Pricing Formula

Velum eliminates MEV and quantum risk at the cryptographic root. Built natively on **Neptune Cash** [[10]](#ref-10), Velum operates on a privacy-preserving UTXO model governed by the **Mutator Set** and verified via transparent, post-quantum **zk-STARK** proofs on **Triton VM**.

### 2.1 End-to-End Velum Technology Stack

Each layer of the Velum stack plays a distinct cryptographic or operational role to guarantee end-to-end privacy, sub-second UX responsiveness, and post-quantum security:

| Stack Layer | Core Technology | Role & Operational Mechanism |
| :--- | :--- | :--- |
| **Layer-1 Settlement & State Privacy** | **Neptune Cash & Mutator Set** | Stores pool reserves and user balances as encrypted UTXOs. The Mutator Set proves UTXO membership and prevents double-spending via cryptographic removal records without revealing total supply distribution or account links [[10]](#ref-10). |
| **Smart Contract Execution Engine** | **Triton VM & TASM (Triton Assembly)** | A STARK-native virtual machine executing Velum's invariant verification scripts (`Lock Scripts` & `Type Scripts`). Every state transition generates a transparent, post-quantum proof with zero trusted setup [[10]](#ref-10). |
| **Batch Matching & Clearing Engine** | **ZK-Solver Network (Rust / MPC)** | Aggregates encrypted user swap intents within a batch window, calculates a single **Uniform Clearing Price** across all matched orders, and eliminates intra-block front-running. |
| **Delegated Proving Layer** | **Triton Forgers (GPU / High-RAM Clusters)** | Offloads heavy recursive zk-STARK proof generation (`SingleProof` aggregation) from light mobile clients into parallelized server clusters while preserving strict non-custodial security. |
| **Light-Wallet Data & Indexing Layer** | **Mutator Sentinels (`--utxo-index` RPC)** | Runs full `neptune-core` nodes with `--utxo-index` behind TLS proxies, serving encrypted Bloom-filtered Mutator Set updates to mobile wallets without exposing user spending keys. |
| **Stable Liquidity Anchor** | **`zUSD` Private Vaults** | Over-collateralized, time-locked UTXO vaults minting a censorship-resistant private stablecoin so traders can hedge volatility without bridging out to public chains. |

### 2.2 Performance & Finality Profile

| Execution Stage | Target Latency | Execution Environment & Guarantee |
| :--- | :--- | :--- |
| **1. Local Intent Construction** | `< 1 second` | Mobile or desktop light wallet (`<150 MB` RAM); signs spending authorization locally. |
| **2. Off-Chain Batch Matching** | `1 – 3 seconds` | ZK-Solver Network; locks Uniform Clearing Price (Soft Finality / UX confirmation). |
| **3. Recursive STARK Proving** | `5 – 30 seconds` | Triton Forger worker cluster; generates `SingleProof` zk-STARK for the entire batch. |
| **4. Layer-1 Hard Finality** | `~9.8 minutes` | Neptune Cash Layer-1 block (`~588.7s`); zero-confirmation **Transaction Chaining** allows immediate reuse of swapped UTXOs [[10]](#ref-10). |

### 2.3 The Shielded Constant Product Formula

Classic AMMs compute prices using public reserve balances ($x \cdot y = k$). Because Neptune Cash conceals all UTXO values inside the Mutator Set, Velum evaluates the invariant inside a zero-knowledge arithmetic circuit:

```math
(X_{	ext{old}} + \Delta x \cdot (1 - \phi)) \cdot (Y_{	ext{old}} - \Delta y) \ge k = X_{	ext{old}} \cdot Y_{	ext{old}}
```

* **`X_old`, `Y_old`:** Encrypted pool reserve UTXOs inside the Mutator Set (hidden from public view).
* **`Δx`, `Δy`:** Aggregated net batch input and output amounts across matched user intents.
* **`φ` (Phi):** Protocol swap fee tier (default `0.30%`, retained inside the pool / split to fee vaults).
* **STARK Proof:** Verifies that $X_{	ext{new}} \cdot Y_{	ext{new}} \ge k$, every user receives $\Delta y_i \ge \Delta y_{	ext{min}}$, and zero inflation occurs.

### 2.4 Competitive Positioning Against Contemporary DEXs

| Protocol | Execution Engine | Privacy Level | MEV Defense | Cryptographic Security |
| :--- | :--- | :--- | :--- | :--- |
| **Uniswap v4** | CLMM + Hooks (EVM) | Public ledger & LP ticks | Vulnerable to JIT & sandwich | ECDSA (Pre-quantum) |
| **Hyperliquid** | On-Chain CLOB (HyperBFT) | Fully transparent positions | Speed-based; whale tracking open | ECDSA / BFT (Pre-quantum) |
| **Lighter** | ZK-Rollup CLOB (Ethereum) | Verifiable order book, public state | Prevents sequencer reordering | zk-SNARK (Pre-quantum) |
| **Aster** | Hybrid CLOB + Oracle AMM | Partial (Hidden Orders only) | Protects resting limit orders | ZK + External Oracles |
| **Velum** | **Shielded AMM + ZK-Solver Batch** | **Total privacy (UTXO Mutator Set)** | **100% immune (blind mempool)** | **Post-Quantum zk-STARK** |

---

## Section 03 | Initial Smart Contract Design on Triton VM

Unlike Ethereum's account-based Solidity contracts—which mutate global storage slots—Neptune Cash enforces programmable logic through **UTXO Lock Scripts** and **Type Scripts** compiled to **Triton Assembly (TASM)** and executed inside **Triton VM** [[10]](#ref-10). A Velum liquidity pool is represented as a specialized State UTXO governed by two cooperating scripts:

* **Velum Pool Type Script (Invariant Enforcer):** Governs how a Pool UTXO may be consumed and recreated. Whenever a ZK-Solver submits a batch swap, Triton VM executes this script to verify that the Shielded Constant Product inequality holds, fee splits match protocol rules, and every individual user's minimum output constraint ($\Delta y_{	ext{min}}$) is satisfied.
* **Intent Lock Script (Non-Custodial Escrow):** Locks a user's input UTXO so that it can only be spent either:
  1. Atomically inside a valid Velum batch that delivers at least $\Delta y_{	ext{min}}$ to the user's stealth address, or
  2. Reclaimed by the user's private spending key after an expiration block height.

### 3.1 Triton VM Invariant & Batch Settlement Blueprint (Rust / TASM Spec)

The following architectural specification defines the core state transition predicates enforced inside Triton VM during a Velum batch settlement:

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

    // 2. Enforce Shielded Constant Product Invariant with Fee Retention (70% LP / 20% Solver / 10% Treasury)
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

## Section 04 | Tokenomics & Swap Fee Architecture

Velum is engineered to reinforce—never cannibalize—the native monetary utility of **Neptune Cash (`$NPT`)** and the ecosystem coordination utility of **The Mutator (`$MRT`)**. Rather than launching a redundant inflationary farm token, Velum uses a dual-asset utility structure anchored by real protocol fee revenue.

### 4.1 Asset Roles Within Velum

* **Neptune Cash (`$NPT`) — Base Settlement & Layer-1 Gas:** Used exclusively for Layer-1 block inclusion fees, miner rewards, and primary collateral backing for `zUSD` vaults [[10]](#ref-10).
* **The Mutator (`$MRT`) — Infrastructure Staking, Fee Rebates & Governance:** Capped at `42,000,000` coins, `$MRT` serves as the operational fuel for Velum's off-chain execution layer. ZK-Solvers and Delegated Provers stake `$MRT` as slashing collateral to guarantee honest batch settlement, while traders holding or staking `$MRT` receive tiered swap fee discounts and priority batch routing.
* **Velum LP Shares (Shielded UTXO Receipts):** Liquidity providers receive encrypted UTXO ownership commitments representing their proportional share of pool reserves and accumulated swap fees, transferable or redeemable privately without revealing wallet balances.

### 4.2 Dynamic Swap Fee Tiers & Revenue Allocation

Velum applies a **`0.30%` (`30 bps`)** standard swap fee on volatile pairs (e.g., `NPT/zUSD`, `MRT/NPT`) and a **`0.05%` (`5 bps`)** fee on stable-to-stable pairs. Every collected swap fee is deterministically split inside the Triton VM batch settlement circuit:

| Fee Recipient | Share (%) | Effective Rate (30 bps) | Economic Purpose & Alignment |
| :--- | :---: | :---: | :--- |
| **Liquidity Providers (LPs)** | `70.0%` | `21.0 bps` (`0.210%`) | Compounds directly into shielded pool reserves to reward capital depth and offset impermanent loss. |
| **ZK-Solvers & Triton Forgers** | `20.0%` | `6.0 bps` (`0.060%`) | Pays for off-chain batch matching and heavy zk-STARK proof generation on Triton VM. |
| **Velum Protocol Treasury & Burn** | `10.0%` | `3.0 bps` (`0.030%`) | `5%` funds open-source security audits/grants; `5%` buys back and permanently burns `$MRT`. |

---

## Section 05 | Mobile Light-Wallet Infrastructure & Mutator Integration

A critical engineering challenge on Neptune Cash is client-side resource intensity: scanning a Mutator Set blockchain requires a full node running with `--utxo-index`, and generating a recursive zk-STARK proof locally demands substantial RAM and CPU power—exceeding the hardware limits of standard smartphones. To make Velum accessible via mobile light wallets without compromising self-custody, Velum integrates natively with the **Mutator Infrastructure Program (`$MRT`)**.

### 5.1 Integration with the Mutator Infrastructure Program

| Infrastructure Role | Technical Function in Velum | Privacy Guarantee & Incentive |
| :--- | :--- | :--- |
| **Mutator Sentinels**<br>*(Public `--utxo-index` RPC Nodes)* | Maintain synchronized `neptune-core` nodes with `--utxo-index` enabled behind TLS/HTTPS proxies. Serve encrypted Mutator Set membership proofs and pool state commitments to mobile light wallets. | **Zero-Knowledge Viewing:** Wallets query membership updates using randomized filters without revealing spending keys. Paid via `$MRT` micro-vouchers and swap fee rebates. |
| **Triton Forgers**<br>*(Delegated Prover Workers & ZK-Solvers)* | Operate high-RAM Rust/Triton VM worker clusters. Receive unsigned `ProofCollection` intents from mobile wallets, match Velum batches, and compute the heavy recursive `SingleProof` zk-STARKs. | **Non-Custodial Delegation:** Forgers cannot alter recipient addresses or steal funds because spending authorization remains locked by the user's local signature. Earn `20%` of Velum swap fees + `$MRT`. |

### 5.2 End-to-End Mobile Light-Wallet Swap Workflow

1. **Step 1 — Encrypted State Sync (Mutator Sentinel):** The mobile wallet connects to an incentivized Mutator Sentinel RPC node to fetch the latest Mutator Set accumulator root and verify that the user's input UTXO is unspent.
2. **Step 2 — Lightweight Local Intent Signing (Mobile Device):** Using minimal RAM (`<150 MB`), the mobile wallet constructs a swap Intent (input UTXO, minimum `zUSD`/`NPT` output, and fee allocation) and signs the authorization locally. Private spending keys never leave the phone.
3. **Step 3 — Blind Prepaid Voucher Attachment:** To prevent IP or account correlation when paying for RPC and proving bandwidth, the wallet attaches a cryptographic **Blind Prepaid Voucher** denominated in `$MRT`.
4. **Step 4 — Batch Matching & STARK Forging (Triton Forger):** The signed `ProofCollection` is routed to a Triton Forger node, which matches the intent inside Velum's dark-pool batch, computes the Shielded Constant Product clearing price, and generates the post-quantum zk-STARK proof in `5–30 seconds`.
5. **Step 5 — Layer-1 Settlement & Instant Chaining:** The Forger broadcasts the aggregated `SingleProof` transaction to Neptune Cash. The mobile wallet immediately recognizes the soft-confirmed output UTXO via **Transaction Chaining** [[10]](#ref-10) and updates the user's shielded balance.

---

## Section 06 | Velum Development Roadmap

Velum follows a phased, security-first engineering roadmap aligned with Neptune Cash's Layer-1 upgrades and the rollout of the Mutator Infrastructure Program:

| Phase & Timeline | Milestone Title | Key Deliverables & Technical Objectives |
| :--- | :--- | :--- |
| **Phase 1**<br>*Q1 – Q2 2027* | **Triton VM Circuits & Local Testnet** | • Implement Velum Pool Type Script and Intent Lock Script in TASM.<br>• Benchmark `SingleProof` batch proving latency on Triton VM for `10`, `50`, and `100` concurrent swaps.<br>• Deploy closed testnet with single-node ZK-Solver. |
| **Phase 2**<br>*Q3 2027* | **Mutator Infrastructure & Light-Wallet SDK** | • Integrate Velum RPC queries into Mutator Sentinels (`--utxo-index` nodes).<br>• Launch Blind Prepaid Voucher (`$MRT`) payment channel for delegated proving.<br>• Release mobile light-wallet SDK (Android/iOS) supporting `<150 MB` RAM intent signing. |
| **Phase 3**<br>*Q4 2027* | **`zUSD` Private Vaults & Incentivized Beta** | • Deploy over-collateralized `zUSD` time-locked UTXO vaults on Neptune testnet.<br>• Open incentivized liquidity mining and ZK-Solver stress-testing.<br>• Complete independent cryptographic and TASM circuit security audits. |
| **Phase 4**<br>*Q1 2028* | **Velum Mainnet & Decentralized Solver Mesh** | • Launch Velum Mainnet on Neptune Cash with `NPT/zUSD` and `MRT/NPT` pools.<br>• Activate permissionless `$MRT` staking and slashing for Triton Forgers and ZK-Solvers.<br>• Enable automated `70/20/10` fee splitting and on-chain `$MRT` buy-and-burn. |

---

## Section 07 | Citations & References

* <a id="ref-1"></a>**[1]** CoW DAO Research. (2026). *DeFi Sandwich Attacks Explained: Cumulative Ethereum MEV Extraction ($1.3B+) and Weekly AMM Drain*. CoW Protocol Learn. [https://cow.fi/learn/what-is-a-sandwich-attack-and-how-can-you-protect-yourself](https://cow.fi/learn/what-is-a-sandwich-attack-and-how-can-you-protect-yourself)
* <a id="ref-2"></a>**[2]** Smart Contracts Hacking. (2026). *Frontrunning & Sandwich Attacks in Decentralized Exchanges: Historical MEV Breakdown*. [https://smartcontractshacking.com/attacks/frontrunning-attacks](https://smartcontractshacking.com/attacks/frontrunning-attacks)
* <a id="ref-3"></a>**[3]** OneBullEx Research. (2026). *Flashbots Splits 2026 MEV Market into Three Ordering Tools as Sandwich Attacks Drain $180M in Q1 2026*. [https://www.onebullex.com/news/articles/flashbots-splits-2026-mev-market-into-three-ordering-tools-as-sandwich-attacks-drain-180m](https://www.onebullex.com/news/articles/flashbots-splits-2026-mev-market-into-three-ordering-tools-as-sandwich-attacks-drain-180m)
* <a id="ref-4"></a>**[4]** EigenPhi & Cointelegraph Analytics. (2026). *Exclusive Data from EigenPhi on Ethereum Sandwich Attacks, Low-Volatility Pool Targeting, and jaredfromsubway.eth Market Share*. TradingView / Cointelegraph. [https://www.tradingview.com/news/cointelegraph:fa12ba092094b:0-exclusive-data-from-eigenphi-reveals-that-sandwich-attacks-on-ethereum-have-waned/](https://www.tradingview.com/news/cointelegraph:fa12ba092094b:0-exclusive-data-from-eigenphi-reveals-that-sandwich-attacks-on-ethereum-have-waned/)
* <a id="ref-5"></a>**[5]** Chainalysis & Blockaid Security Research. (2026, June). *The Predator Becomes the Prey: How a Counter-MEV Honeypot Drained $7.5M from jaredfromsubway.eth (117,007 ETH Cumulative Extraction)*. [https://www.chainalysis.com/blog/sandwich-attack-jaredfromsubway-hack/](https://www.chainalysis.com/blog/sandwich-attack-jaredfromsubway-hack/)
* <a id="ref-6"></a>**[6]** Bitquery Forensic Investigations. (2026, October). *Solana Sandwich Bots Took $29.7M Across 6.85 Million Attacks Targeting 2.15 Million Wallets (Oct 2025 – Oct 2026)*. [https://bitquery.io/investigations/solana-sandwich-attacks](https://bitquery.io/investigations/solana-sandwich-attacks)
* <a id="ref-7"></a>**[7]** ETH Zurich, University of Lisbon, Flashbots & Category Labs. (2026, September). *Protected-Flow Sandwiches: Empirical Analysis of 28 Million Application and Validator-Level Sandwich Attacks on Transparent Ledgers*.
* <a id="ref-8"></a>**[8]** ArXiv Quantitative Finance. (2025/2026). *The Marginal Effects of Ethereum Network MEV Transactions on User Gas Costs and Block Builder Revenue (arXiv:2508.04003)*. [https://arxiv.org/html/2508.04003v1](https://arxiv.org/html/2508.04003v1)
* <a id="ref-9"></a>**[9]** EigenPhi Research. (2025). *Flash-Loan-Enabled Sandwich Attack Analysis Against the Ethereum Foundation's 1,700 ETH Sale ($9,100 Single-Trade Loss)*. [https://medium.com/@eigenphi/the-flash-loan-enabled-sandwich-attack-against-ethereum-foundations-1-7k-eth-sale-and-raked-9-1k-27d0ae465019](https://medium.com/@eigenphi/the-flash-loan-enabled-sandwich-attack-against-ethereum-foundations-1-7k-eth-sale-and-raked-9-1k-27d0ae465019)
* <a id="ref-10"></a>**[10]** Neptune Cash Protocol Specification. (2026). *Post-Quantum Layer-1 Privacy Architecture: Mutator Set UTXO Accumulator, Triton VM, Recursive zk-STARK Aggregation, and Transaction Chaining*. [https://neptune.cash/](https://neptune.cash/)
