# Part 6: Completing the Instrument

We now have every physical ingredient of `dora`: exact-tuned linear resonators, 2D plate modes, mallet pulses, stretching tension, $O(M)$ shimmer coupling, and dome curvature.

To turn our prototype into the production `no_std` engine in [`crates/dora-core`](https://github.com/yutannihilation/dora/tree/main/crates/dora-core), three engineering pieces remain:

1. **Perceptual ERB mode thinning** so 64–96 modes cover the full audio spectrum up to 14 kHz.
2. **Japanese temple bells (除夜の鐘)** using the exact same linear engine with detuned mode pairs.
3. **Three `f32` numerical safeguards** so single-precision arithmetic never drifts or loses digits under extreme settings.

## 1. Perceptual Mode Selection on the ERB Scale

A 62 Hz rectangular plate has **353 modes** below 14 kHz. If you simply take the lowest 96 modes, the highest mode stops near 4 kHz — leaving the gong dull and muffled.

Human hearing cannot resolve individual partials closer than a fraction of an **Equivalent Rectangular Bandwidth (ERB)**:

$$
\text{ERB}(f) = 21.4\,\log_{10}(1 + 0.00437\,f)
$$

In `crates/dora-core/src/modes.rs`, `plate_select`:

1. Keeps the **lowest quarter** of the mode budget densely (where the ear hears every individual partial).
2. Thins the remaining modes to a uniform spacing in ERB-number, using binary search (`plate_density`) so the chosen budget stretches cleanly all the way up to `min(14 kHz, 0.45 · sr)`.

## 2. Japanese Temple Bells (除夜の鐘)

A thick bronze temple bell barely stretches when struck, so its physics is **purely linear** ($\tau = \gamma = \chi = 0$). Three linear details give it its iconic voice:

- **Inharmonic partial series:** Measured temple bells follow ratios near `2 : 5 : 7 : 9 : 11 : 13 : 16` (`1.0, 2.5, 3.5, 4.5, 5.5, 6.5, 8.0` relative to the fundamental).
- **Beating pairs (*unari* / うなり):** A circular bell has degenerate mode pairs ($\cos m\theta$ and $\sin m\theta$). Casting asymmetry and the striking boss split each pair by a fraction of a percent, creating a slow, hypnotic amplitude beat.
- **Output tilt (`tone`):** Reading mode velocity $\Delta_i$ favors high frequencies ($\propto \omega_i$). Scaling each mode's output by $(\omega_0 / \omega_i)^{\text{tone}}$ smoothly crossfades from bright velocity (`tone = 0`) to deep displacement (`tone = 1`).

## 3. Three `f32` Safeguards in `dora-core`

Our discrete energy proof in Part 3 assumed **exact real arithmetic**. When running in 32-bit `f32` at extreme stress-test settings (750× normal shimmer), three subtle floating-point issues appear — and `crates/dora-core/src/engine.rs` fixes all three:

1. **Conditioning limit on $G = g^\top D^{-1} g$ (`CONDITION_LIMIT = 1e5`):**
   When $G$ is huge, `p[i] - c * g[i] * damp[i]` subtracts two nearly equal `f32` numbers and loses precision. If $G > 10^5$, `engine.rs` scales `g` down by $\sqrt{10^5 / G}$ for that sample. Because the energy identity holds for *any* vector `g`, stability is never compromised.
2. **Double-precision (`f64`) dot-product accumulators:**
   `g_dot_g`, `g_dot_p`, and `work` are accumulated in `f64` so rounding errors cannot make the energy wander by $10^{-5}$ per sample.
3. **Pulling $\psi$ back toward its direct value:**
   Because $\varphi(q)$ is quadratic, $\psi^{n+\frac{1}{2}}$ is *also* known directly from $q^{n+1}$ and $q^n$:

   ```rust
   let advanced = (self.psi as f64 + scale * work) as f32;
   let direct = tension + next_u * v + next_v * u + self.dome * (self.q[0] + before);
   let bound = advanced.abs();
   self.psi = if bound.is_finite() { direct.clamp(-bound, bound) } else { 0.0 };
   ```

   Clamping `direct` to `[-|advanced|, +|advanced|]` nudges $\psi$ back onto the exact constraint manifold **without ever increasing $\psi^2$** (its share of the discrete energy). Without this, accumulated rounding could leave $\psi$ stuck at the wrong sign, holding the plate permanently bent!

## 4. Mapping Tutorial Code to `dora-core`

Now you can open [`crates/dora-core/src/engine.rs`](https://github.com/yutannihilation/dora/blob/main/crates/dora-core/src/engine.rs) and recognize every single function:

| Tutorial concept | Where it lives in `dora-core` |
|---|---|
| Part 1: Velocity-form oscillator & energy | `Gong::step_linear`, `Gong::energy_f64` (`engine.rs`) |
| Part 2: Plate modes, strike pulse, stereo pickups | `modes::build`, `Gong::next_force` (`modes.rs`, `engine.rs`) |
| Part 3–5: Tension, shimmer, dome, Sherman–Morrison | `Gong::step_coupled`, `Gong::configure` (`engine.rs`) |
| Part 6: ERB thinning & temple bell pairs | `plate_density`, `plate_select`, `Shape::TempleBell` (`modes.rs`) |
| Part 6: `f32` safeguards & parameter-change energy cap | `CONDITION_LIMIT`, `direct.clamp(-bound, bound)`, `Gong::limit_energy` (`engine.rs`) |

## 5. Run the Code

Run [`crates/dora-tutorial/examples/06_full_gong.rs`](https://github.com/yutannihilation/dora/blob/main/crates/dora-tutorial/examples/06_full_gong.rs):

```bash
cargo run --release -p dora-tutorial --example 06_full_gong
```

Output:

```text
Wrote out/tutorial/06_temple_bell.wav (from-scratch 14-mode beating temple bell)
dora-core tam-tam: 96 ERB-selected modes spanning 62.0 Hz .. 13707.0 Hz
Final discrete energy after 8 s: 1.516e-9
Wrote out/tutorial/06_tam_tam.wav (full dora-core tam-tam)
```

## Where to go next

- Play every parameter interactively in real time with `cargo run --release -p dora-play` (press **Space** to strike).
- Read the measurements, spectrograms, and audio comparisons in [theory.html](../theory.html).
- Try extending `dora-core` yourself: add a circular membrane mode table (Bessel zeros), a second independent nonlinear scalar $\psi_2$, or a nonlinear mallet contact model!
