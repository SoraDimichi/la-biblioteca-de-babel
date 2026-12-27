//! Looking up and down: which row of the picture shows which slope, and which lines make the picture.
//!
//! A little up or down, the picture only slides, and every line is a column. Further up or down it also tilts: upright things run
//! together, and every line is slanted. This is only a trick with the flat picture. The map stays flat, and one ray still is enough
//! for one line.

use std::iter::successors;
use std::ops::Range;

use crate::light::BLACK;

/// From the bottom to the top of the picture, in degrees.
const FIELD_OF_VIEW: f32 = 58.0;
/// The picture only slides up to this angle, in radians. More would stretch it too much.
const FARTHEST_SLIDE: f32 = 0.47;
/// The eyes look up and down as far as this angle. The edge of the picture then shows almost what is straight below them. Further
/// down is behind them, and no ray goes there.
pub const STEEPEST: f32 = 1.15;
/// The width of a slanted line, in columns. Wider lines have rough edges.
const LINE: f32 = 1.5;

pub struct Lens {
    /// Rows of the picture.
    pub height: usize,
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
            height,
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

    /// Columns between the middle of a row and a thing that is one meter to the right for every meter forward. From row to row, this
    /// number changes by `sin`.
    pub fn zoom(&self, row: f32) -> f32 {
        self.focal * self.cos - (self.horizon - row) * self.sin
    }

    /// The lines that cover a part of a tilted picture, from left to right. The sides of this part are columns, counted from the
    /// middle of the picture. The width of a line is `LINE` at its widest place in this part.
    pub fn slants(&self, sides: [f32; 2]) -> impl Iterator<Item = Slant> {
        let [left, right] = sides;
        let [top, bottom] = [0.0, self.height as f32].map(|row| self.zoom(row));
        let [least, most] = [top.min(bottom), top.max(bottom)];
        let first = left / if left < 0.0 { least } else { most };
        let last = right / if right > 0.0 { least } else { most };
        let wide = move |from: f32| {
            let widest = from / if from > 0.0 { right } else { left };
            LINE * widest.max(1.0 / most)
        };
        successors(Some(first), move |from| Some(from + wide(*from)))
            .take_while(move |from| *from < last)
            .map(move |from| self.slant(from, wide(from), sides))
            .filter(|slant| !slant.rows.is_empty())
    }

    fn slant(&self, from: f32, wide: f32, [left, right]: [f32; 2]) -> Slant {
        let (to, top, step) = (from + wide, self.zoom(0.0), self.sin);
        let [mut start, mut end] = [0.0, self.height as f32];
        // the line ends after the left side, and starts before the right side
        for (first, step) in [
            (to * top - left, to * step),
            (right - from * top, -from * step),
        ] {
            let border = -first / step;
            if step > 0.0 {
                start = border.max(start);
            } else if step < 0.0 {
                end = border.min(end);
            }
        }
        let edge = |edge: f32| [edge * (top + step / 2.0) - left, edge * step];
        Slant {
            right: from + wide / 2.0,
            wide,
            rows: start as usize..end.ceil() as usize,
            edges: [from, to].map(|to| edge(to).map(|columns| (columns * 65536.0) as i64)),
            height: self.height,
        }
    }
}

/// A line of a tilted picture.
pub struct Slant {
    /// Its ray goes so many meters to the right for every meter forward, and the line is so wide there.
    pub right: f32,
    pub wide: f32,
    pub rows: Range<usize>,
    /// Both edges move evenly from row to row: where they start, and how far they move. In columns, in parts of 65536.
    edges: [[i64; 2]; 2],
    height: usize,
}

impl Slant {
    /// Adds the painted rows to the picture. Two neighbours share an edge, so all lines together cover every pixel exactly once.
    pub fn mix(&self, line: &[u32], mixed: &mut [u64]) {
        let last = (mixed.len() / self.height * 256) as i64;
        for (row, color) in self.rows.clone().zip(line) {
            let [mut from, to] = self
                .edges
                .map(|[start, step]| ((start + step * row as i64) >> 8).clamp(0, last));
            let color = unpack(*color);
            while from < to {
                let column = from >> 8;
                let next = ((column + 1) << 8).min(to);
                mixed[column as usize * self.height + row] += color * (next - from) as u64;
                from = next;
            }
        }
    }
}

/// A color with more room for red, green and blue: 256 parts of it add up exactly.
fn unpack(color: u32) -> u64 {
    let color = u64::from(color);
    color & 0xff | (color & 0xff00) << 8 | (color & 0xff_0000) << 16
}

/// The color of a pixel when all its parts are there.
pub fn pack(mixed: u64) -> u32 {
    let mixed = (mixed + 0x80_0080_0080) >> 8;
    BLACK | (mixed & 0xff | mixed >> 8 & 0xff00 | mixed >> 16 & 0xff_0000) as u32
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
