# dora

A gong, tam-tam and temple-bell synthesiser by physical modelling, written in Rust. 銅鑼 (dora) is the Japanese word for gong.

The instrument is a bank of damped resonators, one per vibration mode of a plate or bell, plus one nonlinear term shared by all of them. That term gives a gong its pitch glide and its delayed high-frequency swell. The update is explicit and cannot gain energy, however hard it is driven. [docs/theory.html](docs/theory.html) explains the physics and the algorithm with figures and sound clips.

## Try it

Play it live, with a slider per parameter (space bar strikes):

```bash
cargo run --release -p dora-play
```

Render a preset to `out/<preset>.wav`:

```bash
cargo run --release -p dora-cli -- render --preset temple-bell
```

List the presets, or override parameters:

```bash
cargo run --release -p dora-cli -- presets
```

```bash
cargo run --release -p dora-cli -- render --preset tam-tam --set pitch=50 --set shimmer=25 --vel 2 -o out/big.wav
```

`dora-cli --help` lists every command and parameter.

## Layout

| Path | What it is |
|---|---|
| `crates/dora-core` | The engine. `no_std`, no allocation, `f32` state: meant to be carried to a microcontroller. |
| `crates/dora-cli` | Renders WAV files, prints mode tables, benchmarks, and runs the stability stress grid. |
| `crates/dora-play` | A window with sliders, playing through the default audio device. |
| `crates/dora-tutorial` | Six standalone Rust examples walking through the physical model from scratch (`01_mass_spring` to `06_full_gong`). |
| `tools/verify` | Python scripts that measure the engine and regenerate the figures, clips and numbers of the theory page. |
| `docs` | Step-by-step Markdown tutorial (`docs/tutorial/`) and theory page (`theory.tpl.html` → `theory.html`), built with Zensical. |

## Checking it

```bash
cargo build --release
```

```bash
uv run --with numpy --with scipy tools/verify/verify.py
```

`verify.py` renders through `dora-cli` and checks pitch accuracy, stability under extreme settings, glide, swell, the temple bell's beat and decay, and cost. It writes what it measured to `tools/verify/numbers.json`. To rebuild the theory page from those measurements:

```bash
uv run --with numpy --with scipy --with matplotlib tools/verify/figs.py
```

```bash
python3 tools/verify/build_docs.py
```

Commit the rebuilt `docs/` and push to `main`: `.github/workflows/pages.yml` builds and publishes the documentation site (tutorial + `theory.html`) with [Zensical](https://zensical.org/) to GitHub Pages (set Settings → Pages → Source to "GitHub Actions" once).

Preview the tutorial site locally:

```bash
uv run --with zensical zensical serve
```

Run any step-by-step tutorial example:

```bash
cargo run --release -p dora-tutorial --example 01_mass_spring
```

To also hear the result on the default audio device, build with the `play` feature and pass `--play` (on Linux this needs the ALSA headers, e.g. `libasound2-dev`):

```bash
cargo run --release -p dora-tutorial --features play --example 01_mass_spring -- --play
```

## Limits

- The nonlinear term is a simplification of the von Kármán plate equations chosen to cost one pass over the modes. It has not been compared with a full plate simulation or with recordings.
- The temple-bell partial ratios come from summaries of the literature, not from the papers themselves.
- Nothing has been run on a microcontroller yet. Three running sums per sample use `f64`, which a port to a single-precision target has to revisit.
- One voice: striking again adds to the motion already there.

## Sources

- S. Bilbao, C. Webb, Z. Wang, M. Ducceschi, [Real-Time Gong Synthesis](https://www.dafx.de/paper-archive/2023/DAFx23_paper_19.pdf), DAFx 2023.
- A. Chaigne, C. Touzé, O. Thomas, [Nonlinear vibrations and chaos in gongs and cymbals](https://perso.ensta-paris.fr/~touze/PDF/ChaosGong.pdf), Acoust. Sci. & Tech. 26(5), 2005.
- É. Gillet, [Rings resonator](https://github.com/pichenettes/eurorack/blob/master/rings/dsp/resonator.cc), Mutable Instruments.
