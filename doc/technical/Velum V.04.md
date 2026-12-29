# VELUM

## The Post Quantum Dark Pool

**Release:** MVP v0.4  
**Status:** Approved prototype baseline · Simulation only  
**Technology:** Standalone HTML, CSS, and JavaScript  
**Target ecosystem:** Neptune Cash (future research and integration; **not implemented**)

> [!IMPORTANT]
> VELUM v0.4 is an **offline educational prototype**, not a production decentralized exchange. It does not handle real assets, connect to Neptune Cash, generate zk-STARK proofs, provide cryptographic privacy, or establish post-quantum security or MEV immunity.

## 1. Project Overview

VELUM explores an intent-based, privacy-oriented automated market maker (AMM). The v0.4 prototype demonstrates how a trader could submit simulated swap intents, group them into batches, calculate a uniform clearing price within each liquidity pool, and compare illustrative execution outcomes against a conventional AMM and a sandwich-attack scenario.

The approved application title is **The Post Quantum Dark Pool**. The title describes the project's long-term vision, not a security property implemented in this release.

## 2. Features

| Module | v0.4 capability |
| --- | --- |
| Multi-pool AMM | Simulated NPT/zUSD and MRT/zUSD liquidity pools |
| Bidirectional swaps | NPT ↔ zUSD and MRT ↔ zUSD |
| Private Intent Pool | Queue intents and mask details in a public-facing demonstration view |
| Reserved balances | Reserve demo funds while an intent is queued |
| Uniform Clearing Price | One simulated clearing price per pool for accepted orders in both directions |
| Batch Explorer | Review accepted/rejected intents and pool-level clearing prices |
| Fee accounting | 0.30% swap fee, allocated 70% LP / 20% solver / 10% treasury |
| MEV Attack Simulator | Compare normal AMM, illustrative sandwich, and VELUM batch scenarios |
| Admin & Tests | Generate 10, 50, or 100 synthetic intents and run basic math checks |
| Persistence | Browser-local `localStorage`; no backend database |

## 3. Initial Simulation Parameters

| Parameter | NPT/zUSD | MRT/zUSD |
| --- | ---: | ---: |
| Base reserve | 10,000 NPT | 20,000 MRT |
| zUSD reserve | 100,000 zUSD | 40,000 zUSD |
| Initial spot price | 10 zUSD/NPT | 2 zUSD/MRT |
| Swap fee | 0.30% | 0.30% |

Initial demo balances: **1,000 NPT**, **2,000 MRT**, and **10,000 zUSD**. All prices and balances are synthetic and are not live market data.

## 4. Run Locally

1. Download or clone this repository.
2. Locate `app/index.html` (or the original `VELUM_MVP_v0.4_MEV_Simulator.html` if the repository has not yet been reorganized).
3. Double-click the HTML file, or open it in **Microsoft Edge** or **Google Chrome**.
4. Use the **Trade & Intent**, **Private Intent Pool**, **Batch Explorer**, **MEV Attack Simulator**, and **Admin & Tests** tabs.

No Replit subscription, Node.js installation, wallet, API key, or internet connection is required for local use.

### Quick demonstration

1. In **Trade & Intent**, choose **NPT → zUSD**, enter an amount, and select a slippage tolerance.
2. Select **Submit Private Intent**.
3. In **Private Intent Pool**, compare the masked view with the owner view.
4. In **Batch Explorer**, select **Run Batch Settlement** and review the uniform clearing price.
5. In **MEV Attack Simulator**, compare the normal AMM, sandwich, and VELUM batch outputs.
6. In **Admin & Tests**, generate synthetic intents and run the math checks.

## 5. Mathematical Model

### Constant-product quote

For input reserve $R_{in}$, output reserve $R_{out}$, input amount $a$, and fee $f=0.003$:

$$
 a_{effective}=a(1-f)
$$

$$
 output=\frac{R_{out}a_{effective}}{R_{in}+a_{effective}}
$$

The protocol's 0.30% fee is allocated **70% to liquidity providers**, **20% to solver**, and **10% to treasury**. LP fees remain in the simulated pool; solver and treasury shares are accounted separately.

### Uniform batch clearing

For each pool, let $X$ be base reserves, $Y$ be zUSD reserves, $A$ be aggregate base input, $B$ be aggregate zUSD input, and $P$ be the clearing price in zUSD per base token.

$$
X_{new}=X+A(1-0.3f)-\frac{B(1-f)}{P}
$$

$$
Y_{new}=Y+B(1-0.3f)-A(1-f)P
$$

The simulator searches for an invariant-feasible price, checks that each accepted intent meets its minimum output, and recomputes when intents are rejected. **This is a simplified experimental algorithm, not a formally verified optimal batch auction.**

> [!NOTE]
> The implementation uses JavaScript floating-point arithmetic. Production financial settlement would require deterministic fixed-point/integer accounting, comprehensive reconciliation, and independent audits.

## 6. MEV Comparison

The MEV simulator starts each scenario from identical pool reserves:

- **Normal AMM:** The victim buys the base asset without an attacker.
- **Illustrative sandwich:** An attacker buys before the victim and sells the acquired base asset afterward.
- **VELUM batch:** A simulated uniform-price batch includes the victim and an optional counterparty sell intent.

Reported metrics include victim output, simulated victim loss, attacker gross P&L, and batch improvement relative to the sandwich scenario. The comparison excludes gas costs, failed execution, competing bots, and several market constraints. The optional batch counterparty makes scenarios economically different; results **must not** be presented as proof of MEV immunity.

## 7. Proposed Repository Layout

```text
VELUM---Post-Quantum-Dark-Pool-AMM/
├── README.md
├── CHANGELOG.md
├── ROADMAP.md
├── SECURITY.md
├── app/
│   └── index.html
├── docs/
│   ├── whitepaper/
│   ├── technical/
│   └── specifications/
├── tests/
└── releases/
    └── v0.4/
```

Folders beyond `app/` are proposed organizational targets and need not exist yet. The **HTML file is the executable application**; this Markdown file is its GitHub-readable documentation.

## 8. Development History

| Version | Milestone |
| --- | --- |
| v0.1 | Initial dashboard and AMM simulator |
| v0.2 | Private Intent Pool and batch processing |
| v0.2.1 | MRT/zUSD bidirectional swap support |
| v0.3 | Uniform Clearing Price Engine |
| **v0.4** | **MEV Attack Simulator; approved prototype baseline** |

## 9. Known Limitations and Security

- No real private keys, wallet integration, blockchain settlement, or real token transfers.
- Masked intent information is **not cryptographic confidentiality**.
- No post-quantum cryptography, Triton VM contract, or zk-STARK proof is implemented.
- No server-side authentication, multi-user synchronization, or tamper-evident audit trail.
- Browser `localStorage` can be cleared or modified.
- No independent security audit or comprehensive browser regression testing has been completed.
- **Never use real funds or disclose wallet seed phrases in this prototype.**

## 10. Next Engineering Priorities

1. Replace floating-point accounting with deterministic fixed-point arithmetic and property-based tests.
2. Formally specify clearing, fee conservation, rejection, and fairness rules.
3. Improve MEV scenario parity, stress testing, and analytics.
4. Evaluate actual Neptune Cash / Triton VM integration feasibility.
5. Complete threat modeling and independent review before any testnet or real-value deployment.

## 11. Documentation and Release Management

- Technical baseline: `docs/technical/VELUM_v0.4_Technical_Documentation.docx` (when uploaded).
- Protocol reference: VELUM white paper (when uploaded).
- Suggested GitHub release tag: **`v0.4.0`**.
- Future development should occur on a separate branch; preserve the approved v0.4 artifact.

## Disclaimer

**Simulation only. Not financial advice, a production exchange, a security certification, or a guarantee against MEV.**
