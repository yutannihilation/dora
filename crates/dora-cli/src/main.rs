//! Command-line front end for the dora engine.

use dora_core::{Gong, Params, Preset, Shape, PRESETS};
use std::io::Write;
use std::process::ExitCode;
use std::time::Instant;

const SAMPLE_RATE: f32 = 48_000.0;

const USAGE: &str = "\
dora-cli <command> [options]

Commands:
  presets                 List the built-in presets
  render                  Render one strike to a stereo 48 kHz float WAV
  modes                   Print the mode table (index and frequency)
  bench                   Time the engine
  stress                  Run the stability grid; fails if energy grows or output is not finite
  info                    Print the size of the engine state

Options for render, modes and bench:
  --preset <name>         Start from a preset (default: tam-tam)
  --set <key>=<value>     Override a parameter; may be repeated. Keys:
                          pitch shape aspect modes decay damping mallet strike-x strike-y
                          tension shimmer curvature beat tone spread
  --vel <v>               Strike velocity, 0 to 4 (default: the preset's)
  --secs <s>              Length in seconds (default: the preset's)
Options for render:
  -o, --out <file>        Output file (default: out/<preset>.wav)
  --no-normalize          Keep the engine's level instead of peaking at -3 dBFS
Options for bench:
  --linear                Switch the nonlinear term off
  --reps <n>              Repetitions (default: 5)
";

struct Options {
    preset: &'static Preset,
    params: Params,
    velocity: f32,
    seconds: f32,
    out: Option<String>,
    normalize: bool,
    linear: bool,
    reps: usize,
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(command) = args.first() else {
        eprint!("{USAGE}");
        return ExitCode::from(2);
    };
    let result = match command.as_str() {
        "presets" => presets(),
        "render" => parse(&args[1..]).and_then(render),
        "modes" => parse(&args[1..]).and_then(modes),
        "bench" => parse(&args[1..]).and_then(bench),
        "stress" => stress(),
        "info" => info(),
        "-h" | "--help" | "help" => {
            print!("{USAGE}");
            Ok(())
        }
        other => Err(format!("unknown command '{other}'")),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::from(1)
        }
    }
}

fn parse(args: &[String]) -> Result<Options, String> {
    let mut preset = &PRESETS[0];
    let mut sets: Vec<&str> = Vec::new();
    let (mut velocity, mut seconds, mut out) = (None, None, None);
    let (mut normalize, mut linear, mut reps) = (true, false, 5usize);
    let mut it = args.iter();
    while let Some(arg) = it.next() {
        let mut value = |name: &str| it.next().ok_or_else(|| format!("{name} needs a value"));
        match arg.as_str() {
            "--preset" => {
                let name = value("--preset")?;
                preset = PRESETS.iter().find(|p| p.name == name.as_str()).ok_or_else(|| {
                    let names: Vec<&str> = PRESETS.iter().map(|p| p.name).collect();
                    format!("unknown preset '{name}' (available: {})", names.join(", "))
                })?;
            }
            "--set" => sets.push(value("--set")?),
            "--vel" => velocity = Some(number("--vel", value("--vel")?)?),
            "--secs" => {
                let s = number("--secs", value("--secs")?)?;
                if !(0.01..=600.0).contains(&s) {
                    return Err(format!("--secs must be between 0.01 and 600, got {s}"));
                }
                seconds = Some(s);
            }
            "-o" | "--out" => out = Some(value("--out")?.clone()),
            "--reps" => reps = number("--reps", value("--reps")?)? as usize,
            "--no-normalize" => normalize = false,
            "--linear" => linear = true,
            other => return Err(format!("unknown option '{other}'")),
        }
    }
    let mut params = preset.params;
    for set in sets {
        let (key, text) = set.split_once('=').ok_or_else(|| format!("--set expects key=value, got '{set}'"))?;
        apply(&mut params, key, text)?;
    }
    if linear {
        (params.tension, params.shimmer, params.curvature) = (0.0, 0.0, 0.0);
    }
    Ok(Options {
        preset,
        params,
        velocity: velocity.unwrap_or(preset.velocity),
        seconds: seconds.unwrap_or(preset.seconds),
        out,
        normalize,
        linear,
        reps: reps.max(1),
    })
}

fn number(name: &str, text: &str) -> Result<f32, String> {
    text.parse::<f32>().ok().filter(|x| x.is_finite()).ok_or_else(|| format!("{name}: '{text}' is not a number"))
}

fn apply(params: &mut Params, key: &str, text: &str) -> Result<(), String> {
    if key == "shape" {
        params.shape = match text {
            "plate" => Shape::Plate,
            "temple-bell" => Shape::TempleBell,
            _ => return Err(format!("shape: '{text}' is not one of plate, temple-bell")),
        };
        return Ok(());
    }
    let x = number(key, text)?;
    match key {
        "pitch" => params.pitch_hz = x,
        "aspect" => params.aspect = x,
        "modes" => params.modes = x as usize,
        "decay" => params.decay_s = x,
        "damping" => params.damping_s = x,
        "mallet" => params.mallet_ms = x,
        "strike-x" => params.strike_x = x,
        "strike-y" => params.strike_y = x,
        "tension" => params.tension = x,
        "shimmer" => params.shimmer = x,
        "curvature" => params.curvature = x,
        "beat" => params.beat = x,
        "tone" => params.tone = x,
        "spread" => params.spread = x,
        _ => return Err(format!("unknown parameter '{key}'")),
    }
    Ok(())
}

fn presets() -> Result<(), String> {
    for p in PRESETS {
        println!(
            "{:20} {:26} {:7.1} Hz  velocity {:.1}  {:.0} s",
            p.name, p.title, p.params.pitch_hz, p.velocity, p.seconds
        );
    }
    Ok(())
}

fn info() -> Result<(), String> {
    println!("size_of::<Gong>() = {} bytes", std::mem::size_of::<Gong>());
    Ok(())
}

fn modes(o: Options) -> Result<(), String> {
    let mut gong = Gong::new(SAMPLE_RATE);
    gong.set_params(&o.params);
    println!("{} modes", gong.mode_count());
    for i in 0..gong.mode_count() {
        println!("{:3} {:9.2}", i, gong.mode_frequency(i).unwrap_or(0.0));
    }
    Ok(())
}

fn render(o: Options) -> Result<(), String> {
    let mut gong = Gong::new(SAMPLE_RATE);
    gong.set_params(&o.params);
    gong.strike(o.velocity);
    let frames = (o.seconds.max(0.0) * SAMPLE_RATE) as usize;
    let (mut left, mut right) = (vec![0.0f32; frames], vec![0.0f32; frames]);
    for (l, r) in left.chunks_mut(64).zip(right.chunks_mut(64)) {
        gong.process(l, r);
    }
    let peak = left.iter().chain(right.iter()).fold(0.0f32, |m, x| m.max(x.abs()));
    if !peak.is_finite() {
        return Err("the engine produced a non-finite sample".into());
    }
    let gain = if o.normalize && peak > 0.0 { 0.708 / peak } else { 1.0 };
    let path = o.out.unwrap_or_else(|| format!("out/{}.wav", o.preset.name));
    if let Some(dir) = std::path::Path::new(&path).parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    write_wav(&path, &left, &right, gain).map_err(|e| format!("{path}: {e}"))?;
    println!("{path}: {} modes, {:.1} s, peak {:.3} before gain {:.3}", gong.mode_count(), o.seconds, peak, gain);
    Ok(())
}

/// Stereo 32-bit float WAV.
fn write_wav(path: &str, left: &[f32], right: &[f32], gain: f32) -> std::io::Result<()> {
    let mut file = std::io::BufWriter::new(std::fs::File::create(path)?);
    let data_bytes = (left.len() * 8) as u32;
    let rate = SAMPLE_RATE as u32;
    file.write_all(b"RIFF")?;
    file.write_all(&(36 + data_bytes).to_le_bytes())?;
    file.write_all(b"WAVEfmt ")?;
    file.write_all(&16u32.to_le_bytes())?;
    file.write_all(&3u16.to_le_bytes())?; // IEEE float
    file.write_all(&2u16.to_le_bytes())?; // channels
    file.write_all(&rate.to_le_bytes())?;
    file.write_all(&(rate * 8).to_le_bytes())?; // bytes per second
    file.write_all(&8u16.to_le_bytes())?; // bytes per frame
    file.write_all(&32u16.to_le_bytes())?; // bits per sample
    file.write_all(b"data")?;
    file.write_all(&data_bytes.to_le_bytes())?;
    for (l, r) in left.iter().zip(right) {
        file.write_all(&(l * gain).to_le_bytes())?;
        file.write_all(&(r * gain).to_le_bytes())?;
    }
    file.flush()
}

fn bench(o: Options) -> Result<(), String> {
    let mut gong = Gong::new(SAMPLE_RATE);
    gong.set_params(&o.params);
    let frames = (o.seconds * SAMPLE_RATE) as usize;
    let (mut left, mut right) = ([0.0f32; 64], [0.0f32; 64]);
    let mut check = 0.0f32;
    let start = Instant::now();
    for _ in 0..o.reps {
        gong.set_params(&o.params);
        gong.strike(o.velocity);
        for _ in 0..frames / 64 {
            gong.process(&mut left, &mut right);
            check += left[0].abs();
        }
    }
    let elapsed = start.elapsed().as_secs_f64() / o.reps as f64;
    let rendered = (frames / 64 * 64) as f64;
    if gong.is_at_rest() {
        return Err("the instrument fell silent during the measurement; shorten --secs".into());
    }
    println!(
        "{} modes, {}: {:.2} ns per mode per sample, {:.0}x real time (checksum {:.3})",
        gong.mode_count(),
        if o.linear { "linear" } else { "nonlinear" },
        elapsed * 1e9 / (rendered * gong.mode_count() as f64),
        rendered / SAMPLE_RATE as f64 / elapsed,
        check
    );
    Ok(())
}

/// Moves parameters on a ringing instrument, as a hand on a slider does, and
/// checks that no change adds energy and the output stays finite.
fn stress_parameter_changes() -> usize {
    type Gesture = (&'static str, fn(f32, &mut Params), bool);
    let gestures: [Gesture; 6] = [
        ("same parameters, sent again", |_, _| {}, false),
        ("modes 96 -> 32 over 1 s", |t, p| p.modes = (96.0 - 64.0 * t.min(1.0)) as usize, false),
        ("aspect 1.37 -> 2 over 1 s", |t, p| p.aspect = 1.37 + 0.63 * t.min(1.0), false),
        (
            "pitch up an octave and back over 2 s",
            |t, p| p.pitch_hz = 62.0 * 2f32.powf(1.0 - (t.min(2.0) - 1.0).abs()),
            false,
        ),
        ("pitch wiggling 55-70 Hz, a strike each second", |t, p| p.pitch_hz = 62.5 + 7.5 * (20.0 * t).sin(), true),
        ("mallet 4 -> 8 ms after the strike", |t, p| p.mallet_ms = if t > 0.2 { 8.0 } else { 4.0 }, false),
    ];
    println!("parameter changes on a ringing tam-tam (60 per second, 6 s):");
    let mut failures = 0;
    for (label, change, restrike) in gestures {
        let mut gong = Gong::new(SAMPLE_RATE);
        let mut params = Params::DEFAULT;
        gong.set_params(&params);
        gong.strike(1.0);
        let (mut left, mut right) = ([0.0f32; 800], [0.0f32; 800]);
        let (mut finite, mut worst, mut least) = (true, 0.0f64, f64::INFINITY);
        for _ in 0..18 {
            gong.process(&mut left, &mut right); // 0.3 s before the hand moves
        }
        for tick in 0..360 {
            let t = tick as f32 / 60.0;
            change(t, &mut params);
            let before = gong.energy() as f64;
            gong.set_params(&params);
            let ratio = gong.energy() as f64 / before.max(1e-300);
            worst = worst.max(ratio);
            least = least.min(ratio);
            if restrike && tick % 60 == 30 {
                gong.strike(1.0);
            }
            gong.process(&mut left, &mut right);
            finite &= left.iter().chain(right.iter()).all(|x| x.is_finite());
        }
        // A change may take energy away (fewer modes, say) but must not add
        // more than rounding, and must not silence the instrument.
        let ringing = !gong.is_at_rest();
        let unchanged = label.starts_with("same");
        let ok = finite && worst <= 1.002 && ringing && (!unchanged || least >= 0.999);
        failures += usize::from(!ok);
        println!(
            "  {label:48} finite {finite:5}  energy ratio across a change {least:.4}..{worst:.4}  still ringing {ringing:5}  {}",
            if ok { "ok" } else { "FAIL" }
        );
    }
    failures
}

/// Drives the engine far outside its musical range and checks that the
/// discrete energy never grows and the output stays finite.
fn stress() -> Result<(), String> {
    const SECONDS: f32 = 20.0;
    const RISE_LIMIT: f64 = 1.0e-6;
    const END_LIMIT: f64 = 1.0e-12;
    let base = Params { pitch_hz: 80.0, modes: 68, decay_s: 12.0, damping_s: 2.5, mallet_ms: 3.0, ..Params::DEFAULT };
    let mut points: Vec<(f32, f32, f32)> = Vec::new();
    for strike in [1.0, 3.0, 10.0] {
        for gamma in [100.0, 300.0, 1000.0] {
            for s in [0.3, 1.0, 3.0] {
                points.push((strike, gamma, s));
            }
        }
    }
    points.push((100.0, 1000.0, 30.0));
    let mut failures = 0;
    println!("strike  gamma     s   finite  max energy rise / peak   energy at {SECONDS:.0} s / peak");
    for (strike, gamma, s) in points {
        let mut gong = Gong::new(SAMPLE_RATE);
        gong.set_params_unclamped_strength(&Params { tension: s, shimmer: s * gamma, ..base });
        gong.strike_unclamped(strike);
        let pulse_frames = (base.mallet_ms * 1.0e-3 * SAMPLE_RATE) as usize + 2;
        let (mut left, mut right) = ([0.0f32; 1], [0.0f32; 1]);
        let (mut finite, mut peak, mut previous, mut worst_rise) = (true, 0.0f64, 0.0f64, 0.0f64);
        for frame in 0..(SECONDS * SAMPLE_RATE) as usize {
            gong.process(&mut left, &mut right);
            finite &= left[0].is_finite() && right[0].is_finite();
            let energy = gong.energy() as f64;
            if frame > pulse_frames {
                worst_rise = worst_rise.max(energy - previous);
            }
            peak = peak.max(energy);
            previous = energy;
        }
        let (rise, end) = (worst_rise / peak, previous / peak);
        let ok = finite && rise <= RISE_LIMIT && end <= END_LIMIT;
        failures += usize::from(!ok);
        println!(
            "{strike:6.0} {gamma:6.0} {s:5.1}   {finite:6}  {rise:22.2e}   {end:22.2e}  {}",
            if ok { "ok" } else { "FAIL" }
        );
    }
    failures += stress_parameter_changes();
    if failures > 0 {
        return Err(format!("{failures} stress point(s) failed"));
    }
    println!("all points passed (limits: rise {RISE_LIMIT:.0e}, end {END_LIMIT:.0e})");
    Ok(())
}
