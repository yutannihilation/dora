# Part 5: Curvature & Rising Pitch

So far, our flat plate always behaves like a **hardening** spring: hitting it harder raises its pitch, so the pitch glides *downward* as it decays.

Yet smaller Chinese opera gongs (*xiaoluo*) have a raised central dome or boss — and when you strike them, their pitch starts **flat** and glides **upward**!

How can a single scalar $\psi$ produce *both* downward and upward pitch glides?

## 1. Breaking Up/Down Symmetry

A flat plate is symmetric: pushing it $+1\text{ mm}$ up stores the exact same elastic energy as pushing it $-1\text{ mm}$ down. Mathematically, its potential energy only contains **even** powers of displacement ($q^2, q^4$).

A **domed** (curved) shell breaks that symmetry! Pushing the dome inward flattens it (easy, softer), while pushing it outward stretches it further (stiffer). That asymmetry introduces a **linear** term $2\beta\, q_0$ inside our scalar $\varphi(q)$:

$$
\varphi(q) = \tau \sum_m \lambda_m q_m^2 + \gamma\, u v + 2\beta\, q_0
$$

Now expand the potential energy $V'(q) = \frac{1}{2}\psi^2$ for the fundamental mode $q_0$ alone:

$$
\frac{1}{2}(\tau \lambda_0 q_0^2 + 2\beta q_0)^2 = \underbrace{2\beta^2 q_0^2}_{\text{extra linear stiffness}} + \underbrace{2\beta \tau \lambda_0 q_0^3}_{\text{quadratic force!}} + \underbrace{\frac{1}{2}\tau^2 \lambda_0^2 q_0^4}_{\text{cubic hardening}}
$$

Look at the two new terms:

1. **A cubic potential term ($\propto q_0^3$)**, which yields a **quadratic force ($\propto q_0^2$)** in the ODE. In nonlinear vibration theory (the Helmholtz–Duffing oscillator), a quadratic nonlinearity *always softens* the oscillation frequency at large amplitude, whereas a cubic nonlinearity *hardens* it!
2. **An extra linear stiffness ($4\beta^2$)** on mode 0.

## 2. Compensating the Linear Stiffness

If we just added $2\beta q_0$ to $\varphi(q)$, the extra $4\beta^2$ stiffness would raise the gong's resting pitch!

To keep the final resting pitch fixed at $f_0$, we parameterize the dome by $\chi \in [0, 0.85]$ — the **fraction** of mode 0's linear stiffness that comes from the dome — and subtract that exact share from $\kappa_0$:

$$
\text{dome} = \frac{1}{2}\sqrt{\chi\,\kappa_0}, \qquad \kappa_0^{\text{flat}} = (1 - \chi)\,\kappa_0
$$

Then at small amplitudes, total stiffness is $\kappa_0^{\text{flat}} + 4\cdot\text{dome}^2 = (1 - \chi)\kappa_0 + \chi\kappa_0 = \kappa_0$, so the resting pitch never moves!

A classic perturbation analysis of this single-mode system predicts that the quadratic softening overtakes the cubic hardening right around **$\chi \approx 0.2$**:

- $\chi < 0.2$: **hardening** — pitch starts sharp and falls.
- $\chi \approx 0.2$: **neutral** — nearly flat pitch.
- $\chi > 0.2$: **softening** — pitch starts flat and **rises**!

## 3. Just Two Lines in the Engine

In Pass 1, the gradient of $2\beta\, q_0$ with respect to $q_0$ is simply the constant `self.dome`:

```rust
let mut g = self.stretch[i] * q + v * self.couple_a[i] + u * self.couple_c[i];
if i == 0 {
    g += self.dome;
}
```

And during initialization:

```rust
plate.dome = 0.5 * (curvature * plate.kappa[0]).sqrt();
plate.kappa[0] *= 1.0 - curvature;
```

Everything else in the energy-conserving two-pass solver stays identical!

## 4. Run the Code

Run [`crates/dora-tutorial/examples/05_domed_gong.rs`](https://github.com/yutannihilation/dora/blob/main/crates/dora-tutorial/examples/05_domed_gong.rs):

```bash
cargo run --release -p dora-tutorial --example 05_domed_gong
```

Output:

```text
Flat opera gong   (curvature = 0.00): start = 359.4 Hz (+148 cents) -> end = 330.0 Hz (  +0 cents)
Domed opera gong  (curvature = 0.45): start = 274.1 Hz (-321 cents) -> end = 330.0 Hz (  -0 cents)
```

Both gongs settle at **330.0 Hz (`0 cents`)**, yet the flat one swoops down from `+148 cents` while the domed one glides up from `-321 cents`!

Listen to `05_opera_falling.wav` and `05_opera_rising.wav` back-to-back to hear the unmistakable pair of Chinese opera gongs.

## Try it yourself

- Sweep `curvature` across `0.0, 0.15, 0.20, 0.35, 0.60` and watch the starting offset cross smoothly from positive cents through zero to negative cents.
- Notice what happens if you set `curvature = 0.99` and strike hard: because $\kappa_0^{\text{flat}}$ becomes tiny, the dome can snap through (oil-canning / buckling) briefly before settling!

Next up: **[Part 6 — Completing the Instrument: ERB Selection, Temple Bells & Float32 Safeguards](06-full-gong.md)**.
