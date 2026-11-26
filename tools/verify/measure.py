"""Measurements shared by verify.py and figs.py.

`render` returns the left channel; pass `channel=1` for the right.
"""
import os
import subprocess

import numpy as np
from scipy.io import wavfile
from scipy.signal import butter, hilbert, sosfiltfilt, stft

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
CLI = os.path.join(ROOT, "target", "release", "dora-cli")
OUT = os.path.join(ROOT, "out", "verify")

# The 80 Hz plate used for the pitch and glide measurements.
REFERENCE = ["pitch=80", "modes=68", "decay=12", "damping=2.5", "mallet=3", "shimmer=0", "curvature=0"]


def cli(*args):
    """Runs dora-cli and returns (exit code, stdout, stderr)."""
    done = subprocess.run([CLI, *map(str, args)], capture_output=True, text=True, cwd=ROOT)
    return done.returncode, done.stdout, done.stderr


def render(name, preset="tam-tam", sets=(), vel=None, secs=None, channel=0):
    """Renders one strike and returns (sample rate, one channel as float64)."""
    os.makedirs(OUT, exist_ok=True)
    path = os.path.join(OUT, name + ".wav")
    args = ["render", "--preset", preset, "-o", path]
    for item in sets:
        args += ["--set", item]
    if vel is not None:
        args += ["--vel", vel]
    if secs is not None:
        args += ["--secs", secs]
    code, _, err = cli(*args)
    if code != 0:
        raise RuntimeError(err)
    rate, data = wavfile.read(path)
    return rate, data[:, channel].astype(np.float64)


def peak_frequency(x, rate, start, low, high, window=16384):
    """Frequency of the strongest spectral peak between low and high, from a window starting at `start` seconds."""
    i = int(start * rate)
    spectrum = np.abs(np.fft.rfft(x[i:i + window] * np.hanning(window), 1 << 19))
    freqs = np.fft.rfftfreq(1 << 19, 1 / rate)
    inside = np.flatnonzero((freqs > low) & (freqs < high))
    k = inside[np.argmax(spectrum[inside])]
    # Parabolic interpolation of the log spectrum: a bin is 2 cents wide at 80 Hz.
    a, b, c = np.log(spectrum[k - 1:k + 2] + 1e-300)
    return freqs[k] + 0.5 * (a - c) / (a - 2 * b + c) * (freqs[1] - freqs[0])


def cents(freq, reference):
    return 1200 * np.log2(freq / reference)


def spectrogram(x, rate, window=2048, hop=256):
    f, t, z = stft(x, rate, nperseg=window, noverlap=window - hop, window="hann")
    return f, t, np.abs(z) ** 2


def swell(x, rate, split=2000.0):
    """How the band above `split` builds up after the strike.

    Returns the rise in dB over its level at 30 ms, the time of its peak, its
    peak level relative to the peak of the total, and the largest spectral centroid in the first 3 s.
    """
    f, t, power = spectrogram(x, rate)
    high = 10 * np.log10(np.maximum(power[f > split].sum(0), 1e-30))
    total = 10 * np.log10(np.maximum(power.sum(0), 1e-30))
    early = high[np.argmin(np.abs(t - 0.03))]
    centroid = (f[:, None] * power).sum(0) / np.maximum(power.sum(0), 1e-30)
    return {
        "rise_db": float(high.max() - early),
        "peak_s": float(t[np.argmax(high)]),
        "level_db": float(high.max() - total.max()),
        "centroid_hz": float(centroid[t < 3].max()),
        "t": t, "high_db": high - total.max(), "centroid": centroid,
    }


def band_envelope(x, rate, low, high):
    sos = butter(4, [low, high], btype="band", fs=rate, output="sos")
    return np.abs(hilbert(sosfiltfilt(sos, x)))


def decay_time(envelope, rate, start, stop):
    """T60 in seconds from a straight-line fit to the envelope in dB."""
    t = np.arange(len(envelope)) / rate
    inside = (t > start) & (t < stop)
    slope = np.polyfit(t[inside], 20 * np.log10(envelope[inside] + 1e-12), 1)[0]
    return float(-60 / slope)


def beat(envelope, rate, start, stop):
    """Period in seconds and depth in dB of the slow pulsation of an envelope."""
    t = np.arange(len(envelope)) / rate
    inside = (t > start) & (t < stop)
    flat = envelope[inside] / np.exp(np.polyval(np.polyfit(t[inside], np.log(envelope[inside] + 1e-12), 1), t[inside]))
    spectrum = np.abs(np.fft.rfft((flat - flat.mean()) * np.hanning(len(flat)), 1 << 22))
    freqs = np.fft.rfftfreq(1 << 22, 1 / rate)
    slow = (freqs > 0.2) & (freqs < 5)
    return float(1 / freqs[slow][np.argmax(spectrum[slow])]), float(20 * np.log10(flat.max() / flat.min()))


def share_above(x, rate, split, seconds=8):
    """Energy above `split` Hz relative to the total over the first `seconds`, in dB."""
    n = int(seconds * rate)
    power = np.abs(np.fft.rfft(x[:n])) ** 2  # no window: the strike itself must count
    freqs = np.fft.rfftfreq(n, 1 / rate)
    return float(10 * np.log10(power[freqs >= split].sum() / power.sum() + 1e-30))
