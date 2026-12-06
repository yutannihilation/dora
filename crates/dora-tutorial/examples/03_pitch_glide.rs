//! Tutorial 03: Nonlinear Tension and Downward Pitch Glide.
//!
//! Run with:
//!     cargo run --release -p dora-tutorial --example 03_pitch_glide
//!
//! Adds Berger-style stretching tension φ(q) = τ · Σ λ_m q_m² using the
//! energy-quadratised two-pass explicit scheme (Sherman–Morrison rank-1 update).
//! Writes `out/tutorial/03_pitch_glide.wav` and tracks both pitch and energy.

use std::f32::consts::{LN_10, PI};

const SAMPLE_RATE: f32 = 48_000.0;
const LN_1000: f32 = 3.0 * LN_10;
const DAMPING_REF_HZ: f32 = 5_000.0;

struct TensionPlate {
    freq: Vec<f32>,
    kappa: Vec<f32>,
    damp: Vec<f32>,
    stretch: Vec<f32>,
    strike: Vec<f32>,
    out_left: Vec<f32>,
    out_right: Vec<f32>,

    q: Vec<f32>,
    d: Vec<f32>,
    g: Vec<f32>,
    p: Vec<f32>,
    psi: f32,
}

impl TensionPlate {
    fn new(f0: f32, alpha: f32, count: usize, tension: f32) -> Self {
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
            freq: Vec::with_capacity(n),
            kappa: Vec::with_capacity(n),
            damp: Vec::with_capacity(n),
            stretch: Vec::with_capacity(n),
            strike: Vec::with_capacity(n),
            out_left: Vec::with_capacity(n),
            out_right: Vec::with_capacity(n),
            q: vec![0.0; n],
            d: vec![0.0; n],
            g: vec![0.0; n],
            p: vec![0.0; n],
            psi: 0.0,
        };

        for (m, nn, freq) in cands {
            let at = |(x, y): (f32, f32)| (m as f32 * PI * x).sin() * (nn as f32 * PI * y).sin();
            let half = (PI * freq / SAMPLE_RATE).sin();
            let sigma = sigma_low + (sigma_high - sigma_low) * freq / DAMPING_REF_HZ;
            plate.freq.push(freq);
            plate.kappa.push(4.0 * half * half);
            plate.damp.push(1.0 / (1.0 + sigma / SAMPLE_RATE));
            // λ_m = ω_m / ω_0, scaled by base = ω_0 · k so tension means the same at any pitch.
            plate.stretch.push(base * tension * (freq / f0));
            plate.strike.push(at((0.37, 0.41)));
            plate.out_left.push(at((0.23, 0.61)));
            plate.out_right.push(at((0.71, 0.33)));
        }
        plate
    }

    /// Two-pass energy-conserving step with rank-1 Sherman–Morrison inversion.
    fn step(&mut self, force: f32) -> (f32, f32) {
        let n = self.q.len();

        // Pass 1 (Predict): compute uncoupled step p and gradient g = ∇ψ.
        let (mut g_dot_g, mut g_dot_p) = (0.0f64, 0.0f64);
        for i in 0..n {
            let q = self.q[i];
            let g = self.stretch[i] * q;
            let p = (-self.kappa[i] * q + 2.0 * self.d[i] + force * self.strike[i]) * self.damp[i];
            self.g[i] = g;
            self.p[i] = p;
            g_dot_g += (g as f64) * (g as f64) * (self.damp[i] as f64);
            g_dot_p += (g as f64) * (p as f64);
        }

        // Single scalar coupling factor c = (2ψ + g·p) / (1 + g·D⁻¹·g).
        let c = ((2.0 * self.psi as f64 + g_dot_p) / (1.0 + g_dot_g)) as f32;

        // Pass 2 (Correct): subtract c · D⁻¹ g from each mode and update ψ.
        let (mut left, mut right) = (0.0f32, 0.0f32);
        let mut work = 0.0f64;
        for i in 0..n {
            let delta = self.p[i] - c * self.g[i] * self.damp[i];
            let next_d = delta - self.d[i];
            self.q[i] += next_d;
            self.d[i] = next_d;
            left += self.out_left[i] * delta;
            right += self.out_right[i] * delta;
            work += (self.g[i] as f64) * (delta as f64);
        }
        self.psi = (self.psi as f64 + work) as f32;
        (left, right)
    }

    fn energy(&self) -> f64 {
        let mut sum = (self.psi as f64) * (self.psi as f64);
        for i in 0..self.q.len() {
            let (q, d) = (self.q[i] as f64, self.d[i] as f64);
            sum += d * d + (self.kappa[i] as f64) * q * (q - d);
        }
        sum
    }
}

/// Estimates frequency of mode 0 by counting positive zero-crossings in a window.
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

fn main() {
    let f0 = 330.0;
    let tension = 2.0;
    let velocity = 1.6;
    let mut plate = TensionPlate::new(f0, 1.37, 48, tension);

    let base = 2.0 * PI * f0 / SAMPLE_RATE;
    let pulse_len = ((1.2e-3 * SAMPLE_RATE).round() as usize).max(2);
    let strike_scale = 2.0 * base / pulse_len as f32;

    let total_samples = (4.0 * SAMPLE_RATE) as usize;
    let mut left = vec![0.0f32; total_samples];
    let mut right = vec![0.0f32; total_samples];
    let mut mode0 = vec![0.0f32; total_samples];

    let mut prev_energy = 0.0f64;
    let mut max_rise = 0.0f64;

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

        let e = plate.energy();
        if n > pulse_len && e > prev_energy {
            max_rise = max_rise.max(e - prev_energy);
        }
        prev_energy = e;
    }

    println!("Tension plate (f0 = {f0} Hz, tension = {tension}, velocity = {velocity}):");
    for &t_s in &[0.05f32, 0.25, 0.75, 1.5, 3.0] {
        let start = (t_s * SAMPLE_RATE) as usize;
        let end = (start + (0.12 * SAMPLE_RATE) as usize).min(total_samples);
        let hz = estimate_hz(&mode0[start..end], SAMPLE_RATE);
        let cents = 1200.0 * (hz / f0).log2();
        println!("  t = {t_s:4.2} s -> mode 0 ≈ {hz:6.1} Hz ({cents:+5.0} cents)");
    }
    println!("Max post-strike energy rise in any sample: {max_rise:.3e}");

    let path = "out/tutorial/03_pitch_glide.wav";
    dora_tutorial::write_wav_stereo(path, SAMPLE_RATE as u32, &left, &right)
        .expect("failed to write WAV");
    println!("Wrote {path}");
}
