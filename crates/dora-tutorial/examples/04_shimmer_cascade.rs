//! Tutorial 04: Mode Coupling & Shimmer (Delayed High-Frequency Bloom).
//!
//! Run with:
//!     cargo run --release -p dora-tutorial --example 04_shimmer_cascade
//!
//! Adds the cross-mode coupling term γ · u · v to φ(q), where u = Σ a_m q_m
//! and v = Σ c_m q_m are two spatial read-outs on the plate.
//! Writes `out/tutorial/04_shimmer_soft.wav` and `out/tutorial/04_shimmer_hard.wav`,
//! and prints the high-frequency (> 2 kHz) energy over time to show the swell.

use std::f32::consts::{LN_10, PI};

const SAMPLE_RATE: f32 = 48_000.0;
const LN_1000: f32 = 3.0 * LN_10;
const DAMPING_REF_HZ: f32 = 5_000.0;

struct ShimmerPlate {
    freq: Vec<f32>,
    kappa: Vec<f32>,
    damp: Vec<f32>,
    stretch: Vec<f32>,
    couple_a: Vec<f32>,
    couple_c: Vec<f32>,
    strike: Vec<f32>,
    out_left: Vec<f32>,
    out_right: Vec<f32>,

    q: Vec<f32>,
    d: Vec<f32>,
    g: Vec<f32>,
    p: Vec<f32>,
    u: f32,
    v: f32,
    psi: f32,
}

impl ShimmerPlate {
    fn new(f0: f32, alpha: f32, count: usize, tension: f32, shimmer: f32) -> Self {
        let inv_a2 = 1.0 / (alpha * alpha);
        let norm = 1.0 + inv_a2;
        let mut cands = Vec::new();
        for m in 1..=32u32 {
            for n in 1..=32u32 {
                let f = f0 * ((m * m) as f32 + (n * n) as f32 * inv_a2) / norm;
                if f < 14_000.0 && f < 0.45 * SAMPLE_RATE {
                    cands.push((m, n, f));
                }
            }
        }
        cands.sort_by(|a, b| a.2.total_cmp(&b.2));

        // Keep the lowest quarter densely, then thin by log-frequency so we reach > 6 kHz.
        let always = count / 4;
        let mut kept = Vec::with_capacity(count);
        let mut last_log = f32::NEG_INFINITY;
        let step = 0.045;
        for cand in cands {
            let lg = cand.2.ln();
            if kept.len() < always || lg - last_log >= step {
                kept.push(cand);
                last_log = lg;
                if kept.len() >= count {
                    break;
                }
            }
        }

        let base = 2.0 * PI * kept[0].2 / SAMPLE_RATE;
        let sigma_low = LN_1000 / 12.0;
        let sigma_high = LN_1000 / 3.0;
        let n = kept.len();

        let mut plate = Self {
            freq: Vec::with_capacity(n),
            kappa: Vec::with_capacity(n),
            damp: Vec::with_capacity(n),
            stretch: Vec::with_capacity(n),
            couple_a: Vec::with_capacity(n),
            couple_c: Vec::with_capacity(n),
            strike: Vec::with_capacity(n),
            out_left: Vec::with_capacity(n),
            out_right: Vec::with_capacity(n),
            q: vec![0.0; n],
            d: vec![0.0; n],
            g: vec![0.0; n],
            p: vec![0.0; n],
            u: 0.0,
            v: 0.0,
            psi: 0.0,
        };

        for (m, nn, freq) in kept {
            let at = |(x, y): (f32, f32)| (m as f32 * PI * x).sin() * (nn as f32 * PI * y).sin();
            let half = (PI * freq / SAMPLE_RATE).sin();
            let sigma = sigma_low + (sigma_high - sigma_low) * freq / DAMPING_REF_HZ;
            let rel = freq / f0;

            plate.freq.push(freq);
            plate.kappa.push(4.0 * half * half);
            plate.damp.push(1.0 / (1.0 + sigma / SAMPLE_RATE));
            plate.stretch.push(base * tension * rel);
            // Two distinct read-out points: `a` is flat, `c` grows with frequency.
            plate.couple_a.push(at((0.53, 0.47)));
            plate.couple_c.push(at((0.31, 0.71)) * base * 0.5 * shimmer * rel);
            plate.strike.push(at((0.37, 0.41)));
            plate.out_left.push(at((0.23, 0.61)));
            plate.out_right.push(at((0.71, 0.33)));
        }
        plate
    }

    fn step(&mut self, force: f32) -> (f32, f32) {
        let n = self.q.len();
        let (u, v) = (self.u, self.v);

        // Pass 1: predict uncoupled step and gradient g = ∇ψ.
        let (mut g_dot_g, mut g_dot_p) = (0.0f64, 0.0f64);
        for i in 0..n {
            let q = self.q[i];
            let g = self.stretch[i] * q + v * self.couple_a[i] + u * self.couple_c[i];
            let p = (-self.kappa[i] * q + 2.0 * self.d[i] + force * self.strike[i]) * self.damp[i];
            self.g[i] = g;
            self.p[i] = p;
            g_dot_g += (g as f64) * (g as f64) * (self.damp[i] as f64);
            g_dot_p += (g as f64) * (p as f64);
        }

        let c = ((2.0 * self.psi as f64 + g_dot_p) / (1.0 + g_dot_g)) as f32;

        // Pass 2: correct, advance, and accumulate next read-outs (u, v).
        let (mut left, mut right) = (0.0f32, 0.0f32);
        let (mut next_u, mut next_v, mut work) = (0.0f32, 0.0f32, 0.0f64);
        for i in 0..n {
            let delta = self.p[i] - c * self.g[i] * self.damp[i];
            let next_d = delta - self.d[i];
            let new_q = self.q[i] + next_d;
            self.q[i] = new_q;
            self.d[i] = next_d;
            left += self.out_left[i] * delta;
            right += self.out_right[i] * delta;
            work += (self.g[i] as f64) * (delta as f64);
            next_u += self.couple_a[i] * new_q;
            next_v += self.couple_c[i] * new_q;
        }
        self.psi = (self.psi as f64 + work) as f32;
        self.u = next_u;
        self.v = next_v;
        (left, right)
    }

    /// Instantaneous kinetic+potential energy of modes above `cutoff_hz`.
    fn high_band_energy(&self, cutoff_hz: f32) -> f64 {
        let mut sum = 0.0f64;
        for i in 0..self.q.len() {
            if self.freq[i] >= cutoff_hz {
                let (q, d) = (self.q[i] as f64, self.d[i] as f64);
                sum += d * d + (self.kappa[i] as f64) * q * (q - d);
            }
        }
        sum.max(1.0e-30)
    }
}

fn run_strike(label: &str, velocity: f32, shimmer: f32, out_path: &str) {
    let f0 = 62.0;
    let mut plate = ShimmerPlate::new(f0, 1.37, 80, 0.3, shimmer);

    let base = 2.0 * PI * f0 / SAMPLE_RATE;
    let pulse_len = ((4.0e-3 * SAMPLE_RATE).round() as usize).max(2); // soft 4 ms felt mallet
    let strike_scale = 2.0 * base / pulse_len as f32;

    let total_samples = (6.0 * SAMPLE_RATE) as usize;
    let mut left = vec![0.0f32; total_samples];
    let mut right = vec![0.0f32; total_samples];

    println!("\n=== {label} (vel = {velocity}, shimmer = {shimmer}) ===");
    println!("{:>8}  {:>16}", "time (s)", ">2 kHz level (dB)");

    let checkpoints = [0.02f32, 0.10, 0.25, 0.50, 1.00, 2.00];
    let mut next_cp = 0;

    for n in 0..total_samples {
        let force = if n < pulse_len {
            let s = (PI * n as f32 / pulse_len as f32).sin();
            velocity * strike_scale * s * s
        } else {
            0.0
        };
        let (l, r) = plate.step(force);
        left[n] = l;
        right[n] = r;

        if next_cp < checkpoints.len() && n == (checkpoints[next_cp] * SAMPLE_RATE) as usize {
            let db = 10.0 * plate.high_band_energy(2_000.0).log10();
            println!("{:8.2}  {:16.1}", checkpoints[next_cp], db);
            next_cp += 1;
        }
    }

    dora_tutorial::write_wav_stereo(out_path, SAMPLE_RATE as u32, &left, &right)
        .expect("failed to write WAV");
    println!("Wrote {out_path}");
}

fn main() {
    run_strike("Soft strike", 0.7, 18.0, "out/tutorial/04_shimmer_soft.wav");
    run_strike("Hard strike", 2.0, 18.0, "out/tutorial/04_shimmer_hard.wav");
}
