# Velum Core & SingleProof Batch Proving Benchmarks

This document outlines the latency measurements for **Velum's** off-chain ZK-Solver batch matcher, Triton VM (TASM) limb verification, and projected recursive `SingleProof` zk-STARK proving budgets across batch sizes of `1`, `5`, `10`, and `25` intents.

## 1. Reference Environment & Hardware Baseline

- **Target Architecture:** `x86_64` Linux (GitHub Actions Ubuntu Runner / Triton Forger Reference Node)
- **Recommended Prover Hardware:** 16-Core CPU (AVX-512), 64 GB RAM (or GPU-accelerated NTT/Merkle hashing)
- **Light Wallet Client Target:** `< 150 MB RAM` (zero local proving; delegates `SingleProof` generation to Triton Forgers via `$MTR` Blind Prepaid Vouchers)
- **Neptune Cash Block Target:** ~60 seconds per block (`SingleProof` batch target: **5–30 seconds**)

## 2. Batch Settlement & TASM Verification Matrix

Run the reproducible benchmark harness locally or in CI via:

```bash
cargo bench --workspace
