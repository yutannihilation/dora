# Physical Modeling from Scratch

Welcome! This six-part tutorial builds `dora`'s gong synthesizer from the ground up.

You do not need prior experience with PDEs, finite-difference time-domain (FDTD) methods, or modal synthesis. We start with a single mass on a spring (20 lines of Rust) and add **one physical ingredient per chapter** until we arrive at the exact algorithm inside `crates/dora-core/src/engine.rs`.

## How to follow along

1. Clone the repository and make sure you have a recent Rust toolchain (`cargo`).
2. Read a chapter, then run its matching example:

    ```bash
    cargo run --release -p dora-tutorial --example 01_mass_spring
    ```

3. Listen to the `.wav` files written to `out/tutorial/` and try the suggested parameter experiments at the end of each chapter. To hear each file as soon as it is written, build with the `play` feature and pass `--play` (on Linux this needs the ALSA headers, e.g. `libasound2-dev`):

    ```bash
    cargo run --release -p dora-tutorial --features play --example 01_mass_spring -- --play
    ```

## Chapters

0. **[Prerequisites & Math Primer](00-prerequisites.md)** — Notation cheat sheet ($q^n$, $k$, $\kappa$, $f(t)$), Newton's second law, centered finite differences, Euler's formula, discrete energy, and recommended reading.
1. **[A Single Mass on a Spring](01-mass-spring.md)** — The building block of modal synthesis: central differences, exact frequency tuning, and discrete energy.
2. **[From One Oscillator to a Vibrating Plate](02-linear-plate.md)** — Superposition of 2D plate modes, nodal lines, frequency-dependent damping, and mallet contact pulses.
3. **[Nonlinearity & Pitch Glide](03-pitch-glide.md)** — Why loud gongs go sharp, how energy quadratization ($\psi$) keeps an explicit update unconditionally stable, and the two-pass Sherman–Morrison trick.
4. **[Mode Coupling & Shimmer](04-shimmer-cascade.md)** — Moving energy from low modes to high modes in $O(M)$ time using two spatial read-outs ($u$ and $v$).
5. **[Curvature & Rising Pitch](05-domed-gong.md)** — How a central dome breaks up/down symmetry and flips a downward pitch glide into an upward one.
6. **[Completing the Instrument](06-full-gong.md)** — Perceptual ERB mode thinning, beating Japanese temple bells (除夜の鐘), and the three `f32` numerical safeguards used in `dora-core`.
