# Part 1: A Single Mass on a Spring

Every linear vibrating object — a string, a bell, a drumhead, a metal plate — can be decomposed into independent **modes of vibration**. Each mode behaves like a single mass attached to a spring with a dashpot (damper).

Before we build a 96-mode gong, we need one rock-solid, accurately tuned, energy-conserving oscillator.

!!! tip "New to differential equations or finite differences?"
    Check **[Prerequisites & Math Primer (Part 1)](00-prerequisites.md#part-1-a-single-mass-on-a-spring)** for a quick notation cheat sheet ($k$, $\kappa$, $f(t)$, $q^n$) and intuitive explanations of Newton's second law, centered differences, Euler's formula, and discrete energy.

## 1. The Continuous Equation

A mass $m = 1$ on a spring with angular frequency $\omega = 2\pi f$, damping rate $\sigma \ge 0$, and external driving force $f(t)$ obeys Newton's second law:

$$
\ddot{q}(t) + 2\sigma \dot{q}(t) + \omega^2 q(t) = f(t)
$$

Here $q(t)$ is the displacement from rest, $\dot{q}$ is velocity, and $\ddot{q}$ is acceleration.

How do we pick $\sigma$ from a musically meaningful decay time? In acoustics we specify $T_{60}$: the time in seconds for the amplitude to fall by 60 dB (a factor of $1000$). Since the free decay envelope is $e^{-\sigma t}$:

$$
e^{-\sigma T_{60}} = \frac{1}{1000} \implies \sigma = \frac{\ln(1000)}{T_{60}} \approx \frac{6.9078}{T_{60}}
$$

## 2. Discretizing in Time

To run on a computer at sample rate $f_s$ (sample period $k = 1/f_s$), we replace derivatives with **centered finite differences** around sample $n$:

- Acceleration: $\ddot{q}(nk) \approx \dfrac{q^{n+1} - 2q^n + q^{n-1}}{k^2}$
- Velocity: $\dot{q}(nk) \approx \dfrac{q^{n+1} - q^{n-1}}{2k}$

Substituting into the ODE and multiplying through by $k^2$ gives:

$$
q^{n+1} - 2q^n + q^{n-1} = -\kappa\, q^n - \sigma k\,(q^{n+1} - q^{n-1}) + k^2 f^n
$$

### Exact frequency tuning ($\kappa$)

If you naively set $\kappa = (\omega k)^2$, high-frequency modes will ring noticeably sharp because of finite-difference dispersion — and above $\omega k = 2$ the scheme blows up.

Instead, plug a pure sinusoid $q^n = e^{i\omega k n}$ into the undamped, unforced equation $q^{n+1} - 2q^n + q^{n-1} = -\kappa q^n$:

$$
e^{i\omega k} - 2 + e^{-i\omega k} = -\kappa \implies 2\cos(\omega k) - 2 = -\kappa
$$

Using the half-angle identity $1 - \cos\theta = 2\sin^2(\theta/2)$, we get:

$$
\kappa = 4\sin^2\!\left(\frac{\omega k}{2}\right) = 4\sin^2\!\left(\frac{\pi f}{f_s}\right)
$$

With this single formula, the discrete oscillator rings at **exact frequency $f$** all the way up to Nyquist ($f_s / 2$), and $0 < \kappa < 4$ is guaranteed automatically.

## 3. Rewriting in Velocity Form ($d$ and $\Delta$)

Notice that the update equation only ever needs the *changes* in displacement. Define:

- $d^n = q^n - q^{n-1}$ (the last one-sample step, stored as state)
- $\Delta^n = q^{n+1} - q^{n-1}$ (the two-sample centered step, proportional to velocity)

Then the second difference simplifies to $q^{n+1} - 2q^n + q^{n-1} = \Delta^n - 2d^n$. Absorbing the constant $k^2$ into $f^n$ (redefining $k^2 f^n \to f^n$, since it only scales the driving force amplitude), our update becomes a single clean line:

$$
(1 + \sigma k)\,\Delta^n = -\kappa\, q^n + 2d^n + f^n
$$

Solving for $\Delta^n$ and advancing the state:

```rust
let delta = (-self.kappa * self.q + 2.0 * self.d + force) * self.damp;
let next_d = delta - self.d; // q^{n+1} - q^n
self.q += next_d;
self.d = next_d;
```

!!! tip "Why store `(q, d)` instead of `(q, q_prev)`?"
    Storing the difference $d = q^n - q^{n-1}$ reduces floating-point cancellation when $q$ is large and $d$ is small, and — as we will see in [Part 3](03-pitch-glide.md) — makes the nonlinear coupling step remarkably clean. This exact 4-line update is `Gong::step_linear` in `crates/dora-core/src/engine.rs`!

## 4. Discrete Energy Conservation

Why did we use centered differences instead of forward Euler? Multiply the unforced update equation by $\Delta^n = q^{n+1} - q^{n-1}$:

$$
(q^{n+1} - 2q^n + q^{n-1})(q^{n+1} - q^{n-1}) + \kappa q^n (q^{n+1} - q^{n-1}) = -\sigma k (q^{n+1} - q^{n-1})^2
$$

Every term on the left telescopes into a difference $E^{n+\frac{1}{2}} - E^{n-\frac{1}{2}}$, where the **discrete energy** is:

$$
E^{n+\frac{1}{2}} = (q^{n+1} - q^n)^2 + \kappa\, q^{n+1} q^n = (d^{n+1})^2 + \kappa\, q^{n+1}(q^{n+1} - d^{n+1})
$$

Because $0 < \kappa < 4$, this quadratic form is strictly non-negative, and every sample satisfies:

$$
E^{n+\frac{1}{2}} - E^{n-\frac{1}{2}} = -\sigma k\,(\Delta^n)^2 \le 0
$$

The oscillator is **provably passive**: once the external force stops, its energy can never increase.

## 5. Run the Code

Run the standalone example in [`crates/dora-tutorial/examples/01_mass_spring.rs`](https://github.com/yutannihilation/dora/blob/main/crates/dora-tutorial/examples/01_mass_spring.rs):

```bash
cargo run --release -p dora-tutorial --example 01_mass_spring
```

You should see:

```text
Single damped oscillator: 220 Hz, T60 = 3 s
time (s)  discrete energy
    0.00     9.997126e-1
    0.50     1.002124e-1
    1.00     1.004339e-2
    1.50     1.006569e-3
    2.00     1.008797e-4
    2.50     1.011044e-5
Wrote out/tutorial/01_mass_spring.wav
```

Notice that energy is proportional to amplitude squared: a 60 dB drop in amplitude ($10^{-3}$) over 3.0 seconds is a $10^{-6}$ drop in energy, or **10× every 0.5 seconds** — matching the table to three significant digits!

## Try it yourself

- Change `t60_s` to `f32::INFINITY` (`sigma = 0.0`, `damp = 1.0`) and watch the discrete energy stay constant to 6+ digits over the entire 3 seconds.
- Change `freq_hz` to `15_000.0` (close to Nyquist at 48 kHz) and verify it still stays completely stable.

Next up: **[Part 2 — From One Oscillator to a Vibrating Plate](02-linear-plate.md)**.
