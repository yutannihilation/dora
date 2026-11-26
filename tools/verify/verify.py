"""Checks the measurable acceptance criteria against the built dora-cli.

Run from the repository root after `cargo build --release`:

    uv run --with numpy --with scipy tools/verify/verify.py

Prints one line per check, writes the measured numbers to
tools/verify/numbers.json, and exits non-zero if a check fails.
"""
import json
import os
import re
import sys

import measure as m

results, numbers = [], {}


def check(criterion, name, ok, detail):
    results.append(ok)
    print(f"[{'PASS' if ok else 'FAIL'}] {criterion:>2}  {name}: {detail}")


# 2. A linear plate rings at the requested pitch.
rate, x = m.render("linear80", sets=m.REFERENCE + ["tension=0"], vel=1, secs=4)
pitch = m.peak_frequency(x, rate, 0.5, 60, 100)
numbers["linear_pitch_hz"] = round(float(pitch), 2)
check(2, "linear pitch", abs(m.cents(pitch, 80)) <= 2, f"{pitch:.2f} Hz for 80 Hz ({m.cents(pitch, 80):+.2f} cents)")

# 3. Stability grid.
code, out, _ = m.cli("stress")
done = [line for line in out.splitlines() if line.strip().endswith(("ok", "FAIL"))]
points = [line for line in done if line.split()[0].isdigit()]
gestures = [line for line in done if not line.split()[0].isdigit()]
rises = [float(line.split()[4]) for line in points]
ends = [float(line.split()[5]) for line in points]
numbers.update(stress_points=len(points), stress_worst_rise=max(rises), stress_worst_end=max(ends))
check(3, "stress grid", code == 0 and len(points) == 28, f"{len(points)} points, worst rise {max(rises):.1e}, worst end {max(ends):.1e}, exit {code}")
changes_ok = len(gestures) == 6 and all(line.strip().endswith("ok") for line in gestures)
check(3, "parameter changes while ringing", changes_ok, f"{len(gestures)} gestures, none adds energy or silences the instrument, output finite")

# 4. Glide: tension makes the pitch fall, curvature makes it rise, the final pitch stays.
glide = {}
for curvature in (0.0, 0.2, 0.4, 0.6, 0.8):
    rate, x = m.render(f"glide{curvature}", sets=m.REFERENCE + ["tension=0.3", f"curvature={curvature}"], vel=1, secs=8)
    late = m.peak_frequency(x, rate, 7.0, 55, 120)
    glide[curvature] = (float(m.cents(m.peak_frequency(x, rate, 0.0, 55, 120), late)), float(m.cents(late, 80)))
numbers["glide_start_cents"] = {str(k): round(v[0]) for k, v in glide.items()}
numbers["glide_final_cents"] = {str(k): round(v[1], 1) for k, v in glide.items()}
check(4, "glide, flat plate", abs(glide[0.0][0] - 74) <= 20, f"starts {glide[0.0][0]:+.0f} cents (want +74 ± 20)")
check(4, "glide, curvature 0.6", abs(glide[0.6][0] + 153) <= 40, f"starts {glide[0.6][0]:+.0f} cents (want -153 ± 40)")
check(4, "glide changes sign", glide[0.2][0] > 0 > glide[0.4][0], f"{glide[0.2][0]:+.0f} at 0.2, {glide[0.4][0]:+.0f} at 0.4")
worst = max(abs(v[1]) for v in glide.values())
check(4, "final pitch", worst <= 2, f"within {worst:.2f} cents of 80 Hz at every curvature")

# 5. Swell: high frequencies build up after the strike, and only with shimmer.
numbers["swell"] = {}
for label, velocity in (("soft", 0.3), ("medium", 1.0), ("hard", 2.5)):
    rate, x = m.render(f"tamtam_{label}", vel=velocity)
    s = m.swell(x, rate)
    numbers["swell"][label] = {k: round(s[k], 2) for k in ("rise_db", "peak_s", "level_db", "centroid_hz")}
    if label != "hard":
        check(5, f"swell, {label} strike", s["peak_s"] > 0.2 and s["rise_db"] >= 8, f"rises {s['rise_db']:.1f} dB, peaks at {s['peak_s']:.2f} s")
rate, x = m.render("tamtam_no_shimmer", sets=["shimmer=0"], vel=1.0)
s = m.swell(x, rate)
numbers["swell"]["none"] = {"level_db": round(s["level_db"], 1)}
check(5, "no shimmer, no swell", s["level_db"] < -60, f"band above 2 kHz peaks at {s['level_db']:.1f} dB")

# 6. The same preset with fewer or more modes keeps its brightness.
levels = {}
for count in (32, 64, 96):
    rate, x = m.render(f"tamtam_m{count}", sets=[f"modes={count}"], vel=1.0)
    levels[count] = m.swell(x, rate)["level_db"]
numbers["mode_count_level_db"] = {str(k): round(v, 1) for k, v in levels.items()}
spread = max(abs(levels[32] - levels[64]), abs(levels[96] - levels[64]))
check(6, "mode-count consistency", spread <= 4, " / ".join(f"{k} modes {v:.1f} dB" for k, v in levels.items()))

# 7. Cost.
_, out, _ = m.cli("bench", "--secs", 6)
cost = float(re.search(r"([\d.]+) ns per mode", out).group(1))
_, linear_out, _ = m.cli("bench", "--secs", 6, "--linear")
_, size_out, _ = m.cli("info")
size = int(re.search(r"= (\d+) bytes", size_out).group(1))
numbers.update(cost_ns=cost, cost_linear_ns=float(re.search(r"([\d.]+) ns per mode", linear_out).group(1)),
               realtime_factor=int(re.search(r"(\d+)x real time", out).group(1)), state_bytes=size)
check(7, "cost", cost <= 6, f"{cost:.2f} ns per mode per sample ({out.strip()})")
check(7, "state size", size <= 8192, f"{size} bytes")

# 8. Command line.
_, out, _ = m.cli("presets")
names = [line.split()[0] for line in out.splitlines()]
wanted = ["tam-tam", "deep-tam-tam", "opera-gong-falling", "opera-gong-rising", "temple-bell", "great-temple-bell", "bell", "crash"]
written = []
for name in wanted:
    path = os.path.join(m.OUT, f"preset_{name}.wav")
    code, _, _ = m.cli("render", "--preset", name, "-o", path)
    header = open(path, "rb").read(44) if code == 0 else b""
    channels, hz = (int.from_bytes(header[22:24], "little"), int.from_bytes(header[24:28], "little")) if header else (0, 0)
    written.append(code == 0 and channels == 2 and hz == 48000)
check(8, "presets render", names == wanted and all(written), f"{sum(written)} of {len(wanted)} stereo 48 kHz files")
_, a, _ = m.cli("modes", "--preset", "tam-tam")
_, b, _ = m.cli("modes", "--preset", "tam-tam", "--set", "pitch=100")
check(8, "--set overrides", "62.00" in a.splitlines()[1] and "100.00" in b.splitlines()[1], f"lowest mode {a.splitlines()[1].split()[1]} -> {b.splitlines()[1].split()[1]} Hz")
code1, _, err1 = m.cli("render", "--preset", "nope")
code2, _, err2 = m.cli("render", "--set", "nope=1")
check(8, "bad input rejected", code1 != 0 and "nope" in err1 and code2 != 0 and "nope" in err2, f"exit {code1} '{err1.strip()[:40]}...', exit {code2} '{err2.strip()}'")

# 13. Temple bell: slow beat, long hum, short strike sound.
rate, x = m.render("temple_bell", preset="temple-bell")
fundamental = m.band_envelope(x, rate, 110 * 0.8, 110 * 1.25)
period, depth = m.beat(fundamental, rate, 3, 25)
hum = m.decay_time(fundamental, rate, 3, 25)
strike = m.decay_time(m.band_envelope(x, rate, 900, 4000), rate, 0.05, 1.5)
numbers["temple_bell"] = {"beat_s": round(period, 2), "depth_db": round(depth, 1), "t60_s": round(hum, 1), "t60_high_s": round(strike, 1)}
check(13, "temple bell beat", abs(period - 1.13) <= 0.25 and depth >= 4, f"period {period:.2f} s, depth {depth:.1f} dB")
check(13, "temple bell decay", abs(hum - 39) <= 8 and strike < 12, f"fundamental T60 {hum:.1f} s, above 900 Hz {strike:.1f} s")
rate, x = m.render("great_temple_bell", preset="great-temple-bell")
period, depth = m.beat(m.band_envelope(x, rate, 70 * 0.8, 70 * 1.25), rate, 3, 25)
numbers["great_temple_bell"] = {"beat_s": round(period, 2), "depth_db": round(depth, 1)}

# 14. Deep tam-tam: little energy above 1 kHz.
numbers["deep_share_db"] = {}
for label, velocity in (("soft", 0.4), ("hard", 1.5)):
    # The worse of the two channels.
    share = max(m.share_above(m.render(f"deep_{label}", preset="deep-tam-tam", vel=velocity, channel=ch)[1], 48000, 1000) for ch in (0, 1))
    numbers["deep_share_db"][label] = round(share, 1)
    check(14, f"deep tam-tam, {label}", share <= -15, f"energy above 1 kHz {share:.1f} dB below the total")
rate, x = m.render("tamtam_medium", vel=1.0)
numbers["tamtam_share_db"] = round(m.share_above(x, rate, 1000), 1)

# Opera gongs (reported in the theory page, not a criterion).
numbers["opera"] = {}
for name in ("opera-gong-falling", "opera-gong-rising"):
    rate, x = m.render(name.replace("-", "_"), preset=name)
    final = m.peak_frequency(x, rate, 3.0, 180, 480)
    numbers["opera"][name] = round(float(m.cents(m.peak_frequency(x, rate, 0.0, 180, 480, window=4096), final)))
_, out, _ = m.cli("modes", "--preset", "tam-tam")
numbers["tamtam_modes"] = int(out.split()[0])
_, out, _ = m.cli("modes", "--preset", "temple-bell")
numbers["temple_bell_modes"] = int(out.split()[0])

with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "numbers.json"), "w") as handle:
    json.dump(numbers, handle, indent=2)
print(f"{sum(results)} of {len(results)} checks passed")
sys.exit(0 if all(results) else 1)
