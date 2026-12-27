//! The book randomizer: what the books of a shelf look like, and which book is where on a wall.

use crate::address::Address;
use crate::random::SeededRandom;

pub const WALLS: usize = 6;
const SHELVES: usize = 5;
const BOOKS: usize = 35;

/// One wall is a square picture, 80 pixels wide. A shelf takes 16 rows of it, and its books stand on row 3.
pub const SIDE: usize = 80;
const TALL: usize = SIDE / SHELVES;
const FOOT: usize = 3;
pub const WALL_BYTES: usize = SIDE * SIDE * 4;

type Color = [u8; 3];
const COVERS: [Color; 6] = [
    [158, 34, 28],
    [122, 64, 32],
    [92, 110, 38],
    [164, 128, 44],
    [32, 102, 84],
    [48, 78, 128],
];
const PALE_LABEL: Color = [196, 190, 176];
const DARK_LABEL: Color = [66, 62, 60];
const WOOD: [Color; 5] = [
    [176, 138, 84],
    [152, 116, 68],
    [164, 134, 82],
    [190, 156, 104],
    [140, 104, 62],
];
const BACK: [Color; 4] = [[36, 27, 17], [32, 24, 15], [40, 30, 19], [29, 22, 14]];
/// A height that is listed twice comes twice as often.
const HEIGHTS: [usize; 9] = [6, 8, 9, 10, 10, 11, 11, 12, 12];

struct Spine {
    from: usize,
    to: usize,
    height: usize,
    color: Color,
    shade: f64,
    label: Option<Label>,
}

struct Label {
    from: usize,
    to: usize,
    color: Color,
}

/// A book that the eyes point at.
#[derive(Clone, Copy)]
pub struct Aim {
    pub address: Address,
    /// Left, bottom, right and top of the book, in pixels of its wall.
    pub edges: [f32; 4],
}

fn random_shelf(random: &mut SeededRandom) -> Vec<Spine> {
    let width = (SIDE - 2) as f64 / BOOKS as f64;
    let mut edge = |book: usize| {
        let shift = if book.is_multiple_of(BOOKS) {
            0.0
        } else {
            (random.share() - 0.5) * 0.5
        };
        1 + ((book as f64 + shift) * width).round() as usize
    };
    let edges: Vec<_> = (0..=BOOKS).map(&mut edge).collect();
    let mut last = None;
    let mut spine = |edges: &[usize]| {
        let covers: Vec<_> = COVERS
            .into_iter()
            .filter(|cover| Some(*cover) != last)
            .collect();
        let color = random.one(&covers);
        last = Some(color);
        let height = random.one(&HEIGHTS);
        let shade = 0.74 + random.share() * 0.42;
        let label = (random.share() < 0.4).then(|| {
            let from = height - random.int(3, 5);
            let color = if random.share() < 0.3 {
                DARK_LABEL
            } else {
                PALE_LABEL
            };
            Label {
                from,
                to: from + random.int(1, 2),
                color,
            }
        });
        Spine {
            from: edges[0],
            to: edges[1],
            height,
            color,
            shade,
            label,
        }
    };
    edges.windows(2).map(&mut spine).collect()
}

/// Paints the six walls of one floor: red, green, blue and alpha of every pixel, lowest row first.
pub fn paint_floor(floor: i32, pixels: &mut [u8]) {
    let (shelves, _) = pixels.as_chunks_mut::<{ WALL_BYTES / SHELVES }>();
    for (place, shelf) in shelves.iter_mut().enumerate() {
        let address = Address {
            floor,
            wall: place / SHELVES,
            shelf: SHELVES - 1 - place % SHELVES,
            book: 0,
        };
        let mut random = SeededRandom::new(address.seed());
        let spines = random_shelf(&mut random);
        paint_wood(&mut random, shelf);
        for spine in &spines {
            paint_book(spine, shelf);
        }
    }
}

fn paint_wood(random: &mut SeededRandom, shelf: &mut [u8]) {
    for y in 0..TALL {
        let mut grain = (WOOD[0], 0);
        for x in 0..SIDE {
            // one tone of wood runs over a few pixels
            grain = if x < grain.1 {
                grain
            } else {
                (random.one(&WOOD), x + random.int(2, 6))
            };
            let is_wood = y == 1 || y == 2 || x == 0 || x == SIDE - 1;
            let color = if is_wood { grain.0 } else { random.one(&BACK) };
            put(shelf, x, y, color, if y == 1 { 0.62 } else { 1.0 });
        }
    }
}

fn paint_book(spine: &Spine, shelf: &mut [u8]) {
    for y in 0..spine.height {
        let label = spine
            .label
            .as_ref()
            .filter(|label| (label.from..label.to).contains(&y));
        let color = label.map_or(spine.color, |label| label.color);
        let foot = if y == 0 { 0.78 } else { 1.0 };
        for x in spine.from..spine.to {
            let is_left_half = (x - spine.from) * 2 < spine.to - spine.from;
            let side = if is_left_half { 1.0 } else { 0.74 };
            put(shelf, x, FOOT + y, color, spine.shade * side * foot);
        }
    }
}

fn put(shelf: &mut [u8], x: usize, y: usize, color: Color, light: f64) {
    let at = (y * SIDE + x) * 4;
    let [red, green, blue] = color.map(|part| (f64::from(part) * light) as u8);
    shelf[at..at + 4].copy_from_slice(&[red, green, blue, 255]);
}

/// The book at a point of a wall. `u` goes from left to right and `v` from the bottom to the top, both from 0 to 1.
pub fn book_at(floor: i32, wall: usize, u: f64, v: f64) -> Aim {
    let row = ((v * SHELVES as f64) as usize).min(SHELVES - 1);
    let first = Address {
        floor,
        wall,
        shelf: SHELVES - 1 - row,
        book: 0,
    };
    let spines = random_shelf(&mut SeededRandom::new(first.seed()));
    let book = spines
        .iter()
        .position(|spine| u * (SIDE as f64) < spine.to as f64)
        .unwrap_or(BOOKS - 1);
    let Spine {
        from, to, height, ..
    } = spines[book];
    let foot = row * TALL + FOOT;
    Aim {
        address: Address { book, ..first },
        edges: [from, foot, to, foot + height].map(|edge| edge as f32),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn many_shelves() -> impl Iterator<Item = Vec<Spine>> {
        (0..2000).map(|seed| random_shelf(&mut SeededRandom::new(seed)))
    }

    fn painted(floor: i32) -> Vec<u8> {
        let mut pixels = vec![0; WALLS * WALL_BYTES];
        paint_floor(floor, &mut pixels);
        pixels
    }

    #[test]
    fn shelf_is_full_without_holes() {
        for shelf in many_shelves() {
            assert_eq!(shelf.len(), 35);
            assert_eq!((shelf[0].from, shelf[34].to), (1, SIDE - 1));
            assert!(
                shelf
                    .iter()
                    .all(|book| book.from < book.to && FOOT + book.height < TALL)
            );
            assert!(shelf.windows(2).all(|pair| pair[0].to == pair[1].from));
        }
    }

    #[test]
    fn neighbours_have_different_colors() {
        assert!(
            many_shelves().all(|shelf| shelf.windows(2).all(|pair| pair[0].color != pair[1].color))
        );
    }

    #[test]
    fn labels_stay_on_their_book() {
        let books = many_shelves().flatten();
        let labels: Vec<_> = books
            .filter_map(|book| book.label.map(|label| (label, book.height)))
            .collect();
        assert!(labels.len() > 20_000);
        assert!(
            labels
                .iter()
                .all(|(label, height)| label.from < label.to && label.to <= *height)
        );
    }

    #[test]
    fn one_floor_always_looks_the_same() {
        assert!(painted(12) == painted(12));
    }

    #[test]
    fn every_shelf_looks_different() {
        let floors = [-1, 0, 1].map(painted).concat();
        let shelves: HashSet<_> = floors.chunks(WALL_BYTES / SHELVES).collect();
        assert_eq!(shelves.len(), 3 * WALLS * SHELVES);
    }

    #[test]
    fn aim_finds_the_book_that_is_painted_there() {
        for (wall, picture) in painted(-7).chunks(WALL_BYTES).enumerate() {
            let is_book = |x, y| {
                !BACK
                    .iter()
                    .any(|tone| picture[(y * SIDE + x) * 4..].starts_with(tone))
            };
            for (shelf, x) in (0..SHELVES).flat_map(|shelf| (1..SIDE - 1).map(move |x| (shelf, x)))
            {
                let bottom = (SHELVES - 1 - shelf) * TALL;
                let aim = book_at(
                    -7,
                    wall,
                    (x as f64 + 0.5) / 80.0,
                    (bottom as f64 + 8.0) / 80.0,
                );
                let [left, foot, right, top] = aim.edges.map(|edge| edge as usize);
                assert_eq!(
                    (aim.address.floor, aim.address.wall, aim.address.shelf),
                    (-7, wall, shelf)
                );
                assert!((left..right).contains(&x));
                assert!((foot..top).all(|y| is_book(x, y)), "{}", aim.address);
                assert!(
                    (top..bottom + TALL).all(|y| !is_book(x, y)),
                    "{}",
                    aim.address
                );
            }
        }
    }

    #[test]
    fn books_count_from_left_to_right() {
        let books: Vec<_> = (0..SIDE)
            .map(|x| book_at(3, 2, x as f64 / 80.0, 0.5).address.book)
            .collect();
        assert!(books.is_sorted());
        assert_eq!(books.iter().collect::<HashSet<_>>().len(), BOOKS);
    }

    #[test]
    fn edges_of_the_wall_belong_to_the_nearest_book() {
        let corners = [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)]
            .map(|(u, v)| book_at(0, 0, u, v).address);
        assert_eq!(
            corners.map(|at| (at.shelf, at.book)),
            [(4, 0), (4, 34), (0, 0), (0, 34)]
        );
    }
}
