//! The resonator bank, the strike, and the nonlinear coupling.
//!
//! Each mode holds its displacement `q` and the last one-sample change `d`.
//! One sample is two passes over the modes: *predict* takes the step each
//! resonator would make on its own and gathers two dot products; *correct*
//! subtracts one shared scalar times the coupling vector `g`. A discrete
//! energy (see [`Gong::energy`]) cannot grow through this update, whatever
//! the strength of the coupling.

use crate::modes;
use crate::params::Params;
use crate::MAX_MODES;
use core::f32::consts::{LN_10, PI};
use libm::{powf, roundf, sinf, sqrtf};

/// Largest allowed value of g·D⁻¹·g. Above it the correction loses too many
/// digits in single precision, so `g` is scaled down for that sample.
const CONDITION_LIMIT: f64 = 1.0e5;
/// Frequency at which `Params::damping_s` applies.
const DAMPING_REFERENCE_HZ: f32 = 5000.0;
/// ln(1000): a decay rate σ gives T60 = ln(1000) / σ.
const LN_1000: f32 = 3.0 * LN_10;
/// Output level of the lowest mode after a strike of velocity 1.
const OUTPUT_LEVEL: f32 = 0.25;
/// Below this amplitude the instrument is treated as silent and stops computing.
const REST_LEVEL: f32 = 1.0e-15;

/// One gong or bell.
pub struct Gong {
    sample_rate: f32,
    params: Params,
    count: usize,

    // Per-mode constants.
    freq: [f32; MAX_MODES],
    /// 4·sin²(ωk/2): makes a resonator ring at exactly ω.
    kappa: [f32; MAX_MODES],
    /// 1 / (1 + σk).
    damp: [f32; MAX_MODES],
    /// Tension weight of the mode, scaled.
    stretch: [f32; MAX_MODES],
    couple_a: [f32; MAX_MODES],
    /// Second coupling weight, scaled by the shimmer strength.
    couple_c: [f32; MAX_MODES],
    strike_weight: [f32; MAX_MODES],
    out_left: [f32; MAX_MODES],
    out_right: [f32; MAX_MODES],

    // State.
    q: [f32; MAX_MODES],
    d: [f32; MAX_MODES],
    /// Scratch: coupling vector and predicted step of the current sample.
    g: [f32; MAX_MODES],
    p: [f32; MAX_MODES],
    /// The two coupling read-outs at the current sample.
    u: f32,
    v: f32,
    /// The shared quantity ψ, half a sample behind `q`.
    psi: f32,
    /// Curvature weight on the lowest mode.
    dome: f32,
    nonlinear: bool,
    at_rest: bool,

    pulse_len: u32,
    pulse_pos: u32,
    pulse_amp: f32,
    strike_scale: f32,
}

impl Gong {
    /// A silent instrument with [`Params::DEFAULT`]. The sample rate is
    /// clamped to 8–192 kHz; anything that is not a number becomes 48 kHz.
    pub fn new(sample_rate: f32) -> Self {
        let sample_rate = if sample_rate.is_nan() { 48_000.0 } else { sample_rate.clamp(8_000.0, 192_000.0) };
        let mut gong = Gong {
            sample_rate,
            params: Params::DEFAULT,
            count: 0,
            freq: [0.0; MAX_MODES],
            kappa: [0.0; MAX_MODES],
            damp: [1.0; MAX_MODES],
            stretch: [0.0; MAX_MODES],
            couple_a: [0.0; MAX_MODES],
            couple_c: [0.0; MAX_MODES],
            strike_weight: [0.0; MAX_MODES],
            out_left: [0.0; MAX_MODES],
            out_right: [0.0; MAX_MODES],
            q: [0.0; MAX_MODES],
            d: [0.0; MAX_MODES],
            g: [0.0; MAX_MODES],
            p: [0.0; MAX_MODES],
            u: 0.0,
            v: 0.0,
            psi: 0.0,
            dome: 0.0,
            nonlinear: false,
            at_rest: true,
            pulse_len: 2,
            pulse_pos: 2,
            pulse_amp: 0.0,
            strike_scale: 0.0,
        };
        gong.configure(Params::DEFAULT);
        gong
    }

    /// Changes the instrument. Values are clamped to their ranges. The tables
    /// are rebuilt here, so call it between blocks, not per sample. A ringing
    /// instrument keeps ringing with the new coefficients; that may click.
    /// If the new coefficients would give the motion more energy than it had,
    /// the motion is scaled down, so no sequence of changes can build it up.
    pub fn set_params(&mut self, params: &Params) {
        self.configure(params.clamped());
    }

    /// Like [`set_params`](Self::set_params) but leaves `tension` and
    /// `shimmer` unclamped above. For stability tests only.
    #[doc(hidden)]
    pub fn set_params_unclamped_strength(&mut self, params: &Params) {
        let mut p = params.clamped();
        if params.tension > p.tension {
            p.tension = params.tension;
        }
        if params.shimmer > p.shimmer {
            p.shimmer = params.shimmer;
        }
        self.configure(p);
    }

    /// Hits the instrument. `velocity` is clamped to 0–4; 1 is a medium blow.
    /// Zero, negative and non-finite values do nothing. Striking while it
    /// rings adds to the motion already there.
    pub fn strike(&mut self, velocity: f32) {
        if velocity.is_finite() {
            self.strike_unclamped(velocity.min(4.0));
        }
    }

    /// [`strike`](Self::strike) without the upper limit. For stability tests only.
    #[doc(hidden)]
    pub fn strike_unclamped(&mut self, velocity: f32) {
        if velocity > 0.0 && velocity.is_finite() {
            self.pulse_amp = velocity * self.strike_scale;
            self.pulse_pos = 0;
            self.at_rest = false;
        }
    }

    /// Renders the next samples into both slices (as many as the shorter one holds).
    pub fn process(&mut self, left: &mut [f32], right: &mut [f32]) {
        let frames = left.len().min(right.len());
        if self.at_rest {
            left[..frames].fill(0.0);
            right[..frames].fill(0.0);
            return;
        }
        for (l, r) in left[..frames].iter_mut().zip(right[..frames].iter_mut()) {
            let force = self.next_force();
            (*l, *r) = if self.nonlinear { self.step_coupled(force) } else { self.step_linear(force) };
        }
        self.settle();
    }

    /// The discrete energy that the update can only dissipate:
    /// Σ d² + Σ κ·q·q′ + ψ², with q′ the previous displacement. It rises only
    /// while a strike pulse is pushing.
    pub fn energy(&self) -> f32 {
        self.energy_f64() as f32
    }

    fn energy_f64(&self) -> f64 {
        let mut sum = (self.psi as f64) * (self.psi as f64);
        for i in 0..self.count {
            let (q, d) = (self.q[i] as f64, self.d[i] as f64);
            sum += d * d + self.kappa[i] as f64 * q * (q - d);
        }
        sum
    }

    /// Number of resonators in use. Can be below `Params::modes` when the
    /// shape has fewer modes in range.
    pub fn mode_count(&self) -> usize {
        self.count
    }

    /// Frequency of mode `index` in Hz.
    pub fn mode_frequency(&self, index: usize) -> Option<f32> {
        (index < self.count).then(|| self.freq[index])
    }

    /// The parameters in effect, after clamping.
    pub fn params(&self) -> &Params {
        &self.params
    }

    /// True once the sound has died away and `process` writes silence.
    pub fn is_at_rest(&self) -> bool {
        self.at_rest
    }

    fn configure(&mut self, p: Params) {
        let energy_before = self.energy_f64();
        let pulse_running = self.pulse_pos < self.pulse_len;
        let sr = self.sample_rate;
        let count = modes::build(&p, sr, |i, mode| {
            self.freq[i] = mode.freq;
            self.strike_weight[i] = mode.strike;
            self.out_left[i] = mode.pickup_left;
            self.out_right[i] = mode.pickup_right;
            self.couple_a[i] = mode.couple_a;
            self.couple_c[i] = mode.couple_c;
        });
        self.count = count;
        self.params = p;

        // Everything nonlinear is measured against the lowest mode: ω₁k.
        let base = 2.0 * PI * self.freq[0] / sr;
        let rate_low = LN_1000 / p.decay_s;
        let rate_high = LN_1000 / p.damping_s;
        let gain = OUTPUT_LEVEL / (2.0 * base);
        for i in 0..count {
            let freq = self.freq[i];
            let relative = freq / self.freq[0];
            let half_angle = sinf(PI * freq / sr);
            self.kappa[i] = 4.0 * half_angle * half_angle;
            let rate = rate_low + (rate_high - rate_low) * freq / DAMPING_REFERENCE_HZ;
            self.damp[i] = 1.0 / (1.0 + rate / sr);
            self.stretch[i] = base * p.tension * relative;
            self.couple_c[i] *= base * 0.5 * p.shimmer * relative;
            let level = gain * powf(relative, -p.tone);
            let (near, far) = (self.out_left[i], self.out_right[i]);
            self.out_left[i] = level * near;
            self.out_right[i] = level * (near + p.spread * (far - near));
        }
        for i in count..MAX_MODES {
            self.q[i] = 0.0;
            self.d[i] = 0.0;
        }

        // A dome adds stiffness χ·κ to the lowest mode; take the same amount
        // out of the flat-plate part so the pitch does not move.
        self.dome = 0.5 * sqrtf(p.curvature * self.kappa[0]);
        self.kappa[0] *= 1.0 - p.curvature;
        self.nonlinear = p.tension > 0.0 || p.shimmer > 0.0 || p.curvature > 0.0;

        self.pulse_len = (roundf(p.mallet_ms * 1.0e-3 * sr) as u32).max(2);
        self.strike_scale = 2.0 * base / self.pulse_len as f32;
        // A finished pulse must stay finished when the mallet gets longer.
        self.pulse_pos = if pulse_running { self.pulse_pos.min(self.pulse_len) } else { self.pulse_len };
        self.resync();
        self.limit_energy(energy_before);
    }

    /// Scales the motion down so its energy is about `limit`. The same
    /// displacements can hold far more energy under new coefficients (a mode
    /// index may now belong to a much higher mode); without this, repeated
    /// parameter changes on a ringing instrument could pump it up without bound.
    fn limit_energy(&mut self, limit: f64) {
        // Rounding alone can put the energy a hair above the limit; ignore that.
        let now = self.energy_f64();
        if now <= limit * 1.001 {
            return;
        }
        if now.is_finite() {
            let scale = libm::sqrt(limit / now) as f32;
            for i in 0..self.count {
                self.q[i] *= scale;
                self.d[i] *= scale;
            }
            self.resync();
        }
        if !self.energy_f64().is_finite() {
            self.silence();
        }
    }

    fn silence(&mut self) {
        self.q = [0.0; MAX_MODES];
        self.d = [0.0; MAX_MODES];
        self.u = 0.0;
        self.v = 0.0;
        self.psi = 0.0;
    }

    /// Recomputes the read-outs and ψ from the displacements, after the
    /// coefficients changed under a ringing instrument.
    fn resync(&mut self) {
        let (mut u, mut v, mut u_prev, mut v_prev, mut tension) = (0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32);
        for i in 0..self.count {
            let (q, prev) = (self.q[i], self.q[i] - self.d[i]);
            u += self.couple_a[i] * q;
            v += self.couple_c[i] * q;
            u_prev += self.couple_a[i] * prev;
            v_prev += self.couple_c[i] * prev;
            tension += self.stretch[i] * q * prev;
        }
        self.u = u;
        self.v = v;
        self.psi = tension + u * v_prev + v * u_prev + self.dome * (2.0 * self.q[0] - self.d[0]);
    }

    /// The strike: force = amplitude · sin²(π·t/T) for the length of the pulse.
    fn next_force(&mut self) -> f32 {
        if self.pulse_pos >= self.pulse_len {
            return 0.0;
        }
        let s = sinf(PI * self.pulse_pos as f32 / self.pulse_len as f32);
        self.pulse_pos += 1;
        self.pulse_amp * s * s
    }

    /// One sample with no coupling: every mode is an independent resonator.
    fn step_linear(&mut self, force: f32) -> (f32, f32) {
        let n = self.count;
        let (mut left, mut right) = (0.0f32, 0.0f32);
        for i in 0..n {
            let step = (-self.kappa[i] * self.q[i] + 2.0 * self.d[i] + force * self.strike_weight[i]) * self.damp[i];
            let change = step - self.d[i];
            self.q[i] += change;
            self.d[i] = change;
            left += self.out_left[i] * step;
            right += self.out_right[i] * step;
        }
        (left, right)
    }

    /// One sample with the nonlinear term.
    fn step_coupled(&mut self, force: f32) -> (f32, f32) {
        let n = self.count;
        let (u, v) = (self.u, self.v);

        // Predict: the uncoupled step p, the coupling vector g = ∇ψ, and the
        // two sums the correction needs. These sums and `work` below are kept
        // in double precision: the step along g is a small difference of
        // large terms, and single-precision sums let the energy wander by up
        // to 2e-5 of its peak per sample at extreme settings.
        let (mut g_dot_g, mut g_dot_p) = (0.0f64, 0.0f64);
        for i in 0..n {
            let q = self.q[i];
            let mut g = self.stretch[i] * q + v * self.couple_a[i] + u * self.couple_c[i];
            if i == 0 {
                g += self.dome;
            }
            let p = (-self.kappa[i] * q + 2.0 * self.d[i] + force * self.strike_weight[i]) * self.damp[i];
            self.g[i] = g;
            self.p[i] = p;
            g_dot_g += g as f64 * g as f64 * self.damp[i] as f64;
            g_dot_p += g as f64 * p as f64;
        }

        // The system matrix is diagonal plus g·gᵀ. Its inverse applied to the
        // prediction is p − c·D⁻¹g with one scalar c. If g is so large that
        // single precision could not resolve the result, shrink g for this
        // sample; the energy balance holds for any g.
        let scale = if g_dot_g > CONDITION_LIMIT { libm::sqrt(CONDITION_LIMIT / g_dot_g) } else { 1.0 };
        let c = (scale * (2.0 * self.psi as f64 + scale * g_dot_p) / (1.0 + scale * scale * g_dot_g)) as f32;

        // Correct, advance, and measure the read-outs for the next sample.
        let (mut left, mut right) = (0.0f32, 0.0f32);
        let (mut next_u, mut next_v, mut tension, mut work) = (0.0f32, 0.0f32, 0.0f32, 0.0f64);
        let before = self.q[0];
        for i in 0..n {
            let step = self.p[i] - c * self.g[i] * self.damp[i];
            let change = step - self.d[i];
            let old = self.q[i];
            let new = old + change;
            self.q[i] = new;
            self.d[i] = change;
            left += self.out_left[i] * step;
            right += self.out_right[i] * step;
            work += self.g[i] as f64 * step as f64;
            next_u += self.couple_a[i] * new;
            next_v += self.couple_c[i] * new;
            tension += self.stretch[i] * new * old;
        }

        // ψ advances by g·(q_next − q_prev). Because ψ is quadratic in q it is
        // also known directly from the two latest states. Rounding and the
        // limiter make the two differ, so move ψ as close to the direct value
        // as possible without raising ψ², which is its share of the energy.
        // Without this, ψ can drift to the wrong sign and hold the plate in a
        // bent position that never decays.
        let advanced = (self.psi as f64 + scale * work) as f32;
        let direct = tension + next_u * v + next_v * u + self.dome * (self.q[0] + before);
        let bound = advanced.abs();
        // A non-finite bound would make `clamp` panic; `settle` clears such a state.
        self.psi = if bound.is_finite() { direct.clamp(-bound, bound) } else { 0.0 };
        self.u = next_u;
        self.v = next_v;
        (left, right)
    }

    /// Stops computing once the motion has died away.
    fn settle(&mut self) {
        if self.pulse_pos < self.pulse_len {
            return;
        }
        let n = self.count;
        // A sum, not a maximum: a NaN anywhere makes the sum NaN, and a state
        // that is not finite is cleared like one that has died away.
        let total: f32 = self.q[..n].iter().chain(self.d[..n].iter()).map(|x| x.abs()).sum();
        if total < REST_LEVEL || !total.is_finite() {
            self.silence();
            self.at_rest = true;
        }
    }
}
