# Part 4: Mode Coupling & Shimmer

Strike a large orchestral tam-tam with a soft felt mallet:

1. At $t = 0\text{ s}$, the sound is dark and low — the soft mallet only excites the lowest modes below ~500 Hz.
2. Over the next **100–400 milliseconds**, long after the mallet has left the bronze, energy cascades upward from the low modes into the middle and high modes. The sound *blooms* into a bright, shimmering wash (or a roaring crash if struck hard).

In Part 3, our tension term $\varphi_{\text{tension}}(q) = \tau \sum_m \lambda_m q_m^2$ could not do this, because its gradient $g_m \propto q_m$ is zero for any high mode that starts at rest ($q_m = 0$).

To move energy *between* modes, $\varphi(q)$ needs **cross-terms** $q_i q_j$ ($i \ne j$).

## 1. Cross-Mode Coupling in $O(M)$ Time

A general quadratic form $q^\top H q = \sum_{i,j} H_{ij} q_i q_j$ costs $O(M^2)$ operations per sample. Can we couple *every* pair of modes in just $O(M)$ operations?

Yes — take the **product of two weighted sums** (a rank-1 / rank-2 bilinear form):

$$
\varphi_{\text{couple}}(q) = \gamma \cdot u(q) \cdot v(q), \qquad u = \sum_{m=1}^{M} a_m q_m, \quad v = \sum_{m=1}^{M} c_m q_m
$$

Think of $u$ and $v$ as two spatial read-out sensors at different points on the plate:

- $a_m = \Phi_m(x_a, y_a)$ is a **flat** displacement read-out.
- $c_m \propto \gamma\,(\omega_m / \omega_0)\,\Phi_m(x_c, y_c)$ is a **high-frequency-weighted** read-out.

What is the gradient of $\varphi_{\text{couple}}$ with respect to mode $m$? By the product rule:

$$
\frac{\partial}{\partial q_m}(u \cdot v) = v\, a_m + u\, c_m
$$

Look at the magic in that one line:

- Even if a high mode starts completely at rest ($q_m = 0$), **$v\, a_m + u\, c_m$ is non-zero** whenever the low modes are moving ($u \ne 0$ or $v \ne 0$)!
- The force on mode $m$ is $-\psi\, g_m \propto -(u v)(v a_m + u c_m)$, which is a **cubic product of sums** over all modes. Multiplying three sinusoids creates every triple sum and difference frequency $\omega_i \pm \omega_j \pm \omega_k$.
- Whenever one of those combination frequencies lands near another mode's natural frequency $\omega_m$, that mode resonates and absorbs energy. Low modes feed mid modes, which in turn feed high modes: a **chaotic energy cascade**.

!!! note "Why two different weightings ($a$ and $c$)?"
    If you set $a = c$ (so $\varphi = \gamma u^2$), then $\psi \ge 0$ always, which creates a huge average stiffening alongside the coupling — you cannot get a shimmer without an octave of pitch glide! Using two distinct points with $c_m \propto \omega_m$ gives strong high-frequency transfer while keeping the pitch glide small and independently controllable by $\tau$.

## 2. The Code Change Is Just Three Lines

Because our energy-quadratization proof from Part 3 holds for **any** gradient vector $g^n$, the entire two-pass solver stays unchanged! We simply add `v * couple_a[i] + u * couple_c[i]` to `g`, and accumulate `next_u` and `next_v` in Pass 2:

```rust
// Pass 1:
let g = self.stretch[i] * q + v * self.couple_a[i] + u * self.couple_c[i];

// Pass 2:
next_u += self.couple_a[i] * new_q;
next_v += self.couple_c[i] * new_q;
```

No extra pass over the modes, no extra stability risk: the discrete energy $E = |q^{n+1} - q^n|^2 + \sum \kappa_m q_m^{n+1} q_m^n + \psi^2$ is still provably non-increasing!

## 3. Run the Code

Run [`crates/dora-tutorial/examples/04_shimmer_cascade.rs`](https://github.com/yutannihilation/dora/blob/main/crates/dora-tutorial/examples/04_shimmer_cascade.rs), which strikes a 62 Hz plate with a **soft 4 ms felt mallet** at two velocities:

```bash
cargo run --release -p dora-tutorial --example 04_shimmer_cascade
```

Output:

```text
=== Soft strike (vel = 0.7, shimmer = 18) ===
time (s)  >2 kHz level (dB)
    0.02             -65.7
    0.10             -53.2
    0.25             -52.7
    0.50             -54.0
    1.00             -59.1
    2.00             -70.5
Wrote out/tutorial/04_shimmer_soft.wav

=== Hard strike (vel = 2, shimmer = 18) ===
time (s)  >2 kHz level (dB)
    0.02             -54.0
    0.10             -45.4
    0.25             -41.9
    0.50             -43.2
    1.00             -50.7
    2.00             -64.2
Wrote out/tutorial/04_shimmer_hard.wav
```

Look at the numbers: at $t = 0.02\text{ s}$ (right after the 4 ms mallet leaves the plate), energy above 2 kHz is very quiet (`-65.7 dB`). By $t = 0.25\text{ s}$, with **zero external input**, the high-frequency band has risen by **+13 dB** as energy cascades upward from the fundamental!

Listen to `04_shimmer_soft.wav` vs. `04_shimmer_hard.wav`: it is unmistakably a tam-tam!

## Try it yourself

- Set `shimmer = 0.0` and re-run: the `>2 kHz level` will only ever fall after $t = 0.02\text{ s}$.
- Try `velocity = 3.0` to hear the plate cross from a gentle shimmer into a full broadband crash.

Next up: **[Part 5 — Curvature & Rising Pitch](05-domed-gong.md)**.
