//! Mode tables: which frequencies the instrument has, and how strongly each
//! mode is driven by the strike and heard by the pickups.

use crate::params::{Params, Shape};
use crate::MAX_MODES;
use core::f32::consts::PI;
use libm::{cosf, log10f, sinf, sqrtf};

/// No mode is placed above this frequency, whatever the sample rate.
const TOP_HZ: f32 = 14_000.0;

/// Plate points, as fractions of the two sides.
const PICKUP_LEFT: (f32, f32) = (0.23, 0.61);
const PICKUP_RIGHT: (f32, f32) = (0.71, 0.33);
const COUPLE_A: (f32, f32) = (0.53, 0.47);
const COUPLE_C: (f32, f32) = (0.31, 0.71);

/// Temple-bell angles around the rim, in radians.
const BELL_PICKUP_LEFT: f32 = 0.30;
const BELL_PICKUP_RIGHT: f32 = -0.50;
const BELL_COUPLE_A: f32 = 0.9;
const BELL_COUPLE_C: f32 = 2.1;

/// Partial frequencies of a temple bell relative to its lowest. The first
/// seven follow the reported series 2:5:7:9:11:13:16; the rest continue it so
/// that the strike has some brightness.
const BELL_RATIOS: [f32; 17] =
    [1.0, 2.5, 3.5, 4.5, 5.5, 6.5, 8.0, 9.5, 11.0, 13.0, 15.0, 17.5, 20.0, 23.0, 26.0, 30.0, 34.0];

/// One mode: its frequency and its shape sampled at the points that matter.
pub(crate) struct Mode {
    pub freq: f32,
    pub strike: f32,
    pub pickup_left: f32,
    pub pickup_right: f32,
    pub couple_a: f32,
    pub couple_c: f32,
}

/// Calls `sink` once per mode in the order the engine stores them (lowest
/// first) and returns how many there are, at most `MAX_MODES`.
pub(crate) fn build(p: &Params, sample_rate: f32, mut sink: impl FnMut(usize, Mode)) -> usize {
    let top = TOP_HZ.min(0.45 * sample_rate);
    let budget = p.modes.min(MAX_MODES);
    match p.shape {
        Shape::Plate => {
            let density = plate_density(p, top, budget);
            plate_select(p, top, budget, density, |i, m, n, freq| {
                let at = |(x, y): (f32, f32)| sinf(m as f32 * PI * x) * sinf(n as f32 * PI * y);
                sink(
                    i,
                    Mode {
                        freq,
                        strike: at((p.strike_x, p.strike_y)),
                        pickup_left: at(PICKUP_LEFT),
                        pickup_right: at(PICKUP_RIGHT),
                        couple_a: at(COUPLE_A),
                        couple_c: at(COUPLE_C),
                    },
                );
            })
        }
        Shape::TempleBell => {
            let strike_angle = 0.5 * PI * p.strike_x;
            let mut count = 0;
            for (i, ratio) in BELL_RATIOS.iter().enumerate() {
                let order = (i + 2) as f32;
                for member in 0..2 {
                    let detune = 1.0 + member as f32 * p.beat / sqrtf(1.0 + 0.37 * i as f32);
                    let freq = p.pitch_hz * ratio * detune;
                    if count >= budget || freq >= top {
                        return count;
                    }
                    // The two members of a pair are the same pattern turned by a quarter wavelength.
                    let at = |angle: f32| {
                        if member == 0 {
                            cosf(order * angle)
                        } else {
                            sinf(order * angle)
                        }
                    };
                    sink(
                        count,
                        Mode {
                            freq,
                            strike: at(strike_angle),
                            pickup_left: at(BELL_PICKUP_LEFT),
                            pickup_right: at(BELL_PICKUP_RIGHT),
                            couple_a: at(BELL_COUPLE_A),
                            couple_c: at(BELL_COUPLE_C),
                        },
                    );
                    count += 1;
                }
            }
            count
        }
    }
}

/// Position on the ERB scale, on which equal steps are equally wide to the ear.
fn erb_number(freq: f32) -> f32 {
    21.4 * log10f(1.0 + 0.00437 * freq)
}

/// Walks the modes of a simply supported plate in rising order of frequency.
struct PlateWalk {
    /// For each m (index m - 1), the next n not yet visited.
    next_n: [u16; PlateWalk::ROWS],
    pitch: f32,
    inv_aspect_sq: f32,
    norm: f32,
    top: f32,
}

impl PlateWalk {
    /// Enough for a 20 Hz plate up to `TOP_HZ` at any aspect ratio.
    const ROWS: usize = 64;

    fn new(p: &Params, top: f32) -> Self {
        let inv_aspect_sq = 1.0 / (p.aspect * p.aspect);
        PlateWalk { next_n: [1; Self::ROWS], pitch: p.pitch_hz, inv_aspect_sq, norm: 1.0 + inv_aspect_sq, top }
    }

    fn freq(&self, m: u32, n: u32) -> f32 {
        self.pitch * ((m * m) as f32 + (n * n) as f32 * self.inv_aspect_sq) / self.norm
    }

    fn next(&mut self) -> Option<(u32, u32, f32)> {
        let mut best: Option<(u32, u32, f32)> = None;
        for row in 0..Self::ROWS {
            let m = row as u32 + 1;
            let n = self.next_n[row] as u32;
            let f = self.freq(m, n);
            if f >= self.top {
                if n == 1 {
                    break; // every later row starts higher still
                }
                continue;
            }
            if best.is_none_or(|(_, _, bf)| f < bf) {
                best = Some((m, n, f));
            }
        }
        if let Some((m, _, _)) = best {
            self.next_n[m as usize - 1] += 1;
        }
        best
    }
}

/// Keeps the lowest quarter of the budget, then at most `density` modes per
/// ERB. Stops one past the budget so the caller can tell that it overflowed.
fn plate_select(
    p: &Params,
    top: f32,
    budget: usize,
    density: f32,
    mut keep: impl FnMut(usize, u32, u32, f32),
) -> usize {
    let always = budget / 4;
    let mut walk = PlateWalk::new(p, top);
    let mut count = 0;
    let mut last = f32::NEG_INFINITY;
    while let Some((m, n, freq)) = walk.next() {
        let here = erb_number(freq);
        if count < always || here - last >= 1.0 / density {
            if count >= budget {
                return budget + 1;
            }
            keep(count, m, n, freq);
            last = here;
            count += 1;
        }
    }
    count
}

/// The largest density whose selection still fits the budget, so that the
/// kept modes reach the top of the range.
fn plate_density(p: &Params, top: f32, budget: usize) -> f32 {
    let (mut low, mut high) = (0.05f32, 64.0f32);
    if plate_select(p, top, budget, high, |_, _, _, _| {}) <= budget {
        return high;
    }
    for _ in 0..16 {
        let mid = sqrtf(low * high);
        if plate_select(p, top, budget, mid, |_, _, _, _| {}) <= budget {
            low = mid;
        } else {
            high = mid;
        }
    }
    low
}
