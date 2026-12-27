//! The shape of the tower: stairs climb along six walls around a shaft, without a flat part.
//!
//! Every wall has bookcases side by side. In front of one bookcase the stairs climb exactly one shelf. So the boards of
//! all bookcases are at the same heights around the tower, and the stairs never cover a book.

use std::f64::consts::{FRAC_PI_3, FRAC_PI_6, TAU};

use crate::shelf::{CASES, ROWS, WALLS};

/// A shelf is 1 high. A floor is five shelves with books, and one with plain wood behind the stairs.
pub const FLOOR_HEIGHT: f64 = ROWS as f64;
/// Two stairs wind around the same shaft, one above the other. That makes them steep: a lap goes up two floors.
pub const LAP_FLOORS: usize = WALLS * CASES / ROWS;
pub const LAP_HEIGHT: f64 = (WALLS * CASES) as f64;

/// Steps in front of one bookcase.
const STEPS: usize = 5;
const LAP_STEPS: usize = WALLS * CASES * STEPS;
const RISE: f64 = LAP_HEIGHT / LAP_STEPS as f64;

/// From the middle of the tower to a wall, and to the edge of the shaft.
const WALL: f64 = 4.330_127_018_922_193;
const SHAFT: f64 = WALL - 1.8;
const SLAB: f64 = 0.06;
const RAIL_HEIGHT: f64 = 1.05;

/// Eyes read no books that are further away. All of these books are at most 4 floors up or down.
const SIGHT: f64 = 12.0;
const SIGHT_FLOORS: i32 = 4;

/// Surfaces below 6 are walls with books.
pub const STEP: usize = 6;
pub const UNDERSIDE: usize = 7;
pub const FRONT: usize = 8;
pub const RAIL: usize = 9;
const BAR: usize = 10;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vertex {
    place: [f32; 3],
    /// On a wall: shares of its width and height. On a step: 0 and the distance from the front edge.
    spot: [f32; 2],
    surface: f32,
}

/// A point on a wall with books. `floor` counts from the current floor.
#[derive(Debug)]
pub struct Spot {
    pub floor: i32,
    pub wall: usize,
    pub u: f64,
    pub v: f64,
}

struct Hit {
    distance: f64,
    floor: i32,
    surface: usize,
    spot: [f64; 2],
}

/// The stairs of one lap, and the walls from these stairs up to the next ones.
pub fn mesh() -> Vec<Vertex> {
    let cases = (0..WALLS * CASES).flat_map(bookcase);
    let stairs = (0..LAP_STEPS).flat_map(step);
    cases
        .chain(stairs)
        .chain((0..WALLS).flat_map(railing))
        .collect()
}

/// A bookcase has one piece for every shelf. So it shares all corners with its neighbours, and no open pixel is between them.
fn bookcase(n: usize) -> Vec<Vertex> {
    let [left, right] = [n, n + 1].map(|n| n as f64 / (WALLS * CASES) as f64);
    let [from, to] = [n % CASES, n % CASES + 1].map(|n| n as f64 / CASES as f64);
    let piece = |row: usize| {
        let corners = [
            (left, from, row),
            (right, to, row),
            (right, to, row + 1),
            (left, from, row + 1),
        ];
        quad(corners.map(|(turn, u, row)| {
            vertex(
                n / CASES,
                ring(WALL, turn, (n + row) as f64),
                [u, row as f64 / ROWS as f64],
            )
        }))
    };
    (0..ROWS).flat_map(piece).collect()
}

fn step(n: usize) -> Vec<Vertex> {
    let [start, end] = [n, n + 1].map(|n| n as f64 / LAP_STEPS as f64);
    // the same numbers as in the steps before and after, so that no open pixels are between them
    let [before, low, top] = [-1.0, 0.0, 1.0].map(|by| (n as f64 + by) * RISE);
    let depth = |side| distance(ring(side, start, top), ring(side, end, top));
    let tread = [
        (SHAFT, start, 0.0),
        (WALL, start, 0.0),
        (WALL, end, depth(WALL)),
        (SHAFT, end, depth(SHAFT)),
    ];
    let edge = |z: f64| [ring(SHAFT, start, z), ring(WALL, start, z)];
    let side = |z: f64| [ring(SHAFT, start, z), ring(SHAFT, end, z)];
    let face = |surface, [a, b]: [[f64; 3]; 2], [c, d]: [[f64; 3]; 2]| plain(surface, [a, b, d, c]);
    [
        quad(tread.map(|(side, turn, depth)| vertex(STEP, ring(side, turn, top), [0.0, depth]))),
        plain(
            UNDERSIDE,
            tread.map(|(side, turn, _)| ring(side, turn, low - SLAB)),
        ),
        face(FRONT, edge(low), edge(top)),
        face(UNDERSIDE, edge(before - SLAB), edge(low - SLAB)),
        face(FRONT, side(low - SLAB), side(top)),
    ]
    .concat()
}

/// The part of the railing in front of one wall, with a post at its end.
fn railing(wall: usize) -> Vec<Vertex> {
    let side = SHAFT + 0.06;
    let corner = |corner: usize| {
        let turn = corner as f64 / WALLS as f64;
        ring(side, turn, turn * LAP_HEIGHT + RISE / 2.0 + RAIL_HEIGHT)
    };
    let [left, right] = [corner(wall), corner(wall + 1)];
    let steps = CASES * STEPS;
    let bars = (0..steps).flat_map(|n| {
        let step = wall * steps + n;
        let place = ring(
            side,
            (step as f64 + 0.5) / LAP_STEPS as f64,
            (step + 1) as f64 * RISE - 0.02,
        );
        let share = distance([left[0], left[1], 0.0], [place[0], place[1], 0.0])
            / distance([left[0], left[1], 0.0], [right[0], right[1], 0.0]);
        post(
            BAR,
            place,
            0.013,
            left[2] + (right[2] - left[2]) * share - 0.03,
        )
    });
    let rail = beam(RAIL, up(left, -0.06), up(right, -0.06), 0.045, 0.06);
    let end = post(
        RAIL,
        up(right, -RAIL_HEIGHT - RISE * 2.0),
        0.065,
        right[2] + 0.08,
    );
    rail.into_iter().chain(bars).chain(end).collect()
}

/// A square post from a place up to `top`.
fn post(surface: usize, [x, y, low]: [f64; 3], half: f64, top: f64) -> Vec<Vertex> {
    let [dx, dy] = [y, -x].map(|part| part / x.hypot(y) * half);
    beam(
        surface,
        [x - dx, y - dy, low],
        [x + dx, y + dy, low],
        half,
        top - low,
    )
}

/// A beam between two points: `half` to both sides of the line, and up from it by `tall`.
fn beam(surface: usize, from: [f64; 3], to: [f64; 3], half: f64, tall: f64) -> Vec<Vertex> {
    let [dx, dy] = [to[0] - from[0], to[1] - from[1]];
    let [dx, dy] = [dx, dy].map(|part| part / dx.hypot(dy) * half);
    let base = [(from, 1.0), (to, 1.0), (to, -1.0), (from, -1.0)]
        .map(|([x, y, z], sign): ([f64; 3], f64)| [x - dy * sign, y + dx * sign, z]);
    let sides = [0, 1, 2, 3].map(|n| upright(surface, base[n], base[(n + 1) % 4], tall));
    let ends = [0.0, tall].map(|by| plain(surface, base.map(|corner| up(corner, by))));
    [sides.concat(), ends.concat()].concat()
}

fn upright(surface: usize, from: [f64; 3], to: [f64; 3], tall: f64) -> [Vertex; 6] {
    plain(surface, [from, to, up(to, tall), up(from, tall)])
}

fn plain(surface: usize, corners: [[f64; 3]; 4]) -> [Vertex; 6] {
    quad(corners.map(|corner| vertex(surface, corner, [0.0; 2])))
}

fn quad([a, b, c, d]: [Vertex; 4]) -> [Vertex; 6] {
    [a, b, c, a, c, d]
}

fn vertex(surface: usize, place: [f64; 3], spot: [f64; 2]) -> Vertex {
    Vertex {
        place: place.map(|part| part as f32),
        spot: spot.map(|part| part as f32),
        surface: surface as f32,
    }
}

fn up([x, y, z]: [f64; 3], by: f64) -> [f64; 3] {
    [x, y, z + by]
}

fn distance(a: [f64; 3], b: [f64; 3]) -> f64 {
    dot(minus(a, b), minus(a, b)).sqrt()
}

/// A point of a hexagon. `side` is the distance from the middle to its sides, and `turn` is a share of a lap.
fn ring(side: f64, turn: f64, z: f64) -> [f64; 3] {
    let angle = turn.fract() * TAU;
    let (sin, cos) = angle.sin_cos();
    let reach = side / (angle.rem_euclid(FRAC_PI_3) - FRAC_PI_6).cos();
    [cos * reach, sin * reach, z]
}

/// The direction from the middle to a wall.
fn outward(wall: usize) -> [f64; 2] {
    let (sin, cos) = ((wall as f64 + 0.5) * FRAC_PI_3).sin_cos();
    [cos, sin]
}

/// The height of the stairs at a place. Steps count as a slope.
pub fn climb([x, y]: [f64; 2]) -> f64 {
    y.atan2(x).rem_euclid(TAU) / TAU * LAP_HEIGHT + RISE / 2.0
}

/// The nearest place on the stairs, away from the walls and from the railing.
pub fn keep_inside(place: [f64; 2]) -> [f64; 2] {
    let walls = [0, 1, 2, 3, 4, 5].map(outward);
    let out = |[x, y]: [f64; 2], [ox, oy]: [f64; 2]| x * ox + y * oy;
    let push = |[x, y]: [f64; 2], [ox, oy]: [f64; 2], by: f64| [x + ox * by, y + oy * by];
    let place = walls.iter().fold(place, |at, wall| {
        push(at, *wall, (WALL - 0.4 - out(at, *wall)).min(0.0))
    });
    let nearest = walls
        .into_iter()
        .max_by(|a, b| out(place, *a).total_cmp(&out(place, *b)))
        .unwrap_or(walls[0]);
    push(
        place,
        nearest,
        (SHAFT + 0.34 - out(place, nearest)).max(0.0),
    )
}

/// The point on a wall that the eyes point at. Steps hide books, the thin railing does not.
pub fn look(mesh: &[Vertex], eye: [f64; 3], forward: [f64; 3]) -> Option<Spot> {
    let hit =
        first_hit(mesh, eye, forward).filter(|hit| hit.surface < STEP && hit.distance < SIGHT)?;
    let [u, v] = hit.spot;
    Some(Spot {
        floor: hit.floor,
        wall: hit.surface,
        u,
        v,
    })
}

fn first_hit(mesh: &[Vertex], eye: [f64; 3], forward: [f64; 3]) -> Option<Hit> {
    let (triangles, _) = mesh.as_chunks::<3>();
    triangles
        .iter()
        .filter(|corners| corners[0].surface < RAIL as f32)
        .flat_map(|corners| {
            (-SIGHT_FLOORS..=SIGHT_FLOORS)
                .filter_map(move |floor| hit(corners, floor, eye, forward))
        })
        .min_by(|a, b| a.distance.total_cmp(&b.distance))
}

/// Where a ray meets a triangle (Möller and Trumbore).
fn hit(corners: &[Vertex; 3], floor: i32, eye: [f64; 3], forward: [f64; 3]) -> Option<Hit> {
    let [a, b, c] = corners.map(|corner| corner.place.map(f64::from));
    let start = up(eye, -f64::from(floor) * FLOOR_HEIGHT);
    let (ab, ac, from_a) = (minus(b, a), minus(c, a), minus(start, a));
    let across = cross(forward, ac);
    let size = dot(ab, across);
    let along = cross(from_a, ab);
    let [to_b, to_c, distance] =
        [dot(from_a, across), dot(forward, along), dot(ac, along)].map(|part| part / size);
    let is_hit =
        size.abs() > 1e-9 && to_b >= 0.0 && to_c >= 0.0 && to_b + to_c <= 1.0 && distance > 0.0;
    let spot = [0, 1].map(|n| {
        let [a, b, c] = corners.map(|corner| f64::from(corner.spot[n]));
        a + (b - a) * to_b + (c - a) * to_c
    });
    is_hit.then_some(Hit {
        distance,
        floor,
        surface: corners[0].surface as usize,
        spot,
    })
}

fn minus(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::random::SeededRandom;

    /// A place on the stairs. `turn` is a share of a lap.
    fn around(turn: f64, radius: f64) -> [f64; 2] {
        let (sin, cos) = (turn * TAU).sin_cos();
        [cos * radius, sin * radius]
    }

    /// The middle of a step: its place, and the direction from there to the wall.
    fn middle_of_step(n: usize) -> ([f64; 2], [f64; 2]) {
        let turn = (n as f64 + 0.5) / LAP_STEPS as f64;
        (around(turn, 3.4), around(turn, 1.0))
    }

    #[test]
    fn stairs_climb_all_the_time() {
        let heights: Vec<_> = (0..720)
            .map(|n| climb(around((f64::from(n) + 0.5) / 720.0, 3.4)))
            .collect();
        let rise = LAP_HEIGHT / 720.0;
        assert!(
            heights
                .windows(2)
                .all(|pair| (pair[1] - pair[0] - rise).abs() < 1e-6)
        );
    }

    #[test]
    fn feet_are_on_the_steps() {
        let mesh = mesh();
        for (n, radius) in
            (0..LAP_STEPS * 2).flat_map(|n| [2.8, 3.4, 4.4].map(|radius| (n, radius)))
        {
            let place = keep_inside(around((n as f64 + 0.5) / (LAP_STEPS * 2) as f64, radius));
            let feet = climb(place);
            let below =
                first_hit(&mesh, [place[0], place[1], feet + 1.0], [0.0, 0.0, -1.0]).unwrap();
            assert_eq!(below.surface, STEP);
            assert!(
                (below.distance - 1.0).abs() < RISE * 0.6,
                "{n}, {}",
                below.distance
            );
        }
    }

    #[test]
    fn boards_of_all_walls_are_at_the_same_heights() {
        let mesh = mesh();
        let walls: Vec<_> = mesh
            .iter()
            .filter(|corner| corner.surface < STEP as f32)
            .collect();
        assert_eq!(walls.len(), WALLS * CASES * ROWS * 6);
        assert!(walls.iter().all(|corner| corner.place[2].fract() == 0.0));
    }

    /// A corner in the middle of another edge leaves open pixels between two bookcases.
    #[test]
    fn bookcases_share_all_corners_with_their_neighbours() {
        let mesh = mesh();
        let (triangles, _) = mesh.as_chunks::<3>();
        let upright_edges = |floor: i32| {
            let walls = triangles
                .iter()
                .filter(|corners| corners[0].surface < STEP as f32);
            let edges = walls.flat_map(|[a, b, c]| {
                [[a, b], [b, c], [c, a]].map(|edge| edge.map(|corner| corner.place))
            });
            let upright = edges.filter(|[a, b]| a[..2] == b[..2]);
            let up = floor as f32 * FLOOR_HEIGHT as f32;
            upright
                .map(move |[a, b]| {
                    format!(
                        "{:?} {} {}",
                        &a[..2],
                        a[2].min(b[2]) + up,
                        a[2].max(b[2]) + up
                    )
                })
                .collect::<Vec<_>>()
        };
        let all: Vec<_> = (-2..=2).flat_map(upright_edges).collect();
        for edge in upright_edges(0) {
            assert_eq!(
                all.iter().filter(|other| **other == edge).count(),
                2,
                "{edge}"
            );
        }
    }

    #[test]
    fn stairs_cover_no_books_and_the_first_shelf_starts_where_the_steps_end() {
        let mesh = mesh();
        for n in 0..LAP_STEPS {
            let ([x, y], [ox, oy]) = middle_of_step(n);
            let shelf_beside = |height: f64| {
                let spot = look(&mesh, [x, y, height], [ox, oy, 0.0]).unwrap();
                (spot.floor, (spot.v * FLOOR_HEIGHT) as usize)
            };
            let top = (n + 1) as f64 * RISE;
            let is_last = n % STEPS == STEPS - 1;
            // shelf 0 here is the plain wood, shelf 1 is the lowest one with books
            assert_eq!(
                shelf_beside(top + 0.01),
                (0, usize::from(is_last)),
                "above step {n}"
            );
            assert_eq!(
                shelf_beside(top + 1.01),
                (0, 1 + usize::from(is_last)),
                "one shelf above step {n}"
            );
        }
    }

    #[test]
    fn five_shelves_are_between_two_turns_of_the_stairs() {
        let mesh = mesh();
        for n in 0..LAP_STEPS {
            let ([x, y], _) = middle_of_step(n);
            let above =
                first_hit(&mesh, [x, y, (n + 1) as f64 * RISE + 0.5], [0.0, 0.0, 1.0]).unwrap();
            assert_eq!((above.surface, above.floor), (UNDERSIDE, 1));
            assert!(above.distance > 5.0, "{n}, {}", above.distance);
        }
    }

    #[test]
    fn nobody_leaves_the_stairs() {
        let mut random = SeededRandom::new(1);
        let places = (0..10_000).map(|_| [(); 2].map(|_| random.share() * 20.0 - 10.0));
        for [x, y] in places.chain([[0.0, 0.0]]).map(keep_inside) {
            let out = (0..6)
                .map(outward)
                .map(|[ox, oy]| x * ox + y * oy)
                .fold(f64::MIN, f64::max);
            assert!(out > SHAFT + 0.3 && out < WALL - 0.3, "{x} {y}");
        }
    }

    #[test]
    fn eyes_turn_right_and_see_further_right() {
        let mesh = mesh();
        let ([x, y], [ox, oy]) = middle_of_step(22);
        let look_right = |right: f64| {
            let length = (1.0 + right * right).sqrt();
            let forward = [(ox - oy * right) / length, (oy + ox * right) / length, 0.0];
            look(&mesh, [x, y, 23.0 * RISE + 2.0], forward).unwrap()
        };
        assert_eq!((look_right(0.0).floor, look_right(0.0).wall), (0, 2));
        assert!(look_right(0.3).u > look_right(0.0).u + 0.02);
    }

    #[test]
    fn steps_hide_the_books_behind_them() {
        let mesh = mesh();
        let ([x, y], [ox, oy]) = middle_of_step(7);
        let look_up = |up: f64| look(&mesh, [x, y, 8.0 * RISE + 2.0], [ox * 0.3, oy * 0.3, up]);
        assert!(look_up(-0.9).is_none());
        assert!(look_up(0.9).is_some());
    }

    #[test]
    fn far_books_are_out_of_reach() {
        let mesh = mesh();
        let [ox, oy] = outward(0);
        let across = |inward: f64, down: f64| {
            look(
                &mesh,
                [ox * 2.87, oy * 2.87, 3.0],
                [-ox * inward, -oy * inward, -down],
            )
        };
        assert_eq!(across(1.0, 0.0).map(|spot| spot.wall), Some(3));
        assert!(across(0.55, 0.835).is_none());
    }
}
