//! Tutorial 02: A Linear Vibrating Plate (Modal Bank + Mallet Pulse).
//!
//! Run with:
//!     cargo run --release -p dora-tutorial --example 02_linear_plate
//!
//! Writes `out/tutorial/02_plate_soft.wav` (4 ms felt mallet) and
//! `out/tutorial/02_plate_hard.wav` (0.3 ms hard beater).

use std::f32::consts::{LN_10, PI};

const SAMPLE_RATE: f32 = 48_000.0;
const LN_1000: f32 = 3.0 * LN_10;
const DAMPING_REF_HZ: f32 = 5_000.0;

struct Mode {
    freq: f32,
    kappa: f32,
    damp: f32,
    strike: f32,
    out_left: f32,
    out_right: f32,
    q: f32,
    d: f32,
}

/// Evaluates the simply-supported rectangular plate eigenfunction sin(mπx)·sin(nπy).
fn mode_shape(m: u32, n: u32, x: f32, y: f32) -> f32 {
    (m as f32 * PI * x).sin() * (n as f32 * PI * y).sin()
}

/// Builds the lowest `count` modes of a rectangular plate with fundamental `f0` and aspect ratio `alpha`.
fn build_plate(
    f0: f32,
    alpha: f32,
    count: usize,
    decay_low_s: f32,
    decay_5k_s: f32,
    strike_pos: (f32, f32),
) -> Vec<Mode> {
    let inv_a2 = 1.0 / (alpha * alpha);
    let norm = 1.0 + inv_a2;

    // Generate candidate (m, n) pairs and sort by frequency.
    let mut candidates = Vec::new();
    for m in 1..=20u32 {
        for n in 1..=20u32 {
            let freq = f0 * ((m * m) as f32 + (n * n) as f32 * inv_a2) / norm;
            if freq < 0.45 * SAMPLE_RATE {
                candidates.push((m, n, freq));
            }
        }
    }
    candidates.sort_by(|a, b| a.2.total_cmp(&b.2));
    candidates.truncate(count);

    let sigma_low = LN_1000 / decay_low_s;
    let sigma_high = LN_1000 / decay_5k_s;

    let pickup_left = (0.23, 0.61);
    let pickup_right = (0.71, 0.33);

    candidates
        .into_iter()
        .map(|(m, n, freq)| {
            let half_angle = (PI * freq / SAMPLE_RATE).sin();
            let kappa = 4.0 * half_angle * half_angle;
            let sigma = sigma_low + (sigma_high - sigma_low) * freq / DAMPING_REF_HZ;
            let damp = 1.0 / (1.0 + sigma / SAMPLE_RATE);
            Mode {
                freq,
                kappa,
                damp,
                strike: mode_shape(m, n, strike_pos.0, strike_pos.1),
                out_left: mode_shape(m, n, pickup_left.0, pickup_left.1),
                out_right: mode_shape(m, n, pickup_right.0, pickup_right.1),
                q: 0.0,
                d: 0.0,
            }
        })
        .collect()
}

fn render_plate(mallet_ms: f32, out_path: &str) {
    let mut modes = build_plate(180.0, 1.37, 48, 8.0, 1.5, (0.37, 0.41));

    if mallet_ms > 1.0 {
        println!("First 8 plate modes (f0 = 180 Hz, alpha = 1.37):");
        for (i, m) in modes.iter().take(8).enumerate() {
            println!(
                "  mode {:2}: {:7.1} Hz (ratio {:5.2}x), strike weight = {:+.3}",
                i,
                m.freq,
                m.freq / modes[0].freq,
                m.strike
            );
        }
    }

    let pulse_len = ((mallet_ms * 1.0e-3 * SAMPLE_RATE).round() as usize).max(2);
    let total_samples = (4.0 * SAMPLE_RATE) as usize;
    let mut left = vec![0.0f32; total_samples];
    let mut right = vec![0.0f32; total_samples];

    for n in 0..total_samples {
        // Raised-sine mallet contact force: F · sin²(π·t/T) for 0 <= t < T.
        let force = if n < pulse_len {
            let s = (PI * n as f32 / pulse_len as f32).sin();
            (s * s) / pulse_len as f32
        } else {
            0.0
        };

        let (mut l, mut r) = (0.0f32, 0.0f32);
        for m in &mut modes {
            let delta = (-m.kappa * m.q + 2.0 * m.d + force * m.strike) * m.damp;
            let next_d = delta - m.d;
            m.q += next_d;
            m.d = next_d;
            l += m.out_left * delta;
            r += m.out_right * delta;
        }
        left[n] = l;
        right[n] = r;
    }

    dora_tutorial::write_wav_stereo(out_path, SAMPLE_RATE as u32, &left, &right)
        .expect("failed to write WAV");
    println!("Wrote {out_path} (mallet = {mallet_ms} ms)");
}

fn main() {
    render_plate(4.0, "out/tutorial/02_plate_soft.wav");
    render_plate(0.3, "out/tutorial/02_plate_hard.wav");
}
