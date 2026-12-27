//! The shape of the tower: six platforms around a shaft, with stairs in the corners. One lap goes up one floor.

use std::f64::consts::{FRAC_PI_3, FRAC_PI_6, TAU};

pub const FLOOR_HEIGHT: f64 = 5.0;
/// Floors to draw: the current one, and the same number above and below.
pub const FLOORS: i32 = 21;

const SQRT_3: f64 = 1.732_050_807_568_877_2;
/// From the middle to a corner, to a wall, to the edge of the shaft, and to a corner of the shaft.
const RADIUS: f64 = 5.0;
const WALL: f64 = RADIUS * SQRT_3 / 2.0;
const SHAFT: f64 = WALL - WALKWAY;
const RIM: f64 = SHAFT * 2.0 / SQRT_3;

const WALKWAY: f64 = 1.8;
const SLAB: f64 = 0.06;
/// Stairs turn around a corner of the shaft in 4 steps. Their two ends take this share of the walls beside them.
const STEPS: usize = 4;
const STAIRS: f64 = WALKWAY / SQRT_3 / RADIUS;
const RISE: f64 = FLOOR_HEIGHT / 6.0 / (STEPS + 1) as f64;

const RAIL_HEIGHT: f64 = 1.05;
const BARS: usize = 9;

/// Eyes read no books that are further away. All of these books are at most 3 floors up or down.
const SIGHT: f64 = 12.0;
const SIGHT_FLOORS: i32 = 3;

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

/// The triangles of one floor.
pub fn mesh() -> Vec<Vertex> {
    (0..6)
        .flat_map(|wall| [platform(wall), stairs(wall), railing(wall)].concat())
        .collect()
}

fn platform(wall: usize) -> Vec<Vertex> {
    let z = wall as f64 / 6.0 * FLOOR_HEIGHT;
    let [near_left, near_right] = [0.0, 1.0].map(|u| along(RIM, wall, u));
    let [far_left, far_right] = [STAIRS, 1.0 - STAIRS].map(|u| along(RADIUS, wall, u));
    let books = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
    let top = [
        (near_left, 0.0),
        (near_right, RIM),
        (far_right, RIM),
        (far_left, 0.0),
    ];
    [
        quad(
            books.map(|[u, v]| vertex(wall, along(RADIUS, wall, u), z + v * FLOOR_HEIGHT, [u, v])),
        ),
        quad(top.map(|(place, depth)| vertex(STEP, place, z, [0.0, depth]))),
        flat(
            UNDERSIDE,
            [near_left, near_right, far_right, far_left],
            z - SLAB,
        ),
        upright(FRONT, near_left, near_right, z - SLAB, z),
    ]
    .concat()
}

/// From the platform of a wall up to the next one.
fn stairs(wall: usize) -> Vec<Vertex> {
    let z = wall as f64 / 6.0 * FLOOR_HEIGHT;
    let center = along(RIM, wall, 1.0);
    let step = |n: usize| {
        let [start, end] = [n, n + 1].map(|n| stair_line(wall, n.min(STEPS)));
        let top = z + (n + 1) as f64 * RISE;
        let mut parts = upright(FRONT, center, start, top - RISE, top).to_vec();
        if n > 0 {
            let slab = if n == STEPS { 0.0 } else { SLAB };
            parts.extend(upright(
                UNDERSIDE,
                center,
                start,
                top - RISE * 2.0 - SLAB,
                top - RISE - slab,
            ));
        }
        if n < STEPS {
            let depth =
                (end[0] - center[0]).hypot(end[1] - center[1]) * (FRAC_PI_3 / STEPS as f64).sin();
            parts.extend(
                [(center, 0.0), (start, 0.0), (end, depth)]
                    .map(|(at, depth)| vertex(STEP, at, top, [0.0, depth])),
            );
            parts.extend(
                [center, start, end].map(|at| vertex(UNDERSIDE, at, top - RISE - SLAB, [0.0; 2])),
            );
        }
        parts
    };
    (0..=STEPS).flat_map(step).collect()
}

/// Where the front edge of a step meets the wall.
fn stair_line(wall: usize, step: usize) -> [f64; 2] {
    let turn = step as f64 / STEPS as f64 * FRAC_PI_3;
    if turn < FRAC_PI_6 + 1e-6 {
        return along(RADIUS, wall, 1.0 - STAIRS + WALKWAY * turn.tan() / RADIUS);
    }
    along(
        RADIUS,
        wall + 1,
        STAIRS - WALKWAY * (FRAC_PI_3 - turn).tan() / RADIUS,
    )
}

fn railing(wall: usize) -> Vec<Vertex> {
    let z = wall as f64 / 6.0 * FLOOR_HEIGHT;
    let line = RIM + 0.12 / SQRT_3;
    let [left, right] = [0.0, 1.0].map(|u| along(line, wall, u));
    let post = |surface, [x, y]: [f64; 2], half: f64, low, high| {
        let [dx, dy] = [y, -x].map(|part| part / x.hypot(y) * half);
        beam(surface, [x - dx, y - dy], [x + dx, y + dy], half, low, high)
    };
    let bars = (1..=BARS).flat_map(|n| {
        let place = along(line, wall, n as f64 / (BARS + 1) as f64);
        post(BAR, place, 0.013, z, z + RAIL_HEIGHT - 0.05)
    });
    let rail = beam(
        RAIL,
        left,
        right,
        0.045,
        z + RAIL_HEIGHT - 0.06,
        z + RAIL_HEIGHT,
    );
    let corner = post(
        RAIL,
        right,
        0.065,
        z - SLAB,
        z + FLOOR_HEIGHT / 6.0 + RAIL_HEIGHT + 0.05,
    );
    rail.into_iter().chain(bars).chain(corner).collect()
}

fn beam(
    surface: usize,
    from: [f64; 2],
    to: [f64; 2],
    half: f64,
    low: f64,
    high: f64,
) -> Vec<Vertex> {
    let length = (to[0] - from[0]).hypot(to[1] - from[1]);
    let side = [
        (from[1] - to[1]) / length * half,
        (to[0] - from[0]) / length * half,
    ];
    let [a, b, c, d] = [(from, 1.0), (to, 1.0), (to, -1.0), (from, -1.0)]
        .map(|(at, sign): ([f64; 2], f64)| [at[0] + side[0] * sign, at[1] + side[1] * sign]);
    let sides =
        [(a, b), (b, c), (c, d), (d, a)].map(|(from, to)| upright(surface, from, to, low, high));
    let ends = [low, high].map(|z| flat(surface, [a, b, c, d], z));
    [sides.concat(), ends.concat()].concat()
}

fn upright(surface: usize, from: [f64; 2], to: [f64; 2], low: f64, high: f64) -> [Vertex; 6] {
    quad(
        [(from, low), (to, low), (to, high), (from, high)]
            .map(|(at, z)| vertex(surface, at, z, [0.0; 2])),
    )
}

fn flat(surface: usize, corners: [[f64; 2]; 4], z: f64) -> [Vertex; 6] {
    quad(corners.map(|at| vertex(surface, at, z, [0.0; 2])))
}

fn quad([a, b, c, d]: [Vertex; 4]) -> [Vertex; 6] {
    [a, b, c, a, c, d]
}

fn vertex(surface: usize, [x, y]: [f64; 2], z: f64, spot: [f64; 2]) -> Vertex {
    Vertex {
        place: [x, y, z].map(|part| part as f32),
        spot: spot.map(|part| part as f32),
        surface: surface as f32,
    }
}

/// A point on side `wall` of a hexagon: `u` goes from its left corner to its right corner.
fn along(radius: f64, wall: usize, u: f64) -> [f64; 2] {
    let [left, right] =
        [wall % 6, (wall + 1) % 6].map(|corner| (corner as f64 * FRAC_PI_3).sin_cos());
    [
        left.1 * (1.0 - u) + right.1 * u,
        left.0 * (1.0 - u) + right.0 * u,
    ]
    .map(|part| part * radius)
}

/// The direction from the middle to a wall.
fn outward(wall: usize) -> [f64; 2] {
    let (sin, cos) = ((wall as f64 + 0.5) * FRAC_PI_3).sin_cos();
    [cos, sin]
}

/// How high the walkway is, in floors: 0 on the platform of wall 0, 1/6 on the next one. Stairs count as a slope.
pub fn climb([x, y]: [f64; 2]) -> f64 {
    let wall = ((y.atan2(x).rem_euclid(TAU) / FRAC_PI_3) as usize).min(5);
    let [ox, oy] = outward(wall);
    let from_shaft = (x * ox + y * oy - SHAFT).max(1e-6);
    let right = y * ox - x * oy;
    let past_platform = (right.abs() - RIM / 2.0).max(0.0);
    let stairs = past_platform.atan2(from_shaft) / FRAC_PI_3;
    (wall as f64 + stairs.min(0.5).copysign(right)) / 6.0
}

/// The nearest place on the walkway, away from the walls and from the railing.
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

/// The point on a wall that the eyes point at. Platforms and stairs hide books, the thin railing does not.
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

    fn around(angle: f64, radius: f64) -> [f64; 2] {
        let (sin, cos) = angle.sin_cos();
        [cos * radius, sin * radius]
    }

    /// A view from the walkway in front of a wall. `out` and `right` are parts of the direction, `up` too.
    fn look_from(
        wall: usize,
        distance: f64,
        height: f64,
        [out, right, up]: [f64; 3],
    ) -> Option<Spot> {
        let [x, y] = outward(wall);
        let length = (out * out + right * right + up * up).sqrt();
        let forward = [
            (x * out - y * right) / length,
            (y * out + x * right) / length,
            up / length,
        ];
        let base = wall as f64 / 6.0 * FLOOR_HEIGHT;
        look(
            &mesh(),
            [x * distance, y * distance, base + height],
            forward,
        )
    }

    #[test]
    fn one_lap_climbs_one_floor() {
        let lap: Vec<_> = (0..3600)
            .map(|n| climb(around(f64::from(n) / 3600.0 * TAU, 3.4)))
            .collect();
        assert!(lap.is_sorted());
        assert!((lap[3599] - lap[0] - 1.0).abs() < 0.01);
    }

    #[test]
    fn feet_are_on_the_steps() {
        let mesh = mesh();
        for (angle, ring) in
            (0..120).flat_map(|n| [2.8, 3.2, 3.6, 4.4].map(|ring| (f64::from(n) * 3.0 + 0.5, ring)))
        {
            let place = keep_inside(around(angle.to_radians(), ring));
            let feet = climb(place) * FLOOR_HEIGHT;
            let below =
                first_hit(&mesh, [place[0], place[1], feet + 1.0], [0.0, 0.0, -1.0]).unwrap();
            assert_eq!(below.surface, STEP);
            assert!(
                (below.distance - 1.0).abs() < 0.17,
                "{angle} degrees, {}",
                below.distance
            );
        }
    }

    #[test]
    fn nobody_leaves_the_walkway() {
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
    fn eyes_meet_the_books_in_front() {
        for wall in 0..6 {
            let spot = look_from(wall, 3.4, 2.0, [1.0, 0.0, 0.0]).unwrap();
            assert_eq!((spot.floor, spot.wall), (0, wall));
            assert!(
                (spot.u - 0.5).abs() < 1e-6 && (spot.v - 0.4).abs() < 1e-6,
                "{spot:?}"
            );
        }
    }

    #[test]
    fn eyes_turn_right_and_see_further_right() {
        let spot = look_from(4, 3.4, 2.0, [1.0, 0.5, 0.2]).unwrap();
        assert!(spot.u > 0.55 && spot.v > 0.41, "{spot:?}");
    }

    #[test]
    fn eyes_see_the_books_across_the_shaft() {
        let spot = look_from(0, 3.4, 2.0, [-1.0, 0.0, 0.0]).unwrap();
        assert_eq!((spot.floor, spot.wall), (-1, 3));
        assert!((spot.v - 0.9).abs() < 1e-6);
    }

    #[test]
    fn platforms_hide_the_books_behind_them() {
        assert!(look_from(1, 3.4, 2.0, [0.3, 0.0, -0.8]).is_none());
        assert!(look_from(1, 3.4, 2.0, [0.3, 0.0, 0.8]).is_some());
    }

    #[test]
    fn far_books_are_out_of_reach() {
        assert_eq!(
            look_from(0, 2.87, 3.0, [-0.65, 0.0, -0.76]).map(|spot| spot.floor),
            Some(-2)
        );
        assert!(look_from(0, 2.87, 3.0, [-0.59, 0.0, -0.807]).is_none());
    }
}
