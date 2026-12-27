//! The pictures of everything in sight, and the light that shines on them: the walls of the floors, and the wood of the stairs,
//! which is the same on every floor.

use crate::light::Light;
use crate::shelf::{HIGH, WALL_PIXELS, paint_row};
use crate::tower::{LAP_FLOORS, ROWS, WALLS};
use crate::wood::Wood;

/// So many floors are in sight above and below the current one. One lap further are the floors that can come into sight.
pub const SIGHT: i32 = 5;
const FARTHEST: i32 = SIGHT + LAP_FLOORS as i32;
const FLOORS: i32 = 2 * FARTHEST + 1;
const FLOOR_PIXELS: usize = WALLS * WALL_PIXELS;

pub struct Stack {
    pub light: Light,
    pub wood: Wood,
    floors: Vec<Floor>,
    /// Numbers of paints.
    pixels: Vec<u8>,
}

#[derive(Clone, Default)]
struct Floor {
    number: i32,
    /// Rows that have their paint. The rows of all walls count one after the other.
    rows: usize,
}

impl Stack {
    pub fn new() -> Self {
        let mut light = Light::new();
        Self {
            wood: Wood::new(&mut light),
            light,
            floors: vec![Floor::default(); FLOORS as usize],
            pixels: vec![0; FLOORS as usize * FLOOR_PIXELS],
        }
    }

    /// Paints everything around `current` that is in sight and has no paint yet. When all of it is there, it paints one row of a
    /// floor that can come into sight. So a new lap does not have to wait for its books.
    pub fn follow(&mut self, current: i32) {
        for far in 0..=FARTHEST {
            for number in [current - far, current + far] {
                let floor = &mut self.floors[place(number)];
                if floor.number != number {
                    *floor = Floor { number, rows: 0 };
                }
                while floor.rows < WALLS * ROWS {
                    let (wall, row) = (floor.rows / ROWS, floor.rows % ROWS);
                    let start = place(number) * FLOOR_PIXELS + wall * WALL_PIXELS;
                    let pixels = &mut self.pixels[start..][..WALL_PIXELS];
                    paint_row(number, wall, row, &mut self.light, pixels);
                    floor.rows += 1;
                    if far > SIGHT {
                        return;
                    }
                }
            }
        }
    }

    /// One column of a wall, from its lowest pixel up.
    pub fn column(&self, floor: i32, wall: usize, x: usize) -> &[u8] {
        &self.pixels[place(floor) * FLOOR_PIXELS + wall * WALL_PIXELS + x * HIGH..][..HIGH]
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
        let mut stack = Stack::new();
        for floor in 0..20 {
            stack.follow(floor * FLOORS);
        }
        let count = stack.light.count();
        assert!(count <= 256, "{count}");
    }

    #[test]
    fn every_floor_in_sight_has_its_own_books() {
        let mut stack = Stack::new();
        for floor in [0, 1, 2, 1, 0, -1, -2, 500, 499] {
            stack.follow(floor);
        }
        for floor in 494..=504 {
            for (wall, x) in [(0, 0), (2, 33), (5, 79)] {
                let mut expected = vec![0; WALL_PIXELS];
                for row in 0..ROWS {
                    paint_row(floor, wall, row, &mut stack.light, &mut expected);
                }
                assert!(
                    stack.column(floor, wall, x) == &expected[x * HIGH..][..HIGH],
                    "floor {floor}"
                );
            }
        }
    }

    #[test]
    fn books_of_the_next_lap_are_there_in_advance() {
        let mut stack = Stack::new();
        let rows = |stack: &Stack| stack.floors.iter().map(|floor| floor.rows).sum::<usize>();
        stack.follow(0);
        for _ in 0..4 * WALLS * ROWS {
            let before = rows(&stack);
            stack.follow(0);
            assert!(rows(&stack) <= before + 1);
        }
        // one lap up or down: every floor in sight is there
        for number in -FARTHEST..=FARTHEST {
            let floor = &stack.floors[place(number)];
            assert_eq!((floor.number, floor.rows), (number, WALLS * ROWS));
        }
    }
}
