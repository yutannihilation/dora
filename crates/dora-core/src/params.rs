/// Which family of vibration modes the instrument has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    /// A thin rectangular plate: dense, inharmonic modes. Gongs, tam-tams, small bright bells.
    Plate,
    /// A Japanese temple bell: few, widely spaced partials, each a slightly detuned pair that beats.
    TempleBell,
}

/// Everything that defines the instrument. Strike strength is given per strike instead.
///
/// Out-of-range values are clamped by [`Params::clamped`], which
/// [`Gong::set_params`](crate::Gong::set_params) applies.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Params {
    /// Frequency of the lowest mode in Hz (20 to 2000).
    pub pitch_hz: f32,
    pub shape: Shape,
    /// Plate side ratio (1 to 2). Changes the spacing of the partials. Plate only.
    pub aspect: f32,
    /// Number of resonators (8 to [`MAX_MODES`](crate::MAX_MODES)).
    pub modes: usize,
    /// Time for the lowest frequencies to fall by 60 dB, in seconds (0.2 to 120).
    pub decay_s: f32,
    /// Time for a 5 kHz partial to fall by 60 dB, in seconds (0.05 to 10, and
    /// never longer than `decay_s`: high partials do not outlast low ones).
    pub damping_s: f32,
    /// Length of the strike pulse in milliseconds (0.2 to 8). Short is a hard mallet.
    pub mallet_ms: f32,
    /// Strike position (0.05 to 0.95). Plate: across the width. Temple bell: angle around the rim.
    pub strike_x: f32,
    /// Strike position along the plate's height (0.05 to 0.95). Plate only.
    pub strike_y: f32,
    /// Strength of the stretching term (0 to 3): pitch falls after the strike.
    pub tension: f32,
    /// Strength of the mode-coupling term (0 to 40): energy spreads to high modes.
    pub shimmer: f32,
    /// Share of the lowest mode's stiffness that comes from a dome (0 to 0.85).
    /// Above about 0.2 the pitch rises after the strike instead of falling.
    pub curvature: f32,
    /// Relative detuning of each partial pair (0 to 0.03). Temple bell only.
    pub beat: f32,
    /// Output tilt (0 to 1): 0 reads each mode's velocity (bright), 1 its displacement (deep).
    pub tone: f32,
    /// Difference between the two pickups (0 to 1). 0 is mono.
    pub spread: f32,
}

impl Params {
    /// A medium tam-tam.
    pub const DEFAULT: Params = Params {
        pitch_hz: 62.0,
        shape: Shape::Plate,
        aspect: 1.37,
        modes: 96,
        decay_s: 14.0,
        damping_s: 3.0,
        mallet_ms: 4.0,
        strike_x: 0.37,
        strike_y: 0.41,
        tension: 0.3,
        shimmer: 18.0,
        curvature: 0.0,
        beat: 0.008,
        tone: 0.0,
        spread: 0.6,
    };

    /// The same parameters with every field forced into its documented range.
    /// A NaN becomes the lower bound.
    pub fn clamped(self) -> Params {
        fn lim(x: f32, lo: f32, hi: f32) -> f32 {
            if x >= lo {
                if x <= hi {
                    x
                } else {
                    hi
                }
            } else {
                lo
            }
        }
        let decay_s = lim(self.decay_s, 0.2, 120.0);
        Params {
            pitch_hz: lim(self.pitch_hz, 20.0, 2000.0),
            shape: self.shape,
            aspect: lim(self.aspect, 1.0, 2.0),
            modes: self.modes.clamp(8, crate::MAX_MODES),
            decay_s,
            damping_s: lim(self.damping_s, 0.05, 10.0).min(decay_s),
            mallet_ms: lim(self.mallet_ms, 0.2, 8.0),
            strike_x: lim(self.strike_x, 0.05, 0.95),
            strike_y: lim(self.strike_y, 0.05, 0.95),
            tension: lim(self.tension, 0.0, 3.0),
            shimmer: lim(self.shimmer, 0.0, 40.0),
            curvature: lim(self.curvature, 0.0, 0.85),
            beat: lim(self.beat, 0.0, 0.03),
            tone: lim(self.tone, 0.0, 1.0),
            spread: lim(self.spread, 0.0, 1.0),
        }
    }
}

impl Default for Params {
    fn default() -> Self {
        Params::DEFAULT
    }
}
