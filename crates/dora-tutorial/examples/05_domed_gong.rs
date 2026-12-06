//! Tutorial 05: Curvature and Rising Pitch (Domed Opera Gong).
//!
//! Run with:
//!     cargo run --release -p dora-tutorial --example 05_domed_gong
//!
//! Adds the dome term `2β · q₀` inside φ(q) and subtracts `χ · κ₀` from the
//! linear stiffness of mode 0 so the final resting pitch stays unchanged.
//! Writes `out/tutorial/05_opera_falling.wav` (χ = 0.0) and
//! `out/tutorial/05_opera_rising.wav` (χ = 0.45).

use std::f32::consts::{LN_10, PI};

const SAMPLE_RATE: f32 = 48_000.0;
const LN_1000: f32 = 3.0 * LN_10;
const DAMPING_REF_HZ: f32 = 5_000.0;

struct DomedPlate {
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
    dome: f32,
}

impl DomedPlate {
    fn new(f0: f32, count: usize, tension: f32, shimmer: f32, curvature: f32) -> Self {
        let alpha = 1.37f32;
        let inv_a2 = 1.0 / (alpha * alpha);
        let norm = 1.0 + inv_a2;
        let mut cands = Vec::new();
        for m in 1..=20u32 {
            for n in 1..=20u32 {
                let f = f0 * ((m * m) as f32 + (n * n) as f32 * inv_a2) / norm;
                if f < 0.45 * SAMPLE_RATE {
                    cands.push((m, n, f));
                }
            }
        }
        cands.sort_by(|a, b| a.2.total_cmp(&b.2));
        cands.truncate(count);

        let base = 2.0 * PI * cands[0].2 / SAMPLE_RATE;
        let sigma_low = LN_1000 / 3.5;
        let sigma_high = LN_1000 / 1.0;
        let n = cands.len();

        let mut plate = Self {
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
            dome: 0.0,
        };

        for (m, nn, freq) in cands {
            let at = |(x, y): (f32, f32)| (m as f32 * PI * x).sin() * (nn as f32 * PI * y).sin();
            let half = (PI * freq / SAMPLE_RATE).sin();
            let sigma = sigma_low + (sigma_high - sigma_low) * freq / DAMPING_REF_HZ;
            let rel = freq / f0;

            plate.kappa.push(4.0 * half * half);
            plate.damp.push(1.0 / (1.0 + sigma / SAMPLE_RATE));
            plate.stretch.push(base * tension * rel);
            plate.couple_a.push(at((0.53, 0.47)));
            plate.couple_c.push(at((0.31, 0.71)) * base * 0.5 * shimmer * rel);
            plate.strike.push(at((0.37, 0.41)));
            plate.out_left.push(at((0.23, 0.61)));
            plate.out_right.push(at((0.71, 0.33)));
        }

        // The dome contributes linear stiffness `4 · dome² = χ · κ₀` to mode 0.
        // Subtract that exact share from κ₀ so small-amplitude pitch stays at f0.
        plate.dome = 0.5 * (curvature * plate.kappa[0]).sqrt();
        plate.kappa[0] *= 1.0 - curvature;
        plate
    }

    fn step(&mut self, force: f32) -> (f32, f32) {
        let n = self.q.len();
        let (u, v) = (self.u, self.v);

        let (mut g_dot_g, mut g_dot_p) = (0.0f64, 0.0f64);
        for i in 0..n {
            let q = self.q[i];
            let mut g = self.stretch[i] * q + v * self.couple_a[i] + u * self.couple_c[i];
            if i == 0 {
                // Constant gradient from the linear term `2β · q₀` inside φ(q).
                g += self.dome;
            }
            let p = (-self.kappa[i] * q + 2.0 * self.d[i] + force * self.strike[i]) * self.damp[i];
            self.g[i] = g;
            self.p[i] = p;
            g_dot_g += (g as f64) * (g as f64) * (self.damp[i] as f64);
            g_dot_p += (g as f64) * (p as f64);
        }

        let c = ((2.0 * self.psi as f64 + g_dot_p) / (1.0 + g_dot_g)) as f32;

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
}

fn estimate_hz(signal: &[f32], sample_rate: f32) -> f32 {
    let mut crossings = Vec::new();
    for i in 1..signal.len() {
        if signal[i - 1] <= 0.0 && signal[i] > 0.0 {
            let frac = -signal[i - 1] / (signal[i] - signal[i - 1]);
            crossings.push((i - 1) as f32 + frac);
        }
    }
    if crossings.len() < 2 {
        return 0.0;
    }
    let avg_period = (crossings.last().unwrap() - crossings[0]) / (crossings.len() - 1) as f32;
    sample_rate / avg_period
}

fn run_opera(label: &str, tension: f32, shimmer: f32, curvature: f32, velocity: f32, path: &str) {
    let f0 = 330.0;
    let mut plate = DomedPlate::new(f0, 48, tension, shimmer, curvature);
    let base = 2.0 * PI * f0 / SAMPLE_RATE;
    let pulse_len = ((1.2e-3 * SAMPLE_RATE).round() as usize).max(2);
    let strike_scale = 2.0 * base / pulse_len as f32;

    let total_samples = (4.0 * SAMPLE_RATE) as usize;
    let mut left = vec![0.0f32; total_samples];
    let mut right = vec![0.0f32; total_samples];
    let mut mode0 = vec![0.0f32; total_samples];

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
        mode0[n] = plate.q[0];
    }

    let start_hz = estimate_hz(&mode0[2400..8400], SAMPLE_RATE); // ~0.05..0.175 s
    let end_hz = estimate_hz(&mode0[120_000..150_000], SAMPLE_RATE); // ~2.5..3.1 s
    let start_cents = 1200.0 * (start_hz / f0).log2();
    let end_cents = 1200.0 * (end_hz / f0).log2();

    println!(
        "{label} (curvature = {curvature:.2}): start = {start_hz:5.1} Hz ({start_cents:+4.0} cents) -> end = {end_hz:5.1} Hz ({end_cents:+4.0} cents)"
    );
    dora_tutorial::write_wav_stereo(path, SAMPLE_RATE as u32, &left, &right)
        .expect("failed to write WAV");
}

fn main() {
    run_opera("Flat opera gong  ", 2.0, 2.0, 0.00, 1.6, "out/tutorial/05_opera_falling.wav");
    run_opera("Domed opera gong ", 0.3, 0.6, 0.45, 1.0, "out/tutorial/05_opera_rising.wav");
}
