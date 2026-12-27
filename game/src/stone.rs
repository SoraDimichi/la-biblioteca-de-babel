//! The stone of the stairs, old and dark. All of it is in one picture, which is the same on every floor: first the steps side
//! by side, then the parapet.

use crate::light::{Color, Light};
use crate::random::SeededRandom;
use crate::tower::{LAP_STEPS, RISE};

/// Pixels in one meter. The front of a step is 3 pixels high.
pub const FINE: f32 = 15.0;
const FRONT: usize = 3;
/// Columns of one step, from the shaft to the corner of the room, and columns of the parapet beside one step.
const LONG: usize = 38;
const BESIDE: usize = 4;
/// The first column of the parapet.
const PARAPET: usize = LAP_STEPS * LONG;
/// One more column, because a place at the very end can be rounded up.
const WIDE: usize = PARAPET + LAP_STEPS * BESIDE + 1;
/// Rows of the side of the parapet. Its top is 3 more rows.
const SIDE: usize = 18;
const HIGH: usize = SIDE + 3;

const STONE: [Color; 4] = [[60, 64, 70], [55, 59, 65], [65, 68, 73], [51, 55, 61]];
const GOLD: [Color; 3] = [[150, 128, 76], [130, 110, 64], [172, 148, 92]];
const WORN_EDGE: f64 = 1.32;
const DARK_CORNER: f64 = 0.66;

/// This inscription winds up the parapet in Phoenician letters, the ancestors of ours. That alphabet has 22 letters, like the
/// Library, and it goes from right to left.
const INSCRIPTION: &str = "la biblioteca de babel";
const NAMES: &str = "abcdeilot";
const LETTERS: [&str; 7] = [
    "...#. ..##. ..#.. ..#.. ##### .#### #.... ..... ..#..",
    "...## .#.#. .#.#. ..#.. ....# ...#. #.... .###. ..#..",
    ".###. #..#. #..#. .#.#. .#### .###. #.... #...# #####",
    "#..#. .###. ...#. .#.#. ....# ..#.. #.... #...# ..#..",
    ".###. ...#. ....# #...# ##### ..#.. #...# #...# ..#..",
    "...## ..#.. ....# #...# ....# .#... #...# .###. ..#..",
    "...#. ##... ....# ##### ....# .#### .###. ..... ..#..",
];
/// Every bookcase has two letters beside it.
const LETTER_WIDE: usize = 10;

pub struct Stone {
    /// Numbers of paints, column by column, from the bottom up.
    pixels: Vec<u8>,
}

impl Stone {
    pub fn new(light: &mut Light) -> Self {
        let mut random = SeededRandom::new(1941);
        let mut pixels = vec![0; WIDE * HIGH];
        for y in 0..HIGH {
            // one tone runs over a few pixels
            let (mut tone, mut end) = (STONE[0], 0);
            for x in 0..WIDE {
                if x == end {
                    (tone, end) = (random.one(&STONE), x + random.int(2, 7));
                }
                let is_step = x < PARAPET;
                let bright = if is_step && y == 0 {
                    DARK_CORNER
                } else if (is_step && y == FRONT - 1) || (!is_step && y >= SIDE - 1) {
                    WORN_EDGE
                } else {
                    1.0
                };
                pixels[x * HIGH + y] = light.number(tone, bright);
            }
        }
        for (n, letter) in INSCRIPTION.bytes().rev().enumerate() {
            let Some(place) = NAMES.bytes().position(|name| name == letter) else {
                continue; // a space
            };
            for (row, letters) in LETTERS.iter().enumerate() {
                let is_gold = |column: &usize| letters.as_bytes()[place * 6 + column] == b'#';
                for column in (0..5).filter(is_gold) {
                    let x = PARAPET + n * LETTER_WIDE + 3 + column;
                    pixels[x * HIGH + 14 - row] = light.number(random.one(&GOLD), 1.0);
                }
            }
        }
        Self { pixels }
    }

    /// The paint at a place in the picture.
    pub fn paint(&self, [x, y]: [f32; 2]) -> u8 {
        self.pixels[x as usize * HIGH + y as usize]
    }
}

/// The place in the picture for a place on a step, in meters from the shaft and from the front edge. The front of the step
/// continues its top: it goes from -RISE to 0.
pub fn on_step(step: i32, along: f32, deep: f32) -> [f32; 2] {
    let column = step.rem_euclid(LAP_STEPS as i32) as usize * LONG;
    [column as f32 + along * FINE, FRONT as f32 + deep * FINE]
}

/// The place in the picture for a place on the parapet. `up` is the height of the slope there. `y` goes up its side and on over
/// its top, in meters.
pub fn on_parapet(step: i32, up: f32, y: f32) -> [f32; 2] {
    let column = PARAPET + step.rem_euclid(LAP_STEPS as i32) as usize * BESIDE;
    let part = up / RISE - step as f32;
    [column as f32 + part * BESIDE as f32, y * FINE]
}
