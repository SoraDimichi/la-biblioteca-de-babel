//! The pictures of everything in sight: the walls of the floors, and the wood of the stairs, which is the same on every floor.

use crate::light::Light;
use crate::shelf::{HIGH, WALL, WALLS, paint_floor};
use crate::wood::Wood;

/// Floors in sight: the current one, and the same number above and below.
const FLOORS: i32 = 11;
const FLOOR: usize = WALLS * WALL;

pub struct Stack {
    pub wood: Wood,
    floors: Vec<Option<i32>>,
    /// Numbers of paints.
    pixels: Vec<u8>,
}

impl Stack {
    pub fn new(light: &mut Light) -> Self {
        Self {
            wood: Wood::new(light),
            floors: vec![None; FLOORS as usize],
            pixels: vec![0; FLOORS as usize * FLOOR],
        }
    }

    /// Paints the floors that came into sight around `floor`.
    pub fn follow(&mut self, floor: i32, light: &mut Light) {
        let sight = floor - FLOORS / 2..=floor + FLOORS / 2;
        let new: Vec<_> = sight
            .filter(|floor| self.floors[place(*floor)] != Some(*floor))
            .collect();
        for floor in new {
            self.floors[place(floor)] = Some(floor);
            paint_floor(
                floor,
                light,
                &mut self.pixels[place(floor) * FLOOR..][..FLOOR],
            );
        }
    }

    /// One column of a wall, from its lowest pixel up.
    pub fn column(&self, floor: i32, wall: usize, x: usize) -> &[u8] {
        &self.pixels[place(floor) * FLOOR + wall * WALL + x * HIGH..][..HIGH]
    }
}

fn place(floor: i32) -> usize {
    floor.rem_euclid(FLOORS) as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_of_all_paints_fit_into_a_byte() {
        let mut light = Light::new();
        let mut stack = Stack::new(&mut light);
        for floor in 0..20 {
            stack.follow(floor * FLOORS, &mut light);
        }
        assert!(light.count() <= 256, "{}", light.count());
    }

    #[test]
    fn every_floor_in_sight_has_its_own_books() {
        let mut light = Light::new();
        let mut stack = Stack::new(&mut light);
        for floor in [0, 1, 2, 1, 0, -1, -2, 500, 499] {
            stack.follow(floor, &mut light);
        }
        for floor in 494..=504 {
            let mut expected = vec![0; FLOOR];
            paint_floor(floor, &mut light, &mut expected);
            for (wall, x) in [(0, 0), (2, 33), (5, 79)] {
                assert!(
                    stack.column(floor, wall, x) == &expected[(wall * WALL + x * HIGH)..][..HIGH],
                    "floor {floor}"
                );
            }
        }
    }
}
