//! Play the dora engine live: pick a preset, move the sliders, hit Strike
//! (or the space bar).

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SampleFormat, SizedSample};
use dora_core::{Gong, Params, Shape, PRESETS};
use eframe::egui;
use std::sync::mpsc::{channel, Receiver, Sender};

/// What the window tells the audio thread.
enum Command {
    SetParams(Params),
    Strike(f32),
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_title("dora").with_inner_size([460.0, 640.0]),
        ..Default::default()
    };
    eframe::run_native("dora", options, Box::new(|_cc| Ok(Box::new(App::new()))))
}

struct App {
    preset: usize,
    params: Params,
    velocity: f32,
    commands: Option<Sender<Command>>,
    /// Kept so that the stream is not dropped; `None` if audio could not start.
    _stream: Option<cpal::Stream>,
    status: String,
}

impl App {
    fn new() -> Self {
        let preset = &PRESETS[0];
        let (commands, stream, status) = match start_audio(preset.params) {
            Ok((sender, stream, description)) => (Some(sender), Some(stream), description),
            Err(message) => (None, None, format!("No sound: {message}")),
        };
        App { preset: 0, params: preset.params, velocity: preset.velocity, commands, _stream: stream, status }
    }

    fn send(&self, command: Command) {
        if let Some(sender) = &self.commands {
            // The audio thread only goes away with the window, so a failed send needs no handling.
            let _ = sender.send(command);
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            let before = self.params;
            let mut strike = false;

            ui.horizontal(|ui| {
                egui::ComboBox::from_label("Preset").selected_text(PRESETS[self.preset].title).show_ui(ui, |ui| {
                    for (index, preset) in PRESETS.iter().enumerate() {
                        if ui.selectable_value(&mut self.preset, index, preset.title).clicked() {
                            self.params = preset.params;
                            self.velocity = preset.velocity;
                        }
                    }
                });
            });
            ui.separator();

            let p = &mut self.params;
            ui.horizontal(|ui| {
                ui.label("Shape");
                ui.selectable_value(&mut p.shape, Shape::Plate, "Plate");
                ui.selectable_value(&mut p.shape, Shape::TempleBell, "Temple bell");
            });
            let bell = p.shape == Shape::TempleBell;
            ui.add(egui::Slider::new(&mut p.pitch_hz, 20.0..=2000.0).logarithmic(true).suffix(" Hz").text("Pitch"));
            ui.add(egui::Slider::new(&mut p.modes, 8..=dora_core::MAX_MODES).text("Modes"));
            ui.add_enabled(!bell, egui::Slider::new(&mut p.aspect, 1.0..=2.0).text("Aspect"));
            ui.add_enabled(bell, egui::Slider::new(&mut p.beat, 0.0..=0.03).text("Beat"));
            ui.separator();
            ui.add(egui::Slider::new(&mut p.decay_s, 0.2..=120.0).logarithmic(true).suffix(" s").text("Decay"));
            ui.add(egui::Slider::new(&mut p.damping_s, 0.05..=10.0).logarithmic(true).suffix(" s").text("Damping"));
            ui.add(egui::Slider::new(&mut p.tone, 0.0..=1.0).text("Tone (bright to deep)"));
            ui.add(egui::Slider::new(&mut p.spread, 0.0..=1.0).text("Stereo spread"));
            ui.separator();
            ui.add(egui::Slider::new(&mut p.tension, 0.0..=3.0).text("Tension (glide)"));
            ui.add(egui::Slider::new(&mut p.shimmer, 0.0..=40.0).text("Shimmer (swell)"));
            ui.add(egui::Slider::new(&mut p.curvature, 0.0..=0.85).text("Curvature (glide up)"));
            ui.separator();
            ui.add(egui::Slider::new(&mut p.mallet_ms, 0.2..=8.0).logarithmic(true).suffix(" ms").text("Mallet"));
            ui.add(egui::Slider::new(&mut p.strike_x, 0.05..=0.95).text("Strike position x"));
            ui.add_enabled(!bell, egui::Slider::new(&mut p.strike_y, 0.05..=0.95).text("Strike position y"));
            ui.add(egui::Slider::new(&mut self.velocity, 0.05..=4.0).logarithmic(true).text("Strike strength"));
            ui.add_space(8.0);
            if ui.add_sized([ui.available_width(), 44.0], egui::Button::new("Strike  (space)")).clicked() {
                strike = true;
            }
            if ui.input(|input| input.key_pressed(egui::Key::Space)) {
                strike = true;
            }
            ui.add_space(8.0);
            ui.label(&self.status);

            if self.params != before {
                self.send(Command::SetParams(self.params));
            }
            if strike {
                self.send(Command::Strike(self.velocity));
            }
        });
    }
}

/// Opens the default output device and starts a stream that owns the engine.
fn start_audio(params: Params) -> Result<(Sender<Command>, cpal::Stream, String), String> {
    let device = cpal::default_host().default_output_device().ok_or("no output device")?;
    let supported = device.default_output_config().map_err(|e| e.to_string())?;
    let format = supported.sample_format();
    let config: cpal::StreamConfig = supported.into();
    let description = format!("{} Hz, {} channel(s)", config.sample_rate, config.channels);
    let mut gong = Gong::new(config.sample_rate as f32);
    gong.set_params(&params);
    let (sender, receiver) = channel();
    let stream = match format {
        SampleFormat::F32 => build::<f32>(&device, config, gong, receiver),
        SampleFormat::I16 => build::<i16>(&device, config, gong, receiver),
        SampleFormat::U16 => build::<u16>(&device, config, gong, receiver),
        SampleFormat::I32 => build::<i32>(&device, config, gong, receiver),
        other => Err(format!("unsupported sample format {other}")),
    }?;
    stream.play().map_err(|e| e.to_string())?;
    Ok((sender, stream, description))
}

fn build<T>(
    device: &cpal::Device,
    config: cpal::StreamConfig,
    mut gong: Gong,
    commands: Receiver<Command>,
) -> Result<cpal::Stream, String>
where
    T: SizedSample + FromSample<f32>,
{
    const BLOCK: usize = 64;
    let channels = config.channels as usize;
    let (mut left, mut right) = ([0.0f32; BLOCK], [0.0f32; BLOCK]);
    let callback = move |data: &mut [T], _: &cpal::OutputCallbackInfo| {
        for command in commands.try_iter() {
            match command {
                Command::SetParams(params) => gong.set_params(&params),
                Command::Strike(velocity) => gong.strike(velocity),
            }
        }
        for chunk in data.chunks_mut(BLOCK * channels) {
            let frames = chunk.len() / channels;
            gong.process(&mut left[..frames], &mut right[..frames]);
            for (frame, (l, r)) in chunk.chunks_mut(channels).zip(left.iter().zip(right.iter())) {
                // A hard strike can exceed full scale; tanh rounds it off instead of clipping.
                let (l, r) = (l.tanh(), r.tanh());
                for (channel, sample) in frame.iter_mut().enumerate() {
                    *sample = T::from_sample(match (channels, channel) {
                        (1, _) => 0.5 * (l + r),
                        (_, 0) => l,
                        (_, 1) => r,
                        _ => 0.0,
                    });
                }
            }
        }
    };
    device.build_output_stream(config, callback, |error| eprintln!("audio: {error}"), None).map_err(|e| e.to_string())
}
