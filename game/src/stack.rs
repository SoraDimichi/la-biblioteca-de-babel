//! The pictures of all walls in sight. A floor keeps its place in the stack, so one floor up changes only one place.

use std::ops::Range;

use crate::shelf::{WALL_BYTES, WALLS, paint_floor};
use crate::tower::FLOORS;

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

    /// Paints the floors that came into sight around `floor`. Gives the places that changed.
    pub fn follow(&mut self, floor: i32) -> Range<usize> {
        let sight = floor - FLOORS / 2..=floor + FLOORS / 2;
        let new: Vec<_> = sight
            .filter(|floor| self.floors[place(*floor)] != Some(*floor))
            .collect();
        for floor in &new {
            let place = place(*floor);
            self.floors[place] = Some(*floor);
            paint_floor(
                *floor,
                &mut self.pixels[place * FLOOR_BYTES..(place + 1) * FLOOR_BYTES],
            );
        }
        let places = || new.iter().map(|floor| place(*floor));
        places().min().unwrap_or(0)..places().max().map_or(0, |last| last + 1)
    }

    pub fn pixels(&self, places: Range<usize>) -> &[u8] {
        &self.pixels[places.start * FLOOR_BYTES..places.end * FLOOR_BYTES]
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
        assert_eq!(Stack::new().follow(0), 0..21);
    }

    #[test]
    fn same_floor_paints_nothing() {
        let mut stack = Stack::new();
        stack.follow(5);
        assert!(stack.follow(5).is_empty());
    }

    #[test]
    fn one_floor_up_or_down_paints_one_place() {
        let mut stack = Stack::new();
        stack.follow(0);
        assert_eq!(stack.follow(1), place(11)..place(11) + 1);
        assert_eq!(stack.follow(0), place(-10)..place(-10) + 1);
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
                stack.pixels(place(floor)..place(floor) + 1) == expected,
                "floor {floor}"
            );
        }
    }
}
