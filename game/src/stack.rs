//! The pictures of all walls in sight. A floor keeps its place in the stack, so one floor up changes only one place.

use crate::shelf::{WALL_BYTES, WALLS, paint_floor};

/// Floors to draw: the current one, and the same number above and below.
pub const FLOORS: i32 = 21;
const FLOOR_BYTES: usize = WALLS * WALL_BYTES;

pub struct Stack {
    floors: [Option<i32>; FLOORS as usize],
    pixels: Vec<u8>,
}

impl Stack {
    pub fn new() -> Self {
        Self {
            floors: [None; FLOORS as usize],
            pixels: vec![0; FLOORS as usize * FLOOR_BYTES],
        }
    }

    /// Paints the floors that came into sight around `floor`. Gives the number of the first new picture, and the pixels
    /// from there to the last new picture.
    pub fn follow(&mut self, floor: i32) -> Option<(usize, &[u8])> {
        let sight = floor - FLOORS / 2..=floor + FLOORS / 2;
        let new: Vec<_> = sight
            .filter(|floor| self.floors[place(*floor)] != Some(*floor))
            .collect();
        for floor in &new {
            let place = place(*floor);
            self.floors[place] = Some(*floor);
            paint_floor(
                *floor,
                &mut self.pixels[place * FLOOR_BYTES..][..FLOOR_BYTES],
            );
        }
        let first = new.iter().map(|floor| place(*floor)).min()?;
        let last = new.iter().map(|floor| place(*floor)).max()?;
        Some((
            first * WALLS,
            &self.pixels[first * FLOOR_BYTES..(last + 1) * FLOOR_BYTES],
        ))
    }
}

pub fn place(floor: i32) -> usize {
    floor.rem_euclid(FLOORS) as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_look_paints_every_place() {
        let mut stack = Stack::new();
        let (first, pixels) = stack.follow(0).unwrap();
        assert_eq!((first, pixels.len()), (0, 21 * FLOOR_BYTES));
    }

    #[test]
    fn same_floor_paints_nothing() {
        let mut stack = Stack::new();
        stack.follow(5);
        assert!(stack.follow(5).is_none());
    }

    #[test]
    fn one_floor_up_or_down_paints_that_floor_only() {
        let mut stack = Stack::new();
        stack.follow(0);
        for (floor, new) in [(1, 11), (0, -10), (-1, -11)] {
            let mut expected = vec![0; FLOOR_BYTES];
            paint_floor(new, &mut expected);
            let (first, pixels) = stack.follow(floor).unwrap();
            assert_eq!(first, place(new) * WALLS);
            assert!(pixels == expected, "floor {new}");
        }
    }

    #[test]
    fn every_place_shows_its_floor() {
        let mut stack = Stack::new();
        for floor in [0, 1, 2, 1, 0, -1, -2, 500, 499] {
            stack.follow(floor);
        }
        for floor in 489..=509 {
            let mut expected = vec![0; FLOOR_BYTES];
            paint_floor(floor, &mut expected);
            assert!(
                stack.pixels[place(floor) * FLOOR_BYTES..][..FLOOR_BYTES] == expected,
                "floor {floor}"
            );
        }
    }
}
