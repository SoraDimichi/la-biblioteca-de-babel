//! Looking up and down: which row of the picture shows which slope.
//!
//! A little up or down, the picture only slides, and upright lines stay upright. Further up or down it also tilts: upright lines run
//! together, and every ray paints a slanted line. This is only a trick with the flat picture. The map stays flat, and one ray still
//! is enough for one line.

/// From the bottom to the top of the picture, in degrees.
const FIELD_OF_VIEW: f32 = 58.0;
/// The picture only slides up to this angle, in radians. More would stretch it too much.
const FARTHEST_SLIDE: f32 = 0.47;
/// The eyes look up and down as far as this angle. The edge of the picture then shows almost what is straight below them. Further
/// down is behind them, and no ray goes there.
pub const STEEPEST: f32 = 1.15;

pub struct Lens {
    /// Pixels of the picture for one meter at a distance of one meter.
    focal: f32,
    /// The row that shows the angle of the tilt.
    horizon: f32,
    sin: f32,
    cos: f32,
}

impl Lens {
    /// `pitch` is the angle of the eyes, in radians. It is positive when they look up.
    pub fn new(height: usize, pitch: f32) -> Self {
        let half = height as f32 / 2.0;
        let focal = half / (FIELD_OF_VIEW / 2.0).to_radians().tan();
        let slide = pitch.clamp(-FARTHEST_SLIDE, FARTHEST_SLIDE);
        let (sin, cos) = (pitch - slide).sin_cos();
        Self {
            focal,
            horizon: half + focal * slide.tan(),
            sin,
            cos,
        }
    }

    pub fn is_tilted(&self) -> bool {
        self.sin != 0.0
    }

    /// The row that shows a slope. A slope says how much something rises for every meter forward.
    pub fn row(&self, slope: f32) -> f32 {
        // what is behind the tilted picture is far above or far below it
        let forward = (self.cos + slope * self.sin).max(1e-6);
        self.horizon - (slope * self.cos - self.sin) / forward * self.focal
    }

    /// The slope that a row shows.
    pub fn slope(&self, row: f32) -> f32 {
        let up = (self.horizon - row) / self.focal;
        (up * self.cos + self.sin) / (self.cos - up * self.sin)
    }

    /// Columns between the middle of a row and a thing that is one meter to the right for every meter forward. This number changes
    /// evenly from row to row.
    pub fn zoom(&self, row: f32) -> f32 {
        self.focal * self.cos - (self.horizon - row) * self.sin
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_and_slopes_fit_together() {
        for pitch in [-STEEPEST, -0.8, -0.3, 0.0, 0.5, STEEPEST] {
            let lens = Lens::new(1000, pitch);
            assert!((lens.slope(500.0).atan() - pitch).abs() < 1e-4);
            for row in [0.0, 250.0, 700.0, 1000.0] {
                assert!(
                    (lens.row(lens.slope(row)) - row).abs() < 0.05,
                    "{pitch} {row}"
                );
            }
        }
    }

    #[test]
    fn a_tilted_picture_is_the_view_of_turned_eyes() {
        // a point in the picture, seen by eyes that turn down: first the angle, then the picture around it
        let pitch = -1.1_f32;
        let lens = Lens::new(1000, pitch);
        let slide = FARTHEST_SLIDE.tan();
        let (sin, cos) = (pitch + FARTHEST_SLIDE).sin_cos();
        for (x, y) in [(0.0, 0.0), (300.0, 200.0), (-500.0, 450.0)] {
            let [right, up] = [x / lens.focal, -y / lens.focal - slide];
            // the direction of this point: forward, up, and to the right
            let (forward, rise) = (cos - up * sin, up * cos + sin);
            assert!((lens.slope(500.0 + y) - rise / forward).abs() < 1e-3);
            assert!((lens.zoom(500.0 + y) * right / forward - x).abs() < 0.01);
        }
    }
}
