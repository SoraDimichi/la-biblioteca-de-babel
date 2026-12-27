//! Where a book is, and the number that makes it. A change here changes every book of the library.

use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Address {
    pub floor: i32,
    pub wall: usize,
    pub shelf: usize,
    pub book: usize,
}

impl Address {
    pub fn seed(self) -> u32 {
        let seed = hash(i64::from(self.floor) + 10_000, self.wall + 10_000);
        let seed = hash(i64::from(seed), self.shelf + 10_000);
        hash(i64::from(seed), self.book)
    }
}

impl fmt::Display for Address {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "Floor {} · Wall {} · Shelf {} · Book {}",
            self.floor, self.wall, self.shelf, self.book
        )
    }
}

pub fn hash(a: i64, b: usize) -> u32 {
    let mixed = scramble(a) ^ b as u32;
    let mixed = scramble(i64::from(((mixed >> 16) ^ mixed) as i32));
    (mixed >> 16) ^ mixed
}

/// The first version of the game multiplied signed 32-bit numbers as 64-bit floats. The rounding is part of the result.
fn scramble(value: i64) -> u32 {
    (value as f64 * f64::from(0x45d9f3b)) as i64 as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    // The expected numbers come from the first version of the game, which was written in TypeScript.

    #[test]
    fn hash_keeps_the_old_values() {
        let old = [
            (1, 2, 678020197),
            (0, 0, 0),
            (10000, 10003, 3791388059),
            (4294967295, 0, 4153760259),
            (4294967295, 409, 904571187),
            (3735928559, 77, 3582171971),
            (-3, 10001, 4035317282),
            (-250000, 10005, 423566783),
        ];
        for (a, b, value) in old {
            assert_eq!(hash(a, b), value, "hash({a}, {b})");
        }
    }

    #[test]
    fn addresses_keep_the_old_seeds() {
        let old = [
            ((0, 0, 0, 0), 542475717),
            ((0, 3, 2, 17), 1959882833),
            ((-1, 5, 0, 34), 2608135092),
            ((-20000, 1, 1, 1), 3674733511),
            ((2147483647, 5, 4, 34), 1065569059),
        ];
        for ((floor, wall, shelf, book), seed) in old {
            assert_eq!(
                Address {
                    floor,
                    wall,
                    shelf,
                    book
                }
                .seed(),
                seed,
                "floor {floor}"
            );
        }
    }

    #[test]
    fn address_reads_as_words() {
        let address = Address {
            floor: -1,
            wall: 5,
            shelf: 0,
            book: 34,
        };
        assert_eq!(address.to_string(), "Floor -1 · Wall 5 · Shelf 0 · Book 34");
    }
}
