//! The book randomizer: what the books of a shelf look like, and which book is where on a wall.

use crate::address::Address;
use crate::light::{Color, Light};
use crate::random::SeededRandom;

pub const WALLS: usize = 6;
/// Bookcases side by side on one wall.
pub const CASES: usize = 2;
pub const SHELVES: usize = 5;
const BOOKS: usize = 35;

/// The picture of one wall. A shelf takes 16 pixel rows, and its books stand on row 3. Below the shelves is one more
/// shelf height of plain wood, because the stairs are in front of it.
pub const WIDE: usize = 80;
pub const HIGH: usize = ROWS * TALL;
pub const ROWS: usize = SHELVES + 1;
const TALL: usize = 16;
const FOOT: usize = 3;
const CASE: usize = WIDE / CASES;
/// Pixels of one wall.
pub const WALL: usize = WIDE * HIGH;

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
const SHADES: [f64; 6] = [0.74, 0.82, 0.90, 0.99, 1.08, 1.16];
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
#[derive(Clone, Copy, PartialEq)]
pub struct Aim {
    pub address: Address,
    /// Left, bottom, right and top of the book, in pixels of its wall.
    pub edges: [f32; 4],
}

fn random_shelf(random: &mut SeededRandom) -> Vec<Spine> {
    let edges: Vec<_> = (0..CASES)
        .flat_map(|case| random_edges(random, case))
        .collect();
    let mut last = None;
    let mut spine = |[from, to]: [usize; 2]| {
        let covers: Vec<_> = COVERS
            .into_iter()
            .filter(|cover| Some(*cover) != last)
            .collect();
        let color = random.one(&covers);
        last = Some(color);
        let height = random.one(&HEIGHTS);
        let shade = random.one(&SHADES);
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
            from,
            to,
            height,
            color,
            shade,
            label,
        }
    };
    edges.into_iter().map(&mut spine).collect()
}

/// Left and right edges of the books in one bookcase. The books fill it from post to post.
fn random_edges(random: &mut SeededRandom, case: usize) -> Vec<[usize; 2]> {
    let books = BOOKS * (case + 1) / CASES - BOOKS * case / CASES;
    let width = (CASE - 2) as f64 / books as f64;
    let mut edge = |book: usize| {
        let shift = if book.is_multiple_of(books) {
            0.0
        } else {
            (random.share() - 0.5) * 0.5
        };
        case * CASE + 1 + ((book as f64 + shift) * width).round() as usize
    };
    let edges: Vec<_> = (0..=books).map(&mut edge).collect();
    edges.array_windows().copied().collect()
}

/// Paints the six walls of one floor. Every pixel gets the number of a paint. The pixels go column by column, and every
/// column starts at the bottom.
pub fn paint_floor(floor: i32, light: &mut Light, pixels: &mut [u8]) {
    let (walls, _) = pixels.as_chunks_mut::<WALL>();
    for (place, wall) in walls.iter_mut().enumerate() {
        for row in 0..ROWS {
            let shelf = SHELVES - row;
            let mut random = SeededRandom::new(
                Address {
                    floor,
                    wall: place,
                    shelf,
                    book: 0,
                }
                .seed(),
            );
            let mut row = Row {
                pixels: wall,
                bottom: row * TALL,
                light,
            };
            if shelf == SHELVES {
                // long planks behind the stairs
                row.paint_wood(&mut random, 24, |x, y| {
                    Some(if is_post(x) {
                        1.0
                    } else if y % 5 == 0 {
                        0.3
                    } else {
                        0.5
                    })
                });
                continue;
            }
            let spines = random_shelf(&mut random);
            row.paint_wood(&mut random, 6, |x, y| match y {
                1 => Some(0.62),
                2 => Some(1.0),
                _ => is_post(x).then_some(1.0),
            });
            for spine in &spines {
                row.paint_book(spine);
            }
        }
    }
}

/// The first and the last column of a bookcase.
fn is_post(x: usize) -> bool {
    x.is_multiple_of(CASE) || (x + 1).is_multiple_of(CASE)
}

/// The pixels of one shelf in the picture of a wall.
struct Row<'a> {
    pixels: &'a mut [u8],
    bottom: usize,
    light: &'a mut Light,
}

impl Row<'_> {
    /// One tone of wood runs over a few pixels, up to `grain`. `bright` gives the brightness of the wood at a pixel. Without
    /// wood there is the dark back of the bookcase.
    fn paint_wood(
        &mut self,
        random: &mut SeededRandom,
        grain: usize,
        bright: impl Fn(usize, usize) -> Option<f64>,
    ) {
        for y in 0..TALL {
            let (mut tone, mut end) = (WOOD[0], 0);
            for x in 0..WIDE {
                if x == end {
                    (tone, end) = (random.one(&WOOD), x + random.int(grain / 3, grain));
                }
                let (color, bright) =
                    bright(x, y).map_or_else(|| (random.one(&BACK), 1.0), |bright| (tone, bright));
                let paint = self.light.number(color, bright);
                self.pixels[x * HIGH + self.bottom + y] = paint;
            }
        }
    }

    fn paint_book(&mut self, spine: &Spine) {
        for y in 0..spine.height {
            let label = spine
                .label
                .as_ref()
                .filter(|label| (label.from..label.to).contains(&y));
            let color = label.map_or(spine.color, |label| label.color);
            let foot = if y == 0 { 0.78 } else { 1.0 };
            let [left, right] =
                [1.0, 0.74].map(|side| self.light.number(color, spine.shade * side * foot));
            for x in spine.from..spine.to {
                let is_left_half = (x - spine.from) * 2 < spine.to - spine.from;
                self.pixels[x * HIGH + self.bottom + FOOT + y] =
                    if is_left_half { left } else { right };
            }
        }
    }
}

/// The book at a point of a wall. `u` goes from left to right and `v` from the bottom to the top, both from 0 to 1.
pub fn book_at(floor: i32, wall: usize, u: f64, v: f64) -> Option<Aim> {
    let row = ((v * ROWS as f64) as usize).min(SHELVES);
    if row == 0 {
        return None;
    }
    let first = Address {
        floor,
        wall,
        shelf: SHELVES - row,
        book: 0,
    };
    let spines = random_shelf(&mut SeededRandom::new(first.seed()));
    // the last post of a bookcase is next to the last book of this bookcase, not of the next one
    let case = ((u * CASES as f64) as usize).min(CASES - 1);
    let x = (u * WIDE as f64).min(((case + 1) * CASE) as f64 - 1.5);
    let book = spines
        .iter()
        .position(|spine| x < spine.to as f64)
        .expect("the books fill the bookcase");
    let Spine {
        from, to, height, ..
    } = spines[book];
    let foot = row * TALL + FOOT;
    Some(Aim {
        address: Address { book, ..first },
        edges: [from, foot, to, foot + height].map(|edge| edge as f32),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn many_shelves() -> impl Iterator<Item = Vec<Spine>> {
        (0..2000).map(|seed| random_shelf(&mut SeededRandom::new(seed)))
    }

    fn painted(floor: i32, light: &mut Light) -> Vec<u8> {
        let mut pixels = vec![0; WALLS * WALL];
        paint_floor(floor, light, &mut pixels);
        pixels
    }

    #[test]
    fn books_fill_every_case_from_post_to_post() {
        for shelf in many_shelves() {
            assert_eq!(shelf.len(), 35);
            assert!(
                shelf
                    .iter()
                    .all(|book| book.from < book.to && FOOT + book.height < TALL)
            );
            for (n, case) in shelf
                .chunk_by(|a, b| a.from / CASE == b.from / CASE)
                .enumerate()
            {
                assert_eq!(
                    (case[0].from, case[case.len() - 1].to),
                    (n * CASE + 1, (n + 1) * CASE - 1)
                );
                assert!(case.windows(2).all(|pair| pair[0].to == pair[1].from));
            }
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
        let mut light = Light::new();
        assert!(painted(12, &mut light) == painted(12, &mut light));
    }

    #[test]
    fn every_shelf_looks_different() {
        let mut light = Light::new();
        let floors = [-1, 0, 1].map(|floor| painted(floor, &mut light)).concat();
        let row = |wall: &[u8], row: usize| {
            wall.chunks(HIGH)
                .flat_map(|column| column[row * TALL..][..TALL].to_vec())
                .collect::<Vec<_>>()
        };
        let rows: HashSet<_> = floors
            .chunks(WALL)
            .flat_map(|wall| (0..ROWS).map(move |n| row(wall, n)))
            .collect();
        assert_eq!(rows.len(), 3 * WALLS * ROWS);
    }

    #[test]
    fn aim_finds_the_book_that_is_painted_there() {
        let mut light = Light::new();
        let pixels = painted(-7, &mut light);
        let back = BACK.map(|tone| light.number(tone, 1.0));
        for (wall, picture) in pixels.chunks(WALL).enumerate() {
            let is_book = |x: usize, y: usize| !back.contains(&picture[x * HIGH + y]);
            for (shelf, x) in (0..SHELVES)
                .flat_map(|shelf| (0..WIDE).map(move |x| (shelf, x)))
                .filter(|(_, x)| !is_post(*x))
            {
                let bottom = (SHELVES - shelf) * TALL;
                let aim = book_at(
                    -7,
                    wall,
                    (x as f64 + 0.5) / 80.0,
                    (bottom as f64 + 8.0) / 96.0,
                )
                .unwrap();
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
    fn plain_wood_below_the_shelves_has_no_book() {
        assert!((0..WIDE).all(|x| book_at(0, 0, x as f64 / 80.0, 0.9 / 6.0).is_none()));
        assert!((0..WIDE).all(|x| book_at(0, 0, x as f64 / 80.0, 1.1 / 6.0).is_some()));
    }

    #[test]
    fn books_count_from_left_to_right() {
        let books: Vec<_> = (0..WIDE)
            .filter_map(|x| book_at(3, 2, x as f64 / 80.0, 0.5))
            .map(|aim| aim.address.book)
            .collect();
        assert!(books.is_sorted());
        assert_eq!(books.iter().collect::<HashSet<_>>().len(), BOOKS);
    }

    #[test]
    fn edges_of_the_wall_belong_to_the_nearest_book() {
        let corners = [(0.0, 0.2), (1.0, 0.2), (0.0, 1.0), (1.0, 1.0)]
            .map(|(u, v)| book_at(0, 0, u, v).unwrap().address);
        assert_eq!(
            corners.map(|at| (at.shelf, at.book)),
            [(4, 0), (4, 34), (0, 0), (0, 34)]
        );
        // the two posts in the middle are next to the last book of one bookcase and the first book of the other one
        let middle = [0.495, 0.505].map(|u| book_at(0, 0, u, 0.2).unwrap().address.book);
        assert_eq!(middle, [16, 17]);
    }
}
