//! Tutorial 01: A Single Damped Mass on a Spring.
//!
//! Run with:
//!     cargo run --release -p dora-tutorial --example 01_mass_spring
//!
//! Writes `out/tutorial/01_mass_spring.wav` and prints the discrete energy
//! over time to verify that the oscillator never gains energy after the strike.

use std::f32::consts::{LN_10, PI};

const SAMPLE_RATE: f32 = 48_000.0;
const LN_1000: f32 = 3.0 * LN_10; // ln(10³) ≈ 6.908, so e^(-σ·T60) = 1/1000 (-60 dB)

struct Oscillator {
    /// Stiffness coefficient: κ = 4 · sin²(π · f / sr), exact frequency tuning.
    kappa: f32,
    /// Damping factor: 1 / (1 + σ · k), where k = 1 / sr.
    damp: f32,
    /// Current displacement qⁿ.
    q: f32,
    /// Last one-sample change dⁿ = qⁿ - qⁿ⁻¹.
    d: f32,
}

impl Oscillator {
    fn new(freq_hz: f32, t60_s: f32, sample_rate: f32) -> Self {
        let half_angle = (PI * freq_hz / sample_rate).sin();
        let kappa = 4.0 * half_angle * half_angle;
        let sigma = LN_1000 / t60_s;
        let damp = 1.0 / (1.0 + sigma / sample_rate);
        Self { kappa, damp, q: 0.0, d: 0.0 }
    }

    /// Advances one sample under external force `f` and returns the centered
    /// velocity step Δ = qⁿ⁺¹ - qⁿ⁻¹.
    fn step(&mut self, force: f32) -> f32 {
        // From: (qⁿ⁺¹ - 2qⁿ + qⁿ⁻¹) = -κ qⁿ - σk (qⁿ⁺¹ - qⁿ⁻¹) + f
        // Let Δ = qⁿ⁺¹ - qⁿ⁻¹ and d = qⁿ - qⁿ⁻¹.
        // Then qⁿ⁺¹ - 2qⁿ + qⁿ⁻¹ = Δ - 2d, so:
        //     (1 + σk) Δ = -κ q + 2d + f
        let delta = (-self.kappa * self.q + 2.0 * self.d + force) * self.damp;
        let next_d = delta - self.d; // qⁿ⁺¹ - qⁿ
        self.q += next_d;
        self.d = next_d;
        delta
    }

    /// Discrete energy E = d² + κ · q · (q - d).
    /// Non-negative and strictly non-increasing when force == 0.
    fn energy(&self) -> f64 {
        let q = self.q as f64;
        let d = self.d as f64;
        d * d + (self.kappa as f64) * q * (q - d)
    }
}

fn main() {
    let freq_hz = 220.0;
    let t60_s = 3.0;
    let duration_s = 3.0;
    let total_samples = (duration_s * SAMPLE_RATE) as usize;

    let mut osc = Oscillator::new(freq_hz, t60_s, SAMPLE_RATE);
    let mut out = Vec::with_capacity(total_samples);

    println!("Single damped oscillator: {freq_hz} Hz, T60 = {t60_s} s");
    println!("{:>8}  {:>14}", "time (s)", "discrete energy");

    for n in 0..total_samples {
        // A single-sample impulse at n = 0
        let force = if n == 0 { 1.0 } else { 0.0 };
        let vel = osc.step(force);
        out.push(vel);

        if n == 1 || n % (SAMPLE_RATE as usize / 2) == 0 && n > 0 {
            println!("{:8.2}  {:14.6e}", n as f32 / SAMPLE_RATE, osc.energy());
        }
    }

    let path = "out/tutorial/01_mass_spring.wav";
    dora_tutorial::write_wav_mono(path, SAMPLE_RATE as u32, &out).expect("failed to write WAV");
    println!("Wrote {path}");
}
