//! Gong and bell synthesis by modal physical modelling.
//!
//! The instrument is a bank of damped resonators (one per vibration mode of a
//! plate or bell) plus a single scalar nonlinear term shared by all of them.
//! The theory is explained in `docs/theory.html`.
//!
//! The crate is `no_std` and allocates nothing, so the same code can run on a
//! microcontroller. All state and tables are `f32`; three running sums per
//! sample are `f64` (see `engine.rs` for why).
//!
//! ```no_run
//! use dora_core::{Gong, PRESETS};
//! let mut gong = Gong::new(48_000.0);
//! gong.set_params(&PRESETS[0].params);
//! gong.strike(1.0);
//! let (mut left, mut right) = ([0.0f32; 64], [0.0f32; 64]);
//! gong.process(&mut left, &mut right);
//! ```
#![no_std]

mod engine;
mod modes;
mod params;
mod presets;

pub use engine::Gong;
pub use params::{Params, Shape};
pub use presets::{Preset, PRESETS};

/// Largest number of resonators one [`Gong`] can run.
pub const MAX_MODES: usize = 128;
