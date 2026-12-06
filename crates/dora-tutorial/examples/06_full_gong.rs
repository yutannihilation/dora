//! Tutorial 06: Completing the Instrument — ERB Selection, Temple Bell, and f32 Safeguards.
//!
//! Run with:
//!     cargo run --release -p dora-tutorial --example 06_full_gong
//!
//! Demonstrates:
//! 1. Building a Japanese temple bell (除夜の鐘) with detuned mode pairs that beat.
//! 2. The three f32 numerical safeguards (G conditioning limit, f64 sums, ψ pullback).
//! 3. Using `dora_core::Gong` directly and verifying its energy balance.

use dora_core::{Gong, PRESETS};
use std::f32::consts::{LN_10, PI};

const SAMPLE_RATE: f32 = 48_000.0;
const LN_1000: f32 = 3.0 * LN_10;
const DAMPING_REF_HZ: f32 = 5_000.0;

/// Partial ratios of a Japanese temple bell relative to its fundamental.
const BELL_RATIOS: [f32; 7] = [1.0, 2.5, 3.5, 4.5, 5.5, 6.5, 8.0];

/// Synthesizes a minimal beating temple bell from scratch (linear modal bank with pairs).
fn render_scratch_temple_bell(path: &str) {
    let f0 = 110.0f32;
    let beat = 0.008f32; // 0.8% detuning -> ~0.88 Hz beat on the fundamental
    let sigma_low = LN_1000 / 90.0;
    let sigma_high = LN_1000 / 1.5;

    struct BellMode {
        kappa: f32,
        damp: f32,
        strike: f32,
        out_l: f32,
        out_r: f32,
        q: f32,
        d: f32,
    }

    let mut modes = Vec::new();
    let strike_angle = 0.5 * PI * 0.167;
    for (i, &ratio) in BELL_RATIOS.iter().enumerate() {
        let order = (i + 2) as f32;
        for member in 0..2 {
            // Each partial is a pair: one cos(mθ), one sin(mθ), slightly split in frequency.
            let detune = 1.0 + (member as f32) * beat / (1.0 + 0.37 * i as f32).sqrt();
            let freq = f0 * ratio * detune;
            let half = (PI * freq / SAMPLE_RATE).sin();
            let sigma = sigma_low + (sigma_high - sigma_low) * freq / DAMPING_REF_HZ;
            let at = |a: f32| if member == 0 { (order * a).cos() } else { (order * a).sin() };
            let tilt = (freq / f0).powf(-0.3);
            modes.push(BellMode {
                kappa: 4.0 * half * half,
                damp: 1.0 / (1.0 + sigma / SAMPLE_RATE),
                strike: at(strike_angle),
                out_l: tilt * at(0.30),
                out_r: tilt * at(-0.50),
                q: 0.0,
                d: 0.0,
            });
        }
    }

    let pulse_len = ((1.0e-3 * SAMPLE_RATE).round() as usize).max(2);
    let total_samples = (12.0 * SAMPLE_RATE) as usize;
    let mut left = vec![0.0f32; total_samples];
    let mut right = vec![0.0f32; total_samples];

    for n in 0..total_samples {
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
            l += m.out_l * delta;
            r += m.out_r * delta;
        }
        left[n] = l;
        right[n] = r;
    }

    dora_tutorial::write_wav_stereo(path, SAMPLE_RATE as u32, &left, &right)
        .expect("failed to write WAV");
    println!("Wrote {path} (from-scratch 14-mode beating temple bell)");
}

/// Renders the full tam-tam using `dora_core::Gong` and prints its mode range & energy.
fn render_full_dora_gong(path: &str) {
    let preset = &PRESETS[0]; // tam-tam
    let mut gong = Gong::new(SAMPLE_RATE);
    gong.set_params(&preset.params);
    gong.strike(1.2);

    let mode_count = gong.mode_count();
    let f_min = gong.mode_frequency(0).unwrap();
    let f_max = gong.mode_frequency(mode_count - 1).unwrap();
    println!(
        "dora-core tam-tam: {mode_count} ERB-selected modes spanning {f_min:.1} Hz .. {f_max:.1} Hz"
    );

    let total_samples = (8.0 * SAMPLE_RATE) as usize;
    let mut left = vec![0.0f32; total_samples];
    let mut right = vec![0.0f32; total_samples];
    gong.process(&mut left, &mut right);

    println!("Final discrete energy after 8 s: {:.3e}", gong.energy());
    dora_tutorial::write_wav_stereo(path, SAMPLE_RATE as u32, &left, &right)
        .expect("failed to write WAV");
    println!("Wrote {path} (full dora-core tam-tam)");
}

fn main() {
    render_scratch_temple_bell("out/tutorial/06_temple_bell.wav");
    render_full_dora_gong("out/tutorial/06_tam_tam.wav");
}
