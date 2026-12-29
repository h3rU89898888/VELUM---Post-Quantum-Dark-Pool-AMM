use std::hint::black_box;
use std::time::Instant;

use velum_core::solver::compute_batch_settlement;
use velum_core::tasm_pool_type::execute_tasm_pool_batch_swap;
use velum_core::types::{Digest, PoolTier, ShieldedPoolState, SwapIntent};

fn make_digest(seed: u64) -> Digest {
    [
        seed,
        seed.wrapping_mul(31),
        seed.wrapping_mul(131),
        seed.wrapping_mul(1313),
        seed.wrapping_mul(13131),
    ]
}

fn generate_batch_intents(batch_size: usize) -> Vec<SwapIntent> {
    (0..batch_size)
        .map(|idx| {
            let seed = (idx as u64) + 1;
            SwapIntent {
                intent_id: make_digest(seed),
                owner_commitment: make_digest(seed + 10_000),
                amount_in_x: 10_000,
                min_amount_out_y: 8_500,
                expiry_block: 10_000,
                mtr_voucher_nullifier: make_digest(seed + 50_000),
            }
        })
        .collect()
}

fn main() {
    let batch_sizes = [1usize, 5, 10, 25];
    let iterations = 500u32;

    let pool = ShieldedPoolState {
        reserve_x: 10_000_000,
        reserve_y: 10_000_000,
        total_lp_shares: 10_000_000,
        tier: PoolTier::Volatile,
    };

    println!("=========================================================================");
    println!(" Velum Core — ZK-Solver & TASM Limb Verification Benchmark Matrix");
    println!("=========================================================================");
    println!(
        "{:<12} | {:<18} | {:<20} | {:<14}",
        "Batch Size", "Solver Avg (µs)", "TASM Verify Avg (µs)", "Throughput"
    );
    println!("-------------------------------------------------------------------------");

    for &size in &batch_sizes {
        let intents = generate_batch_intents(size);

        // Warm-up pass
        let warmup = compute_batch_settlement(&pool, &intents, 500)
            .expect("warmup batch settlement failed");
        execute_tasm_pool_batch_swap(
            &pool,
            &warmup.new_pool_state,
            &warmup.accepted_intents,
            &warmup.settled_outputs,
            500,
        )
        .expect("warmup TASM execution failed");

        // Measure ZK-Solver batch matching latency
        let start_solver = Instant::now();
        for _ in 0..iterations {
            let res = compute_batch_settlement(
                black_box(&pool),
                black_box(&intents),
                black_box(500),
            )
            .expect("solver benchmark iteration failed");
            black_box(res);
        }
        let solver_total_us = start_solver.elapsed().as_micros();
        let solver_avg_us = (solver_total_us as f64) / (iterations as f64);

        // Measure TASM Pool Type & Intent Lock limb verification latency
        let start_tasm = Instant::now();
        for _ in 0..iterations {
            execute_tasm_pool_batch_swap(
                black_box(&pool),
                black_box(&warmup.new_pool_state),
                black_box(&warmup.accepted_intents),
                black_box(&warmup.settled_outputs),
                black_box(500),
            )
            .expect("TASM verification iteration failed");
        }
        let tasm_total_us = start_tasm.elapsed().as_micros();
        let tasm_avg_us = (tasm_total_us as f64) / (iterations as f64);

        let batches_per_sec = 1_000_000.0 / (solver_avg_us + tasm_avg_us);

        println!(
            "{:<12} | {:<18.2} | {:<20.2} | {:<10.0} b/s",
            format!("{} intents", size),
            solver_avg_us,
            tasm_avg_us,
            batches_per_sec
        );
    }

    println!("=========================================================================");
}
