//! The tower is a flat map: a hexagon of walls with a round shaft in the middle.
//!
//! The spiral is a trick. No height is in the map: the height of the stairs follows from the angle around the middle, and
//! everything repeats with every floor. In front of one bookcase the stairs climb exactly one shelf. So the boards of all
//! bookcases line up, and the stairs never cover a book.

use std::f32::consts::{FRAC_PI_3, TAU};

pub const WALLS: usize = 6;
/// Bookcases side by side on one wall.
pub const CASES: usize = 2;
/// Shelves with books on one floor. Below them is one more shelf height of plain wood, because the stairs are in front of it.
pub const SHELVES: usize = 5;
pub const ROWS: usize = SHELVES + 1;
/// Everything in the tower is made of pixels. This is their number in one meter.
pub const FINE: usize = 16;

/// A shelf is 1 m high.
pub const FLOOR_HEIGHT: f32 = ROWS as f32;
/// Two stairs wind around the same shaft, one above the other. That makes them steep: a lap goes up two floors.
pub const LAP_FLOORS: usize = WALLS * CASES / ROWS;
pub const LAP_HEIGHT: f32 = (WALLS * CASES) as f32;

/// There are 5 steps in front of one bookcase.
pub const LAP_STEPS: usize = WALLS * CASES * 5;
pub const RISE: f32 = LAP_HEIGHT / LAP_STEPS as f32;
/// A step is one board. It is this thick: one pixel.
pub const BOARD: f32 = 1.0 / FINE as f32;

/// The length of a wall, and the pixel columns of one of its bookcases.
pub const SIDE: f32 = 5.0;
pub const CASE: usize = SIDE as usize * FINE / CASES;
/// From the middle of the tower to a wall, to the round edge of the shaft, and to the railing.
pub const WALL: f32 = 4.330_127;
pub const SHAFT: f32 = WALL - 1.8;
pub const RAILING: f32 = SHAFT + 0.06;

/// The height of the slope under the stairs at a place, from 0 to the height of a lap.
pub fn slope([x, y]: [f32; 2]) -> f32 {
    y.atan2(x).rem_euclid(TAU) / TAU * LAP_HEIGHT
}

/// The height of the feet at a place. Steps count as a slope.
pub fn climb(place: [f32; 2]) -> f32 {
    slope(place) + RISE / 2.0
}

/// The direction from the middle to a wall.
pub fn outward(wall: usize) -> [f32; 2] {
    let (sin, cos) = ((wall as f32 + 0.5) * FRAC_PI_3).sin_cos();
    [cos, sin]
}

/// The nearest place on the stairs, away from the walls and from the railing.
pub fn keep_inside(place: [f32; 2]) -> [f32; 2] {
    let [x, y] = (0..WALLS).map(outward).fold(place, |[x, y], [ox, oy]| {
        let too_far = (x * ox + y * oy - (WALL - 0.4)).max(0.0);
        [x - ox * too_far, y - oy * too_far]
    });
    let nearest = SHAFT + 0.34;
    if x.hypot(y) >= nearest {
        return [x, y];
    }
    let (sin, cos) = y.atan2(x).sin_cos();
    [cos * nearest, sin * nearest]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::random::SeededRandom;

    #[test]
    fn stairs_climb_all_the_time() {
        let place = |n: u32| {
            let (sin, cos) = ((n as f32 + 0.5) / 720.0 * TAU).sin_cos();
            [cos * 3.4, sin * 3.4]
        };
        let heights: Vec<_> = (0..720).map(|n| climb(place(n))).collect();
        assert!(
            heights
                .windows(2)
                .all(|pair| (pair[1] - pair[0] - LAP_HEIGHT / 720.0).abs() < 1e-4)
        );
    }

    #[test]
    fn a_person_on_the_stairs_is_not_moved() {
        assert_eq!(keep_inside([-3.766, -0.8]), [-3.766, -0.8]);
    }

    #[test]
    fn nobody_leaves_the_stairs() {
        let mut random = SeededRandom::new(1);
        let places = (0..10_000).map(|_| [(); 2].map(|_| random.share() as f32 * 20.0 - 10.0));
        for [x, y] in places.chain([[0.0, 0.0]]).map(keep_inside) {
            let to_the_wall = (0..WALLS)
                .map(outward)
                .map(|[ox, oy]| x * ox + y * oy)
                .fold(f32::MIN, f32::max);
            assert!(
                x.hypot(y) > SHAFT + 0.3 && to_the_wall < WALL - 0.3,
                "{x} {y}"
            );
        }
    }
}
