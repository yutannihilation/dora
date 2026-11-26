"""Renders the figures and audio clips of docs/theory.html from the built dora-cli.

    uv run --with numpy --with scipy --with matplotlib tools/verify/figs.py

Audio clips need ffmpeg on the PATH; without it they are skipped.
"""
import os
import shutil
import subprocess

import matplotlib
import numpy as np

matplotlib.use("Agg")
import matplotlib.pyplot as plt

import measure as m

DOCS = os.path.join(m.ROOT, "docs")
FIG = os.path.join(DOCS, "figures")
INK, ACCENT, TEAL, MUTED = "#1f2933", "#c2410c", "#0f766e", "#9aa5b1"
plt.rcParams.update({"font.size": 9, "axes.spines.top": False, "axes.spines.right": False, "savefig.dpi": 110, "figure.facecolor": "white"})

# name, preset, overrides, velocity (None: the preset's)
CLIPS = [
    ("tam-tam-soft", "tam-tam", [], 0.3), ("tam-tam-medium", "tam-tam", [], 1.0), ("tam-tam-hard", "tam-tam", [], 2.5),
    ("tam-tam-no-shimmer", "tam-tam", ["shimmer=0"], 1.0),
    ("deep-tam-tam-soft", "deep-tam-tam", [], 0.4), ("deep-tam-tam-hard", "deep-tam-tam", [], 1.5),
    ("opera-gong-falling", "opera-gong-falling", [], None), ("opera-gong-rising", "opera-gong-rising", [], None),
    ("temple-bell", "temple-bell", [], None), ("great-temple-bell", "great-temple-bell", [], None),
    ("bell", "bell", [], None), ("crash", "crash", [], None),
]


def save(fig, name):
    fig.tight_layout()
    fig.savefig(os.path.join(FIG, name))
    plt.close(fig)


def clips():
    """Renders every clip; returns {name: (rate, left channel)}."""
    os.makedirs(os.path.join(DOCS, "audio"), exist_ok=True)
    sounds = {}
    for name, preset, sets, velocity in CLIPS:
        sounds[name] = m.render("clip_" + name, preset=preset, sets=sets, vel=velocity)
        if shutil.which("ffmpeg"):
            subprocess.run(["ffmpeg", "-loglevel", "error", "-y", "-i", os.path.join(m.OUT, f"clip_{name}.wav"),
                            "-c:a", "aac", "-b:a", "96k", os.path.join(DOCS, "audio", name + ".m4a")], check=True)
    return sounds


def spectrograms(sounds):
    panels = [("tam-tam-no-shimmer", "shimmer off"), ("tam-tam-soft", "soft strike"), ("tam-tam-medium", "medium strike"), ("tam-tam-hard", "hard strike")]
    fig, axes = plt.subplots(1, 4, figsize=(10.5, 2.9), sharey=True)
    for ax, (name, label) in zip(axes, panels):
        rate, x = sounds[name]
        f, t, power = m.spectrogram(x, rate)
        top = 10 * np.log10(power.max())
        ax.pcolormesh(t, f / 1000, 10 * np.log10(power + 1e-14), vmin=top - 85, vmax=top, cmap="magma", shading="auto", rasterized=True)
        ax.set_xlim(0, 5); ax.set_ylim(0, 9); ax.set_title(label); ax.set_xlabel("time (s)")
    axes[0].set_ylabel("frequency (kHz)")
    save(fig, "spectrograms.png")

    fig, ax = plt.subplots(1, 2, figsize=(9, 2.8))
    for (name, label), colour in zip(panels, [MUTED, TEAL, ACCENT, INK]):
        s = m.swell(sounds[name][1], sounds[name][0])
        ax[0].plot(s["t"], s["high_db"], color=colour, label=label, lw=1.3)
        ax[1].plot(s["t"], s["centroid"], color=colour, lw=1.3)
    ax[0].set_xlim(0, 3); ax[0].set_ylim(-90, 0); ax[0].set_xlabel("time (s)"); ax[0].set_ylabel("energy above 2 kHz (dB re. peak total)"); ax[0].legend(frameon=False, fontsize=8)
    ax[1].set_xlim(0, 3); ax[1].set_yscale("log"); ax[1].set_xlabel("time (s)"); ax[1].set_ylabel("spectral centroid (Hz)")
    save(fig, "swell.png")


def track(x, rate, low, high, window, hop=1024):
    times, freqs = [], []
    for i in range(0, len(x) - window, hop):
        times.append((i + window / 2) / rate)
        freqs.append(m.peak_frequency(x, rate, i / rate, low, high, window=window))
    return np.array(times), np.array(freqs)


def glide(sounds):
    fig, ax = plt.subplots(1, 2, figsize=(9, 2.8))
    for curvature, colour in zip((0.0, 0.2, 0.4, 0.6, 0.8), plt.cm.viridis(np.linspace(0.05, 0.85, 5))):
        rate, x = m.render(f"glide{curvature}", sets=m.REFERENCE + ["tension=0.3", f"curvature={curvature}"], vel=1, secs=8)
        t, f = track(x, rate, 55, 120, 8192, hop=2048)
        ax[0].plot(t, m.cents(f, f[-1]), color=colour, label=f"curvature {curvature}", lw=1.3)
    ax[0].axhline(0, color=MUTED, lw=0.6); ax[0].set_xlim(0, 4); ax[0].set_xlabel("time (s)"); ax[0].set_ylabel("fundamental (cents re. final)")
    ax[0].legend(frameon=False, fontsize=7, ncol=2); ax[0].set_title("80 Hz plate, tension 0.3")
    for name, colour, label in (("opera-gong-falling", ACCENT, "flat"), ("opera-gong-rising", TEAL, "domed (curvature 0.38)")):
        rate, x = sounds[name]
        t, f = track(x, rate, 180, 480, 4096)
        ax[1].plot(t, m.cents(f, 330), color=colour, label=label, lw=1.3)
    ax[1].axhline(0, color=MUTED, lw=0.6); ax[1].set_xlim(0, 2.5); ax[1].set_xlabel("time (s)"); ax[1].set_ylabel("fundamental (cents re. 330 Hz)")
    ax[1].legend(frameon=False, fontsize=8); ax[1].set_title("opera-gong presets")
    save(fig, "glide.png")


def modes():
    pitch, aspect = 62.0, 1.37
    norm = 1 + 1 / aspect ** 2
    every = np.array(sorted(pitch * (a * a + b * b / aspect ** 2) / norm for a in range(1, 80) for b in range(1, 80)))
    every = every[every < 14000]
    _, out, _ = m.cli("modes", "--preset", "tam-tam")
    kept = np.array([float(line.split()[1]) for line in out.splitlines()[1:]])
    fig, ax = plt.subplots(1, 2, figsize=(9, 2.6), gridspec_kw={"width_ratios": [1.6, 1]})
    ax[0].vlines(every, 0, 1, color=MUTED, lw=0.5); ax[0].vlines(kept, 1.15, 2.15, color=ACCENT, lw=0.8)
    ax[0].set_xscale("log"); ax[0].set_xlim(50, 15000); ax[0].set_yticks([0.5, 1.65])
    ax[0].set_yticklabels([f"all plate modes ({len(every)})", f"kept ({len(kept)})"]); ax[0].set_xlabel("frequency (Hz)")
    ax[0].spines["left"].set_visible(False); ax[0].tick_params(left=False)
    f = np.linspace(0, 14000, 200)
    low, high = np.log(1000) / 14, np.log(1000) / 3
    ax[1].plot(f / 1000, np.log(1000) / (low + (high - low) * f / 5000), color=INK); ax[1].scatter([0, 5], [14, 3], color=ACCENT, zorder=3, s=18)
    ax[1].set_xlabel("frequency (kHz)"); ax[1].set_ylabel("T60 (s)"); ax[1].set_ylim(0, 15)
    save(fig, "modes.png")

    fig, axes = plt.subplots(1, 6, figsize=(9, 1.75))
    gx, gy = np.meshgrid(np.linspace(0, 1, 60), np.linspace(0, 1, 82))
    lowest = sorted(((a * a + b * b / aspect ** 2) / norm, a, b) for a in range(1, 6) for b in range(1, 6))[:6]
    for ax, (ratio, a, b) in zip(axes, lowest):
        ax.imshow(np.sin(a * np.pi * gx) * np.sin(b * np.pi * gy), cmap="RdBu_r", vmin=-1, vmax=1, aspect="equal")
        ax.set_xticks([]); ax.set_yticks([]); ax.set_title(f"({a},{b})  {ratio:.2f}·f₀", fontsize=8)
        for spine in ax.spines.values():
            spine.set_visible(True); spine.set_color(MUTED)
    save(fig, "shapes.png")


def strike():
    fig, ax = plt.subplots(1, 2, figsize=(9, 2.5))
    for length, colour in ((0.3, TEAL), (1.2, ACCENT), (4.0, INK)):
        t = np.linspace(0, 5, 2000)
        ax[0].plot(t, np.where(t < length, np.sin(np.pi * t / length) ** 2, 0), color=colour, label=f"T = {length} ms", lw=1.3)
        n = int(length * 48)
        spectrum = np.abs(np.fft.rfft(np.sin(np.pi * np.arange(n) / n) ** 2, 1 << 16))
        ax[1].plot(np.fft.rfftfreq(1 << 16, 1 / 48000) / 1000, 20 * np.log10(spectrum / spectrum[0] + 1e-9), color=colour, lw=1.3)
    ax[0].set_xlabel("time (ms)"); ax[0].set_ylabel("force"); ax[0].legend(frameon=False, fontsize=8)
    ax[1].set_xlim(0, 12); ax[1].set_ylim(-80, 3); ax[1].set_xlabel("frequency (kHz)"); ax[1].set_ylabel("excitation spectrum (dB)")
    save(fig, "strike.png")


def temple_bell(sounds):
    rate, x = sounds["temple-bell"]
    f, t, power = m.spectrogram(x, rate, window=8192, hop=1024)
    top = 10 * np.log10(power.max())
    fig, ax = plt.subplots(1, 2, figsize=(9.5, 3))
    ax[0].pcolormesh(t, f, 10 * np.log10(power + 1e-14), vmin=top - 80, vmax=top, cmap="magma", shading="auto", rasterized=True)
    ax[0].set_ylim(0, 2000); ax[0].set_xlim(0, 25); ax[0].set_xlabel("time (s)"); ax[0].set_ylabel("frequency (Hz)")
    seconds = np.arange(len(x)) / rate
    reference = None
    for low, high, label, colour in ((88, 137.5, "fundamental (110 Hz)", ACCENT), (242, 308, "2.5 × partial", TEAL), (900, 4000, "above 900 Hz", INK)):
        level = 20 * np.log10(m.band_envelope(x, rate, low, high) + 1e-9)
        reference = level.max() if reference is None else reference
        ax[1].plot(seconds[::64], (level - reference)[::64], color=colour, lw=1.1, label=label)
    ax[1].set_xlim(0, 25); ax[1].set_ylim(-70, 3); ax[1].set_xlabel("time (s)"); ax[1].set_ylabel("level (dB)"); ax[1].legend(frameon=False, fontsize=8)
    save(fig, "temple_bell.png")


if __name__ == "__main__":
    os.makedirs(FIG, exist_ok=True)
    sounds = clips()
    spectrograms(sounds)
    glide(sounds)
    modes()
    strike()
    temple_bell(sounds)
    print("figures:", sorted(os.listdir(FIG)))
    print("audio:", sorted(os.listdir(os.path.join(DOCS, "audio"))))
