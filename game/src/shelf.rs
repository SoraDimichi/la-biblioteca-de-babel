//! The book randomizer: what the books of a shelf look like, and which book is where on a wall.

use crate::address::Address;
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
pub const WALL_BYTES: usize = WIDE * HIGH * 4;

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

/// Paints the six walls of one floor: red, green, blue and alpha of every pixel, lowest row first.
pub fn paint_floor(floor: i32, pixels: &mut [u8]) {
    let (rows, _) = pixels.as_chunks_mut::<{ WALL_BYTES / ROWS }>();
    for (place, row) in rows.iter_mut().enumerate() {
        let shelf = SHELVES - place % ROWS;
        let mut random = SeededRandom::new(
            Address {
                floor,
                wall: place / ROWS,
                shelf,
                book: 0,
            }
            .seed(),
        );
        if shelf == SHELVES {
            // long planks behind the stairs
            paint_wood(&mut random, row, 24, |x, y| {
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
        paint_wood(&mut random, row, 6, |x, y| match y {
            1 => Some(0.62),
            2 => Some(1.0),
            _ => is_post(x).then_some(1.0),
        });
        for spine in &spines {
            paint_book(spine, row);
        }
    }
}

/// The first and the last column of a bookcase.
fn is_post(x: usize) -> bool {
    x.is_multiple_of(CASE) || (x + 1).is_multiple_of(CASE)
}

/// One tone of wood runs over a few pixels, up to `grain`. `light` gives the light of the wood at a pixel. Without wood
/// there is the dark back of the bookcase.
fn paint_wood(
    random: &mut SeededRandom,
    row: &mut [u8],
    grain: usize,
    light: impl Fn(usize, usize) -> Option<f64>,
) {
    for y in 0..TALL {
        let (mut tone, mut end) = (WOOD[0], 0);
        for x in 0..WIDE {
            if x == end {
                (tone, end) = (random.one(&WOOD), x + random.int(grain / 3, grain));
            }
            let (color, light) =
                light(x, y).map_or_else(|| (random.one(&BACK), 1.0), |light| (tone, light));
            put(row, x, y, color, light);
        }
    }
}

fn paint_book(spine: &Spine, row: &mut [u8]) {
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
            put(row, x, FOOT + y, color, spine.shade * side * foot);
        }
    }
}

fn put(row: &mut [u8], x: usize, y: usize, color: Color, light: f64) {
    let at = (y * WIDE + x) * 4;
    let [red, green, blue] = color.map(|part| (f64::from(part) * light) as u8);
    row[at..at + 4].copy_from_slice(&[red, green, blue, 255]);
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
    let book = spines
        .iter()
        .position(|spine| u * (WIDE as f64) < spine.to as f64)
        .unwrap_or(BOOKS - 1);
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

    fn painted(floor: i32) -> Vec<u8> {
        let mut pixels = vec![0; WALLS * WALL_BYTES];
        paint_floor(floor, &mut pixels);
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
        assert!(painted(12) == painted(12));
    }

    #[test]
    fn every_shelf_looks_different() {
        let floors = [-1, 0, 1].map(painted).concat();
        let rows: HashSet<_> = floors.chunks(WALL_BYTES / ROWS).collect();
        assert_eq!(rows.len(), 3 * WALLS * ROWS);
    }

    #[test]
    fn aim_finds_the_book_that_is_painted_there() {
        for (wall, picture) in painted(-7).chunks(WALL_BYTES).enumerate() {
            let is_book = |x, y| {
                !BACK
                    .iter()
                    .any(|tone| picture[(y * WIDE + x) * 4..].starts_with(tone))
            };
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
    }
}
