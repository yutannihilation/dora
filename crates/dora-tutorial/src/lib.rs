//! Tiny WAV-writing helpers shared by the step-by-step tutorial examples.
//!
//! Each example in `examples/` implements its physics completely from scratch
//! so you can read one file top-to-bottom without jumping around. Only the
//! boilerplate of writing a 32-bit float WAV file lives here, plus playing it
//! back when the crate is built with the `play` feature and the example is
//! run with `--play`.

use std::fs::{self, File};
use std::io::{self, BufWriter, Write};
use std::path::Path;

/// Normalizes a mono buffer to peak at -3 dBFS (≈ 0.707) and writes a 32-bit float WAV.
/// With the `play` feature and `--play` on the command line, also plays it on the default audio device.
pub fn write_wav_mono(path: &str, sample_rate: u32, samples: &[f32]) -> io::Result<()> {
    save(path, sample_rate, 1, samples.to_vec())
}

/// Normalizes a stereo buffer pair to peak at -3 dBFS (≈ 0.707) and writes a 32-bit float WAV.
/// With the `play` feature and `--play` on the command line, also plays it on the default audio device.
pub fn write_wav_stereo(path: &str, sample_rate: u32, left: &[f32], right: &[f32]) -> io::Result<()> {
    let interleaved = left.iter().zip(right).flat_map(|(&l, &r)| [l, r]).collect();
    save(path, sample_rate, 2, interleaved)
}

/// Normalizes interleaved samples, writes the WAV, and plays it if `--play` was passed.
fn save(path: &str, sample_rate: u32, channels: u16, mut samples: Vec<f32>) -> io::Result<()> {
    let peak = samples.iter().map(|s| s.abs()).fold(0.0f32, f32::max);
    let gain = if peak > 1.0e-12 { 0.707 / peak } else { 1.0 };
    samples.iter_mut().for_each(|s| *s *= gain);

    write_wav(path, sample_rate, channels, &samples)?;
    if std::env::args().any(|arg| arg == "--play") {
        // The WAV is already on disk, so a missing audio device is only a warning.
        match play(sample_rate, channels, samples) {
            Ok(()) => println!("Played {path}"),
            Err(e) => eprintln!("Could not play {path}: {e}"),
        }
    }
    Ok(())
}

/// Plays interleaved samples on the default output device and blocks until they end.
/// rodio converts to whatever sample rate and format the device wants.
#[cfg(feature = "play")]
fn play(sample_rate: u32, channels: u16, samples: Vec<f32>) -> Result<(), Box<dyn std::error::Error>> {
    use std::num::NonZero;
    use std::time::Duration;

    let channels = NonZero::new(channels).ok_or("no channels")?;
    let sample_rate = NonZero::new(sample_rate).ok_or("zero sample rate")?;
    let mut sink = rodio::DeviceSinkBuilder::open_default_sink()?;
    sink.log_on_drop(false);
    let player = rodio::Player::connect_new(sink.mixer());
    player.append(rodio::buffer::SamplesBuffer::new(channels, sample_rate, samples));
    player.sleep_until_end();
    // The player is done once the mixer has taken the last sample, but the device
    // may still hold it in its buffer. Wait before the sink is dropped, or the tail is cut.
    std::thread::sleep(Duration::from_millis(250));
    Ok(())
}

#[cfg(not(feature = "play"))]
fn play(_sample_rate: u32, _channels: u16, _samples: Vec<f32>) -> Result<(), Box<dyn std::error::Error>> {
    Err("built without playback; add `--features play` to the cargo command".into())
}

fn write_wav(path: &str, sample_rate: u32, channels: u16, samples: &[f32]) -> io::Result<()> {
    if let Some(parent) = Path::new(path).parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    let data_bytes = (samples.len() * 4) as u32;
    let byte_rate = sample_rate * channels as u32 * 4;
    let block_align = channels * 4;
    let mut w = BufWriter::new(File::create(path)?);
    w.write_all(b"RIFF")?;
    w.write_all(&(36 + data_bytes).to_le_bytes())?;
    w.write_all(b"WAVE")?;
    w.write_all(b"fmt ")?;
    w.write_all(&16u32.to_le_bytes())?;
    w.write_all(&3u16.to_le_bytes())?; // IEEE float
    w.write_all(&channels.to_le_bytes())?;
    w.write_all(&sample_rate.to_le_bytes())?;
    w.write_all(&byte_rate.to_le_bytes())?;
    w.write_all(&block_align.to_le_bytes())?;
    w.write_all(&32u16.to_le_bytes())?;
    w.write_all(b"data")?;
    w.write_all(&data_bytes.to_le_bytes())?;
    for s in samples {
        w.write_all(&s.to_le_bytes())?;
    }
    w.flush()
}
