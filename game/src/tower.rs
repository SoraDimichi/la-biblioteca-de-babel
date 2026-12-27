//! The shape of the tower: stairs wind up between six walls and a round shaft, like in a lighthouse.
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
/// Pieces of the curves along one step. More pieces make the shaft and the handrail rounder.
const PIECES: usize = 2;

/// From the middle of the tower to a wall, to the round edge of the shaft, and to the railing.
const WALL: f64 = 4.330_127_018_922_193;
const SHAFT: f64 = WALL - 1.8;
const RAILING: f64 = SHAFT + 0.06;
const RAIL_HEIGHT: f64 = 1.05;
const SLAB: f64 = 0.06;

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
    let stairs = (0..LAP_STEPS).flat_map(|n| [step(n), railing(n)].concat());
    cases.chain(stairs).collect()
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
                hexagon(WALL, turn, (n + row) as f64),
                [u, row as f64 / ROWS as f64],
            )
        }))
    };
    (0..ROWS).flat_map(piece).collect()
}

/// A step is a wedge between a wall and the round shaft. Its underside is a part of one smooth slope.
fn step(n: usize) -> Vec<Vertex> {
    let turn = |piece: usize| (n * PIECES + piece) as f64 / (LAP_STEPS * PIECES) as f64;
    let [low, top] = [n, n + 1].map(|n| n as f64 * RISE);
    // lines from the shaft to the wall
    let line =
        |piece: usize, z: f64| [circle(SHAFT, turn(piece), z), hexagon(WALL, turn(piece), z)];
    let front = line(0, top);
    let under = |piece: usize| line(piece, slope(turn(piece)) - SLAB);
    let tread = |piece: usize| {
        let line = line(piece, top);
        [0, 1].map(|end| vertex(STEP, line[end], [0.0, distance(line[end], front[end])]))
    };
    let piece = |piece: usize| {
        let [[a, b], [c, d]] = [tread(piece), tread(piece + 1)];
        let side = [piece, piece + 1];
        [
            quad([a, b, d, c]),
            face(UNDERSIDE, under(piece), under(piece + 1)),
            face(
                FRONT,
                side.map(|piece| under(piece)[0]),
                side.map(|piece| line(piece, top)[0]),
            ),
        ]
        .concat()
    };
    [
        face(FRONT, line(0, low), front).to_vec(),
        (0..PIECES).flat_map(piece).collect(),
    ]
    .concat()
}

/// One bar on every step, and the part of the handrail above the step.
fn railing(n: usize) -> Vec<Vertex> {
    let turn = |piece: f64| (n as f64 + piece / PIECES as f64) / LAP_STEPS as f64;
    let top = |turn: f64| slope(turn) + RISE / 2.0 + RAIL_HEIGHT;
    let handrail = |turn: f64| {
        let corners = [(-0.045, -0.06), (0.045, -0.06), (0.045, 0.0), (-0.045, 0.0)];
        corners.map(|(side, up)| circle(RAILING + side, turn, top(turn) + up))
    };
    let middle = turn(PIECES as f64 / 2.0);
    let bar = |z: f64| {
        let corners = [
            (-0.013, -0.013),
            (0.013, -0.013),
            (0.013, 0.013),
            (-0.013, 0.013),
        ];
        corners.map(|(side, along)| circle(RAILING + side, middle + along / RAILING / TAU, z))
    };
    let pieces = (0..PIECES).flat_map(|n| {
        tube(
            RAIL,
            handrail(turn(n as f64)),
            handrail(turn(n as f64 + 1.0)),
        )
    });
    // both ends of the bar are hidden: in the step and in the handrail
    pieces
        .chain(tube(
            BAR,
            bar((n + 1) as f64 * RISE - 0.02),
            bar(top(middle) - 0.03),
        ))
        .collect()
}

/// The even slope of the stairs. It touches the back of every step.
fn slope(turn: f64) -> f64 {
    turn * LAP_HEIGHT
}

/// The four sides between two squares.
fn tube(surface: usize, a: [[f64; 3]; 4], b: [[f64; 3]; 4]) -> Vec<Vertex> {
    [(0, 1), (1, 2), (2, 3), (3, 0)]
        .map(|(n, next)| face(surface, [a[n], a[next]], [b[n], b[next]]))
        .concat()
}

/// The face between two lines.
fn face(surface: usize, [a, b]: [[f64; 3]; 2], [c, d]: [[f64; 3]; 2]) -> [Vertex; 6] {
    quad([a, b, d, c].map(|corner| vertex(surface, corner, [0.0; 2])))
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

fn distance(a: [f64; 3], b: [f64; 3]) -> f64 {
    dot(minus(a, b), minus(a, b)).sqrt()
}

/// A point of a circle. `turn` is a share of a lap.
fn circle(radius: f64, turn: f64, z: f64) -> [f64; 3] {
    let (sin, cos) = (turn.fract() * TAU).sin_cos();
    [cos * radius, sin * radius, z]
}

/// A point of a hexagon. `side` is the distance from the middle to its sides.
fn hexagon(side: f64, turn: f64, z: f64) -> [f64; 3] {
    let from_side = (turn.fract() * TAU).rem_euclid(FRAC_PI_3) - FRAC_PI_6;
    circle(side / from_side.cos(), turn, z)
}

/// The direction from the middle to a wall.
fn outward(wall: usize) -> [f64; 2] {
    let (sin, cos) = ((wall as f64 + 0.5) * FRAC_PI_3).sin_cos();
    [cos, sin]
}

/// The height of the stairs at a place. Steps count as a slope.
pub fn climb([x, y]: [f64; 2]) -> f64 {
    slope(y.atan2(x).rem_euclid(TAU) / TAU) + RISE / 2.0
}

/// The nearest place on the stairs, away from the walls and from the railing.
pub fn keep_inside(place: [f64; 2]) -> [f64; 2] {
    let [x, y] = (0..WALLS).map(outward).fold(place, |[x, y], [ox, oy]| {
        let too_far = (x * ox + y * oy - (WALL - 0.4)).max(0.0);
        [x - ox * too_far, y - oy * too_far]
    });
    let (sin, cos) = y.atan2(x).sin_cos();
    let radius = x.hypot(y).max(SHAFT + 0.34);
    [cos * radius, sin * radius]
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
    let start = [eye[0], eye[1], eye[2] - f64::from(floor) * FLOOR_HEIGHT];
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

    /// Distance from the middle, and height above the slope that climbs evenly from 0.
    fn round_place([x, y, z]: [f32; 3]) -> (f64, f64) {
        let [x, y, z] = [x, y, z].map(f64::from);
        let turn = (y.atan2(x) / TAU).rem_euclid(1.0);
        let half = LAP_HEIGHT / 2.0;
        (
            x.hypot(y),
            (z - turn * LAP_HEIGHT + half).rem_euclid(LAP_HEIGHT) - half,
        )
    }

    #[test]
    fn the_shaft_is_round() {
        // steps end either at a wall or at the shaft
        for corner in mesh()
            .iter()
            .filter(|corner| (STEP as f32..RAIL as f32).contains(&corner.surface))
        {
            let (radius, _) = round_place(corner.place);
            assert!(
                radius > WALL - 1e-5 || (radius - SHAFT).abs() < 1e-5,
                "{radius}"
            );
        }
    }

    #[test]
    fn handrail_is_one_even_curve() {
        let mesh = mesh();
        let rail: Vec<_> = mesh
            .iter()
            .filter(|corner| corner.surface == RAIL as f32)
            .collect();
        assert!(rail.len() > 1000);
        for corner in rail {
            let (radius, height) = round_place(corner.place);
            assert!((radius - SHAFT).abs() < 0.12, "{radius}");
            assert!((height - RISE / 2.0 - RAIL_HEIGHT).abs() < 0.07, "{height}");
        }
    }

    #[test]
    fn underside_is_smooth() {
        for corner in mesh()
            .iter()
            .filter(|corner| corner.surface == UNDERSIDE as f32)
        {
            let (_, height) = round_place(corner.place);
            assert!((height + SLAB).abs() < 1e-5, "{height}");
        }
    }

    #[test]
    fn nobody_leaves_the_stairs() {
        let mut random = SeededRandom::new(1);
        let places = (0..10_000).map(|_| [(); 2].map(|_| random.share() * 20.0 - 10.0));
        for [x, y] in places.chain([[0.0, 0.0]]).map(keep_inside) {
            let to_the_wall = (0..6)
                .map(outward)
                .map(|[ox, oy]| x * ox + y * oy)
                .fold(f64::MIN, f64::max);
            assert!(
                x.hypot(y) > SHAFT + 0.3 && to_the_wall < WALL - 0.3,
                "{x} {y}"
            );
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
