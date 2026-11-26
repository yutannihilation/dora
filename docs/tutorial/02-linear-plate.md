# Part 2: From One Oscillator to a Vibrating Plate

A single oscillator sounds like a pure tuning fork. A metal plate — like a small bell, cymbal, or flat gong — vibrates in **hundreds of modes simultaneously**, at frequencies that are *not* integer multiples of each other.

In this chapter we turn our single oscillator into a bank of 48 plate modes, give it a realistic mallet strike, and hear our first metallic instrument.

## 1. Eigenmodes of a Rectangular Plate

Small transverse vibrations $w(x, y, t)$ of a thin flat plate obey the Kirchhoff–Love biharmonic wave equation:

$$
\frac{\partial^2 w}{\partial t^2} + D\,\nabla^4 w = F(x, y, t)
$$

For a rectangular plate of aspect ratio $\alpha = L_y / L_x$ with simply supported edges (pinned at the boundary, free to tilt), the spatial eigenfunctions are products of sine waves indexed by integers $m, n \in \{1, 2, 3, \dots\}$:

$$
\Phi_{mn}(x, y) = \sin(m\pi x)\,\sin(n\pi y), \qquad x, y \in [0, 1]
$$

And their natural frequencies grow with the **squares** of the mode numbers:

$$
f_{mn} = f_0 \cdot \frac{m^2 + n^2 / \alpha^2}{1 + 1 / \alpha^2}
$$

where $f_0 = f_{11}$ is the fundamental frequency.

Because $f_{mn}$ depends on $m^2 + n^2/\alpha^2$ (not just $m$ like a string!), the partials are **inharmonic** and pack together densely. For $\alpha = 1.37$, the lowest ratios are:

```text
1.00x, 2.04x, 2.96x, 3.78x, 4.00x, 5.74x, 6.21x, 6.22x ...
```

That inharmonicity is immediately recognizable as *metal* rather than a plucked string.

## 2. Modal Decomposition: Projection In, Sum Out

Write the plate's motion as a weighted sum of its mode shapes:

$$
w(x, y, t) = \sum_{i=1}^{M} q_i(t)\,\Phi_i(x, y)
$$

Because the eigenfunctions $\Phi_i$ are orthogonal, substituting this sum into the plate PDE splits it into $M$ **completely independent** oscillators — each identical to the one we built in Part 1:

$$
\ddot{q}_i + 2\sigma_i \dot{q}_i + \omega_i^2 q_i = e_i\, f(t)
$$

Two geometric weights connect the 2D plate to each 1D oscillator:

1. **Strike weight** $e_i = \Phi_i(x_s, y_s)$: How strongly a blow at $(x_s, y_s)$ pushes mode $i$. If you strike on a *nodal line* where $\Phi_i(x_s, y_s) = 0$, that mode is not excited at all!
2. **Pickup weights** $o_{L,i} = \Phi_i(x_L, y_L)$ and $o_{R,i} = \Phi_i(x_R, y_R)$: Reading the plate's velocity at two different points gives a natural **stereo image** with zero extra filters.

## 3. Frequency-Dependent Damping

Real metal loses energy faster at high frequencies (thermoelastic and air-radiation losses). Instead of giving every mode the same $T_{60}$, we interpolate the decay rate $\sigma(f)$ linearly between $0\text{ Hz}$ and $5\text{ kHz}$:

$$
\sigma(f) = \sigma_0 + (\sigma_{5\text{k}} - \sigma_0)\frac{f}{5000}
$$

With $T_{60}(0) = 8\text{ s}$ and $T_{60}(5\text{ kHz}) = 1.5\text{ s}$, high partials shimmer briefly during the attack while the low body rings on.

## 4. The Mallet Contact Pulse

In Part 1 we used a 1-sample impulse, which has a completely flat spectrum — like hitting metal with a microscopic steel needle. A real mallet stays in contact with the plate for a duration $T$ (from ~0.3 ms for a hard wooden beater to 4–8 ms for a soft felt gong mallet).

We model the contact force with a smooth raised-sine pulse:

$$
f(t) = \begin{cases} F \sin^2\!\left(\dfrac{\pi t}{T}\right), & 0 \le t \le T \\ 0, & \text{otherwise} \end{cases}
$$

Its spectrum rolls off sharply above $f \approx 2/T$:

- **0.3 ms (hard beater)**: pushes energy cleanly past 5 kHz — bright, ringing attack.
- **4.0 ms (soft felt mallet)**: puts almost *nothing* above 1 kHz — dark, muffled thud.

```rust
let force = if n < pulse_len {
    let s = (PI * n as f32 / pulse_len as f32).sin();
    (s * s) / pulse_len as f32
} else {
    0.0
};
```

## 5. Run the Code

Run [`crates/dora-tutorial/examples/02_linear_plate.rs`](https://github.com/yutannihilation/dora/blob/main/crates/dora-tutorial/examples/02_linear_plate.rs):

```bash
cargo run --release -p dora-tutorial --example 02_linear_plate
```

Output:

```text
First 8 plate modes (f0 = 180 Hz, alpha = 1.37):
  mode  0:   180.0 Hz (ratio  1.00x), strike weight = +0.881
  mode  1:   367.7 Hz (ratio  2.04x), strike weight = +0.492
  mode  2:   532.3 Hz (ratio  2.96x), strike weight = +0.700
  mode  3:   680.5 Hz (ratio  3.78x), strike weight = -0.607
  mode  4:   720.0 Hz (ratio  4.00x), strike weight = +0.391
  mode  5:  1032.8 Hz (ratio  5.74x), strike weight = -0.482
  mode  6:  1118.5 Hz (ratio  6.21x), strike weight = -0.830
  mode  7:  1119.5 Hz (ratio  6.22x), strike weight = -0.325
Wrote out/tutorial/02_plate_soft.wav (mallet = 4 ms)
Wrote out/tutorial/02_plate_hard.wav (mallet = 0.3 ms)
```

Listen to both files:

- `02_plate_hard.wav` sounds like a crisp metallic bell or chime.
- `02_plate_soft.wav` sounds like a dark, muffled hum — and **never gets brighter**, no matter how hard you hit it!

Why? Because in a linear system, modes cannot talk to each other. Scaling the strike force by 10× just scales the output by 10× with the exact same spectrum and pitch.

To turn a bell into a gong, we need **nonlinearity**.

## Try it yourself

- Change `strike_pos` to `(0.5, 0.5)` (dead center of the plate). Notice that every mode with even $m$ or even $n$ gets `strike weight = 0.000` — the sound becomes much hollower!
- Change `alpha` from `1.37` to `1.0` (a square plate) and notice how pairs $(m, n)$ and $(n, m)$ collapse onto identical frequencies.

Next up: **[Part 3 — Nonlinearity & Pitch Glide](03-pitch-glide.md)**.
