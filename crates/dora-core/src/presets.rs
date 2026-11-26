use crate::params::{Params, Shape};

/// A named instrument with a suggested strike and listening time.
#[derive(Clone, Copy, Debug)]
pub struct Preset {
    /// Identifier without spaces, for command lines.
    pub name: &'static str,
    pub title: &'static str,
    pub params: Params,
    pub velocity: f32,
    pub seconds: f32,
}

const TEMPLE_BELL: Params = Params {
    pitch_hz: 110.0,
    shape: Shape::TempleBell,
    modes: 34,
    decay_s: 90.0,
    damping_s: 1.5,
    mallet_ms: 1.0,
    strike_x: 0.167,
    tension: 0.0,
    shimmer: 0.0,
    tone: 0.3,
    ..Params::DEFAULT
};

const OPERA_GONG: Params =
    Params { pitch_hz: 330.0, modes: 64, decay_s: 3.5, damping_s: 1.0, mallet_ms: 1.2, ..Params::DEFAULT };

/// The built-in instruments.
pub const PRESETS: &[Preset] = &[
    Preset { name: "tam-tam", title: "Tam-tam", params: Params::DEFAULT, velocity: 1.0, seconds: 10.0 },
    Preset {
        name: "deep-tam-tam",
        title: "Deep tam-tam",
        params: Params { pitch_hz: 45.0, decay_s: 18.0, damping_s: 2.5, mallet_ms: 6.0, tone: 0.4, ..Params::DEFAULT },
        velocity: 1.0,
        seconds: 12.0,
    },
    Preset {
        name: "opera-gong-falling",
        title: "Opera gong, pitch falls",
        params: Params { tension: 2.0, shimmer: 4.0, ..OPERA_GONG },
        velocity: 1.6,
        seconds: 5.0,
    },
    Preset {
        name: "opera-gong-rising",
        title: "Opera gong, pitch rises",
        params: Params { tension: 0.3, shimmer: 0.6, curvature: 0.38, ..OPERA_GONG },
        velocity: 1.0,
        seconds: 5.0,
    },
    Preset { name: "temple-bell", title: "Temple bell", params: TEMPLE_BELL, velocity: 1.0, seconds: 30.0 },
    Preset {
        name: "great-temple-bell",
        title: "Great temple bell",
        params: Params { pitch_hz: 70.0, mallet_ms: 1.5, ..TEMPLE_BELL },
        velocity: 1.0,
        seconds: 30.0,
    },
    Preset {
        name: "bell",
        title: "Small bright bell",
        params: Params {
            pitch_hz: 523.0,
            modes: 32,
            decay_s: 7.0,
            damping_s: 2.0,
            mallet_ms: 0.3,
            tension: 0.0,
            shimmer: 0.0,
            ..Params::DEFAULT
        },
        velocity: 1.0,
        seconds: 6.0,
    },
    Preset {
        name: "crash",
        title: "Crash",
        params: Params { pitch_hz: 180.0, decay_s: 5.0, damping_s: 1.5, mallet_ms: 0.8, ..Params::DEFAULT },
        velocity: 3.0,
        seconds: 6.0,
    },
];
