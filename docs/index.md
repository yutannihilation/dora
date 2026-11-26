# dora — Physical Modeling Gong Synthesis

**dora** (銅鑼, the Japanese word for gong) is a gong, tam-tam, and temple-bell synthesizer written in Rust (`no_std`, zero heap allocation).

The instrument is a bank of damped resonators — one per vibration mode of a plate or bell — coupled by a single nonlinear scalar shared across all of them. That single scalar turns a linear bell into a gong with pitch glide, delayed high-frequency bloom (shimmer), and unconditional numerical stability.

## Where to start

<div class="grid cards" markdown>

-   **Step-by-Step Tutorial (From Scratch)**

    Build the entire physical model from a single mass-on-a-spring up to the full nonlinear gong in six runnable Rust chapters.

    [Start Part 1: Mass on a Spring →](tutorial/01-mass-spring.md)

-   **Theory & Measurements Reference**

    Read the concise mathematical derivation, sound clips, spectrograms, and stress-test measurements of the production engine.

    [Open theory.html →](theory.html)

</div>

## Tutorial Roadmap

| Part | Concept | What you build & hear | Runnable example |
|---|---|---|---|
| [1. Mass on a Spring](tutorial/01-mass-spring.md) | Discretizing a damped oscillator, exact tuning, discrete energy | A pure 220 Hz decaying sine wave with provably non-increasing energy | `01_mass_spring` |
| [2. Linear Plate](tutorial/02-linear-plate.md) | 2D plate modes, strike & pickup positions, mallet pulse width | A metallic bell/chime (soft vs. hard mallet) | `02_linear_plate` |
| [3. Tension & Pitch Glide](tutorial/03-pitch-glide.md) | Berger stretching, energy quadratization ($\psi$), Sherman–Morrison rank-1 step | A flat gong whose pitch glides downward after a hard strike | `03_pitch_glide` |
| [4. Coupling & Shimmer](tutorial/04-shimmer-cascade.md) | Cross-mode coupling ($\gamma u v$), $O(M)$ energy cascade | A tam-tam struck with a soft mallet that blooms into high-frequency shimmer | `04_shimmer_cascade` |
| [5. Curvature & Rising Pitch](tutorial/05-domed-gong.md) | Domed gong symmetry breaking ($2\beta q_0$), stiffness compensation | A Chinese opera gong whose pitch glides *upward* | `05_domed_gong` |
| [6. Completing the Instrument](tutorial/06-full-gong.md) | ERB mode selection, beating temple bells (除夜の鐘), `f32` safeguards | A beating temple bell from scratch & the full `dora-core` tam-tam | `06_full_gong` |

## Running the examples locally

Every chapter corresponds to a standalone Rust example in [`crates/dora-tutorial/examples/`](https://github.com/yutannihilation/dora/tree/main/crates/dora-tutorial/examples) with zero external dependencies:

```bash
cargo run --release -p dora-tutorial --example 01_mass_spring
```

Each example writes normalized 32-bit float `.wav` files into `out/tutorial/` and prints physical measurements (energy conservation, instantaneous pitch in cents, or high-frequency band bloom) right to your terminal.
