//! The dark wood of the stairs. All of it is in one picture, which is the same on every floor: first the boards of the steps side
//! by side, then the handrail.

use crate::light::{Color, Light};
use crate::random::SeededRandom;
use crate::tower::{LAP_STEPS, RISE};

/// Pixels in one meter, like on the walls.
const FINE: f32 = 16.0;
/// Columns of one board, from the shaft to the corner of the room, and columns of the handrail beside it.
const LONG: usize = 40;
const BESIDE: usize = 4;
/// The first column of the handrail, and columns of one lap.
const RAIL: usize = LAP_STEPS * LONG;
const LAP: usize = LAP_STEPS * BESIDE;
/// A ray can go on into the lap before or after its own. So the handrail is there twice, from half a lap before to half a lap
/// after. The last column is for places at the very end.
const WIDE: usize = RAIL + 2 * LAP + 1;
/// The first row is the side of a board or of the handrail. The others are its top.
const HIGH: usize = 10;

const WALNUT: [Color; 4] = [[80, 56, 43], [71, 49, 37], [88, 62, 47], [63, 43, 33]];
/// The front edge of a step and the middle of the handrail are worn, so they are brighter.
const EDGE: f64 = 1.3;

/// A turned baluster: half of its width in every part from the bottom to the top, in meters.
pub const BALUSTER: [f32; 24] = [
    0.024, 0.024, 0.024, 0.014, 0.027, 0.012, 0.018, 0.023, 0.026, 0.025, 0.022, 0.019, 0.016,
    0.014, 0.012, 0.011, 0.021, 0.011, 0.013, 0.015, 0.017, 0.024, 0.022, 0.022,
];

pub struct Wood {
    /// Numbers of paints, column by column, from the bottom up.
    pixels: Vec<u8>,
    /// The paints of the left and of the right half of a baluster.
    pub baluster: [u8; 2],
}

impl Wood {
    pub fn new(light: &mut Light) -> Self {
        let mut random = SeededRandom::new(1941);
        let mut pixels = vec![0; WIDE * HIGH];
        for y in 0..HIGH {
            // the grain: one tone runs over many pixels
            let (mut tone, mut end) = (WALNUT[0], 0);
            for x in 0..WIDE {
                if x == end {
                    (tone, end) = (random.one(&WALNUT), x + random.int(5, 16));
                }
                let bright = match (x < RAIL, y) {
                    (true, 0 | 1) | (false, 2) => EDGE,
                    (true, _) => 1.0,
                    (false, _) => 0.8,
                };
                pixels[x * HIGH + y] = light.number(tone, bright);
            }
        }
        // every lap looks the same
        pixels.copy_within(RAIL * HIGH..(RAIL + LAP) * HIGH, (RAIL + LAP) * HIGH);
        Self {
            pixels,
            baluster: [1.0, 0.7].map(|side| light.number(WALNUT[0], side)),
        }
    }

    /// The paint at a place in the picture.
    pub fn paint(&self, [x, y]: [f32; 2]) -> u8 {
        self.pixels[x as usize * HIGH + y as usize]
    }
}

/// The place in the picture for a place on a step, in meters from the shaft and from the front edge.
pub fn on_step(step: i32, along: f32, deep: f32) -> [f32; 2] {
    let column = step.rem_euclid(LAP_STEPS as i32) as usize * LONG;
    // a rounded 0 must not be on the side of the board
    [column as f32 + along * FINE, 1.0 + deep.max(0.001) * FINE]
}

/// The place in the picture for a place on the handrail. `up` is the height of the slope there.
pub fn on_rail(up: f32, y: f32) -> [f32; 2] {
    let step = up / RISE + LAP_STEPS as f32 / 2.0;
    [RAIL as f32 + step * BESIDE as f32, y]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tower::LAP_HEIGHT;

    #[test]
    fn handrail_looks_the_same_after_a_lap() {
        let wood = Wood::new(&mut Light::new());
        let paint = |up: f32| wood.paint(on_rail(up, 2.0));
        let places = (0..120).map(|n| (n as f32 - 59.5) * LAP_HEIGHT / 120.0);
        assert!(
            places
                .into_iter()
                .all(|up| paint(up) == paint(up + LAP_HEIGHT))
        );
    }
}
