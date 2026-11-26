# Part 3: Nonlinearity & Pitch Glide

Hit a flat Chinese opera gong hard and its pitch starts noticeably **sharp**, then glides downward as the vibration dies away.

Why? Because a thin metal plate deflects by roughly its own thickness. When you bend a plate with restrained edges, you also have to **stretch** the metal — just like pulling a guitar string far to the side makes it go sharp.

The hard part is not writing down the nonlinear force; it is stepping it in time **without blowing up**. In this chapter we derive the exact energy-conserving scheme used in `dora-core` and hear our first falling pitch glide.

## 1. Nonlinear Potential Energy via a Single Scalar $\psi$

In the Föppl–von Kármán plate equations, stretching adds a quartic potential energy $V'(q)$. Rather than evaluating hundreds of $O(M^2)$ stress tensors, we define a single scalar **quadratic form** $\varphi(q)$ and set:

$$
V'(q) = \frac{1}{2}\,\psi^2, \qquad \psi = s\,\varphi(q)
$$

For pure plate stretching (Berger's approximation), $\varphi(q)$ measures the average squared slope of the plate:

$$
\varphi(q) = \tau \sum_{m=1}^{M} \lambda_m q_m^2
$$

where $\tau$ is the **tension** control and $\lambda_m = \omega_m / \omega_0$.

What force does $V'(q) = \frac{1}{2}\psi^2$ exert on mode $m$? By the chain rule:

$$
-\frac{\partial V'}{\partial q_m} = -\psi \cdot \frac{\partial \psi}{\partial q_m} = -\psi\, g_m, \qquad g = \nabla \psi
$$

For our tension term, $g_m \propto \tau \lambda_m q_m$, so the force is $-\psi\, g_m \propto -\tau^2 \!\left(\sum_j \lambda_j q_j^2\right)\!\lambda_m q_m$. That is an **extra spring** whose stiffness grows with the total vibration amplitude! Loud strike $\Rightarrow$ stiffer spring $\Rightarrow$ higher pitch $\Rightarrow$ downward glide as it decays.

## 2. Stepping Without Blowing Up: Energy Quadratization

If you plug $-\psi(q^n)\,g(q^n)$ directly into an explicit leapfrog update, strong strikes will inject phantom energy and explode to `NaN` in milliseconds.

The key idea (from Bilbao et al., DAFx 2023) is to treat $\psi$ as its **own state variable** living at half-steps $\psi^{n-\frac{1}{2}}$, coupled symmetrically to the modes:

$$
q^{n+1} - 2q^n + q^{n-1} = -\kappa q^n - \sigma k\,(q^{n+1} - q^{n-1}) - (\psi^{n+\frac{1}{2}} + \psi^{n-\frac{1}{2}})\, g^n + e f^n
$$

$$
\psi^{n+\frac{1}{2}} = \psi^{n-\frac{1}{2}} + g^n \cdot (q^{n+1} - q^{n-1})
$$

Check what happens when we multiply the first equation by $\Delta^n = q^{n+1} - q^{n-1}$ and sum over all modes $m$:

$$
(\psi^{n+\frac{1}{2}} + \psi^{n-\frac{1}{2}})\, \underbrace{g^n \cdot \Delta^n}_{\psi^{n+\frac{1}{2}} - \psi^{n-\frac{1}{2}}} = (\psi^{n+\frac{1}{2}})^2 - (\psi^{n-\frac{1}{2}})^2
$$

It **telescopes identically**! The total discrete energy is now:

$$
E^{n+\frac{1}{2}} = |q^{n+1} - q^n|^2 + \sum_{m} \kappa_m q_m^{n+1} q_m^n + (\psi^{n+\frac{1}{2}})^2 \ge 0
$$

And once the strike pulse ends ($f^n = 0$):

$$
E^{n+\frac{1}{2}} - E^{n-\frac{1}{2}} = -\sum_m \sigma_m k\,(\Delta_m^n)^2 \le 0
$$

**For ANY vector $g^n$ and ANY tension strength $\tau$, the system cannot gain energy.**

## 3. Solving Implicitly in $O(M)$ Time (Sherman–Morrison)

Wait: $\psi^{n+\frac{1}{2}}$ depends on $\Delta^n = q^{n+1} - q^{n-1}$, so $\Delta^n$ appears on both sides! Substitute $\psi^{n+\frac{1}{2}} = \psi^{n-\frac{1}{2}} + g \cdot \Delta$ into the modal equation (writing $D = \operatorname{diag}(1 + \sigma_m k)$ and $r_m = -\kappa_m q_m + 2d_m + e_m f$):

$$
D\,\Delta + (g \cdot \Delta)\, g = r - 2\psi\, g
$$

$$
\underbrace{(D + g g^\top)}_{\text{diagonal + rank 1}} \Delta = r - 2\psi\, g
$$

A diagonal matrix plus a rank-1 outer product has an **exact closed-form inverse** (the Sherman–Morrison formula)! Let $p = D^{-1} r$ be the ordinary uncoupled step from Part 2. Applying $(D + g g^\top)^{-1}$ to $r - 2\psi g$ yields:

$$
\Delta = p - c\, D^{-1} g, \qquad c = \frac{2\psi + g \cdot p}{1 + g \cdot D^{-1} g}
$$

That's it! No matrix inversion, no Newton iterations — just **two simple loops** over the modes:

```rust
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

// Single scalar coupling factor:
let c = ((2.0 * self.psi as f64 + g_dot_p) / (1.0 + g_dot_g)) as f32;

// Pass 2 (Correct): subtract c · D⁻¹ g from each mode and update ψ.
let mut work = 0.0f64;
for i in 0..n {
    let delta = self.p[i] - c * self.g[i] * self.damp[i];
    let next_d = delta - self.d[i];
    self.q[i] += next_d;
    self.d[i] = next_d;
    work += (self.g[i] as f64) * (delta as f64);
}
self.psi = (self.psi as f64 + work) as f32;
```

## 4. Run the Code

Run [`crates/dora-tutorial/examples/03_pitch_glide.rs`](https://github.com/yutannihilation/dora/blob/main/crates/dora-tutorial/examples/03_pitch_glide.rs):

```bash
cargo run --release -p dora-tutorial --example 03_pitch_glide
```

Output:

```text
Tension plate (f0 = 330 Hz, tension = 2, velocity = 1.6):
  t = 0.05 s -> mode 0 ≈  524.9 Hz ( +803 cents)
  t = 0.25 s -> mode 0 ≈  432.8 Hz ( +470 cents)
  t = 0.75 s -> mode 0 ≈  344.1 Hz (  +72 cents)
  t = 1.50 s -> mode 0 ≈  330.5 Hz (   +2 cents)
  t = 3.00 s -> mode 0 ≈  330.0 Hz (   +0 cents)
Max post-strike energy rise in any sample: 0.000e0
Wrote out/tutorial/03_pitch_glide.wav
```

Listen to `03_pitch_glide.wav`: it swoops dramatically downward right into 330 Hz, and the maximum energy rise in any sample after the strike is literally **`0.000e0`**!

## Try it yourself

- Crank `tension` up to `50.0` or `velocity` up to `10.0`. Even at absurd settings, `Max post-strike energy rise` stays zero and the engine never explodes.
- Notice what is still missing: if you use a soft 4 ms mallet, no high-frequency shimmer ever appears, because $g_m = \text{stretch}_m \cdot q_m$ is zero whenever $q_m = 0$! An unexcited high mode can never be awakened by tension alone.

Fixing that is the topic of **[Part 4 — Mode Coupling & Shimmer](04-shimmer-cascade.md)**.
