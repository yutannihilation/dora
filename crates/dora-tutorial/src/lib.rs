//! Tiny WAV-writing helpers shared by the step-by-step tutorial examples.
//!
//! Each example in `examples/` implements its physics completely from scratch
//! so you can read one file top-to-bottom without jumping around. Only the
//! boilerplate of writing a 32-bit float WAV file lives here.

use std::fs::{self, File};
use std::io::{self, BufWriter, Write};
use std::path::Path;

/// Normalizes a mono buffer to peak at -3 dBFS (≈ 0.707) and writes a 32-bit float WAV.
pub fn write_wav_mono(path: &str, sample_rate: u32, samples: &[f32]) -> io::Result<()> {
    let peak = samples.iter().map(|s| s.abs()).fold(0.0f32, f32::max);
    let gain = if peak > 1.0e-12 { 0.707 / peak } else { 1.0 };
    write_wav(path, sample_rate, 1, samples.len(), |w| {
        for &s in samples {
            w.write_all(&(s * gain).to_le_bytes())?;
        }
        Ok(())
    })
}

/// Normalizes a stereo buffer pair to peak at -3 dBFS (≈ 0.707) and writes a 32-bit float WAV.
pub fn write_wav_stereo(path: &str, sample_rate: u32, left: &[f32], right: &[f32]) -> io::Result<()> {
    let frames = left.len().min(right.len());
    let peak = left[..frames]
        .iter()
        .chain(right[..frames].iter())
        .map(|s| s.abs())
        .fold(0.0f32, f32::max);
    let gain = if peak > 1.0e-12 { 0.707 / peak } else { 1.0 };
    write_wav(path, sample_rate, 2, frames, |w| {
        for i in 0..frames {
            w.write_all(&(left[i] * gain).to_le_bytes())?;
            w.write_all(&(right[i] * gain).to_le_bytes())?;
        }
        Ok(())
    })
}

fn write_wav(
    path: &str,
    sample_rate: u32,
    channels: u16,
    frames: usize,
    write_samples: impl FnOnce(&mut BufWriter<File>) -> io::Result<()>,
) -> io::Result<()> {
    if let Some(parent) = Path::new(path).parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    let data_bytes = (frames * channels as usize * 4) as u32;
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
    write_samples(&mut w)?;
    w.flush()
}
