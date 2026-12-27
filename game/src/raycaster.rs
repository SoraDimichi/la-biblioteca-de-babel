//! Follows one ray over the flat map of the tower, and tells a painter what the ray meets, from near to far.

use std::array;
use std::f32::consts::TAU;
use std::sync::LazyLock;

use crate::tower::{
    BOARD, CASE, CASES, FINE, LAP_HEIGHT, LAP_STEPS, RAILING, RISE, SHAFT, SIDE, WALL, WALLS,
    outward, slope,
};
use crate::wood;

/// The light is this far behind the eyes.
const LAMP: f32 = 0.3;
/// The top of the handrail above the middle of a step, and its size.
const RAIL_HEIGHT: f32 = 1.05;
const RAIL_TALL: f32 = 0.06;
const RAIL_HALF: f32 = 0.035;
/// Eyes that are so close to being above the edge of a step do not see its side. It is thinner than a pixel, and single rays along
/// the edge would paint scratches.
const ABOVE: f32 = 0.015;

/// Directions from the middle of the tower: to the walls, to the front edges of the steps, and to the balusters.
struct Map {
    walls: [[f32; 2]; WALLS],
    edges: [[f32; 2]; LAP_STEPS],
    balusters: [[f32; 2]; LAP_STEPS],
}

static MAP: LazyLock<Map> = LazyLock::new(|| {
    let around = |step: f32| {
        let (sin, cos) = (step / LAP_STEPS as f32 * TAU).sin_cos();
        [cos, sin]
    };
    Map {
        walls: array::from_fn(outward),
        edges: array::from_fn(|n| around(n as f32)),
        balusters: array::from_fn(|n| around(n as f32 + 0.5)),
    }
});

/// Distances on a ray are along the view: a distance of 1 is one meter forward.
#[derive(Clone, Copy)]
pub struct Ray {
    eye: [f32; 2],
    lamp: [f32; 2],
    /// The way for a distance of 1, and its length, squared.
    way: [f32; 2],
    size: f32,
}

impl Ray {
    /// The eyes look `forward`. The ray goes `right` meters to the right for every meter forward.
    pub fn new([x, y]: [f32; 2], [fx, fy]: [f32; 2], right: f32) -> Self {
        Self {
            eye: [x, y],
            lamp: [x - fx * LAMP, y - fy * LAMP],
            way: [fx - fy * right, fy + fx * right],
            size: 1.0 + right * right,
        }
    }

    fn point(&self, at: f32) -> [f32; 2] {
        [0, 1].map(|n| self.eye[n] + self.way[n] * at)
    }

    /// From the lamp to a place on the ray, over the map, squared.
    pub fn far(&self, at: f32) -> f32 {
        at * at * self.size + 2.0 * LAMP * at + LAMP * LAMP
    }

    /// What is `wide` to the right is less wide across a ray that goes to the side.
    pub fn across(&self, wide: f32) -> f32 {
        wide / self.size.sqrt()
    }
}

/// One end of a floor or a ceiling.
#[derive(Clone, Copy)]
pub struct End {
    pub at: f32,
    pub height: f32,
    /// The distance from the lamp to the plane: lean[0] + height above the lamp * lean[1].
    pub lean: [f32; 2],
    /// The place in the picture of the wood.
    pub spot: [f32; 2],
}

impl End {
    fn below(self, height: f32) -> Self {
        Self {
            height: self.height - height,
            ..self
        }
    }
}

/// The end of a ray, at a pixel column of a wall.
pub struct WallPoint {
    pub at: f32,
    pub wall: usize,
    pub column: f32,
    /// Columns that a ray passes when it goes one more meter to the right for every meter forward.
    pub spread: f32,
    pub plane: f32,
}

impl WallPoint {
    /// The bookcase of this wall, from left to right.
    pub fn case(&self) -> usize {
        ((self.column / CASE as f32) as usize).min(CASES - 1)
    }

    /// The height of the lowest pixel of the wall. Every bookcase starts one shelf higher than the one before it.
    pub fn bottom(&self) -> f32 {
        (self.wall * CASES + self.case()) as f32
    }
}

/// Distances are along the view. Heights repeat with every floor.
pub trait Painter {
    /// `plane` is the distance from the lamp to the plane of the face: it says how much light the face gets. `spot` is its place in
    /// the picture of the wood.
    fn face(&mut self, at: f32, heights: [f32; 2], plane: f32, spot: [f32; 2]);
    fn floor(&mut self, from: End, to: End);
    fn ceiling(&mut self, from: End, to: End);
    /// A thin baluster of the railing. `aside` is the way from the ray to its middle.
    fn baluster(&mut self, at: f32, heights: [f32; 2], aside: f32);
    fn wall(&mut self, point: WallPoint);
    /// Nothing behind is visible.
    fn is_done(&self) -> bool;
}

/// Follows a ray over the map, and tells the painter everything that it meets.
pub fn cast(ray: &Ray, painter: &mut impl Painter) {
    let turn = if cross(ray.eye, ray.way) < 0.0 { -1 } else { 1 };
    let start = slope(ray.eye);
    let mut walk = Walk {
        ray,
        painter,
        turn,
        start,
        step: (start / RISE) as i32,
        at: 0.0,
    };
    let end = walk.wall();
    // the ray is nearest to the middle of the tower here
    let middle = -dot(ray.eye, ray.way) / ray.size;
    let nearest = ray.point(middle);
    let half = |radius: f32| ((radius * radius - dot(nearest, nearest)) / ray.size).sqrt();
    let [outer, inner, shaft] = [RAILING + RAIL_HALF, RAILING - RAIL_HALF, SHAFT].map(half);
    // a circle that the ray does not meet has no half
    if middle > 0.0 && outer > 0.0 {
        walk.stairs(middle - outer);
        if inner > 0.0 {
            walk.rail(middle - inner);
            if shaft > 0.0 {
                walk.stairs(middle - shaft);
                walk.jump(middle + shaft);
            }
            walk.stairs(middle + inner);
        }
        walk.rail(middle + outer);
    }
    walk.stairs(end.at);
    walk.painter.wall(end);
}

/// The way of one ray over the stairs.
struct Walk<'a, P> {
    ray: &'a Ray,
    painter: &'a mut P,
    /// 1 when the ray turns up the stairs, -1 when it turns down.
    turn: i32,
    /// The slope under the eye. Angles are counted from there, so they never jump at the end of a lap.
    start: f32,
    step: i32,
    at: f32,
}

impl<P: Painter> Walk<'_, P> {
    fn slope_at(&self, at: f32) -> f32 {
        let point = self.ray.point(at);
        // the ray never turns back: near the middle, only rounding could change the sign
        let angle = cross(self.ray.eye, point)
            .abs()
            .atan2(dot(self.ray.eye, point));
        self.start + self.turn as f32 * angle / TAU * LAP_HEIGHT
    }

    /// The end of the ray.
    fn wall(&self) -> WallPoint {
        let distance = |wall: [f32; 2]| {
            let speed = dot(self.ray.way, wall);
            if speed > 0.0 {
                (WALL - dot(self.ray.eye, wall)) / speed
            } else {
                f32::INFINITY
            }
        };
        let distances = MAP.walls.map(distance);
        let nearest = |a: usize, b: usize| if distances[b] < distances[a] { b } else { a };
        let wall = (1..WALLS).fold(0, nearest);
        let at = distances[wall];
        let outward = MAP.walls[wall];
        let along = cross(outward, self.ray.point(at));
        let speed = dot(self.ray.way, outward);
        let from_eye = WALL - dot(self.ray.eye, outward);
        WallPoint {
            at,
            wall,
            column: (along + SIDE / 2.0) * FINE as f32,
            spread: from_eye / (speed * speed) * FINE as f32,
            plane: WALL - dot(self.ray.lamp, outward),
        }
    }

    /// Goes on over the steps up to a distance. Every step is one board.
    fn stairs(&mut self, until: f32) {
        while self.at < until && !self.painter.is_done() {
            let edge = if self.turn > 0 {
                self.step + 1
            } else {
                self.step
            };
            let next = self.distance_to(edge);
            let end = next.min(until);
            let [from, to] = [self.at, end].map(|at| End {
                at,
                height: self.top(),
                lean: [0.0, 1.0],
                spot: self.spot(at),
            });
            self.painter.floor(from, to);
            self.painter.ceiling(from.below(BOARD), to.below(BOARD));
            self.at = end;
            if next < until {
                self.step += self.turn;
                self.board(cross(self.ray.lamp, self.edge(edge)).abs());
            }
        }
    }

    /// The height of the current step.
    fn top(&self) -> f32 {
        (self.step + 1) as f32 * RISE
    }

    /// Meets the side of the current step.
    fn board(&mut self, plane: f32) {
        let [x, _] = self.spot(self.at);
        let heights = [self.top() - BOARD, self.top()];
        self.painter.face(self.at, heights, plane, [x, 0.0]);
    }

    /// Goes over the shaft. On the other side is the round side of a step.
    fn jump(&mut self, to: f32) {
        self.at = to;
        self.step = (self.slope_at(to) / RISE).floor() as i32;
        self.board(self.round_plane());
    }

    /// Goes on under the handrail up to a distance. A ray can follow the handrail for a long way. The steps, the balusters and
    /// the handrail hide each other there, so they come in turns.
    fn rail(&mut self, until: f32) {
        if self.painter.is_done() {
            return;
        }
        let up = self.slope_at(self.at);
        let heights = [rail_top(up) - RAIL_TALL, rail_top(up)];
        self.painter
            .face(self.at, heights, self.round_plane(), wood::on_rail(up, 0.0));
        // a baluster stands in the middle of every step
        let turn = self.turn;
        let ahead = |slope: f32| (slope / RISE - 0.5) * turn as f32;
        let [first, last] = [ahead(up) - 0.2, ahead(self.slope_at(until)) + 0.2];
        for n in (first.ceil() as i32..=last.floor() as i32).map(|n| n * turn) {
            let [x, y] = MAP.balusters[n.rem_euclid(LAP_STEPS as i32) as usize];
            let way = [x * RAILING - self.ray.eye[0], y * RAILING - self.ray.eye[1]];
            // where the ray is nearest to its middle
            let at = dot(way, self.ray.way) / self.ray.size;
            self.under_rail(at.clamp(self.at, until));
            let heights = [
                (n + 1) as f32 * RISE,
                rail_top((n as f32 + 0.5) * RISE) - RAIL_TALL,
            ];
            let aside = self.ray.across(cross(self.ray.way, way));
            self.painter.baluster(at, heights, aside);
        }
        self.under_rail(until);
    }

    /// The handrail and the steps below it, up to a distance.
    fn under_rail(&mut self, until: f32) {
        let [start, end] = [self.at, until].map(|at| {
            let (up, [x, y]) = (self.slope_at(at), self.ray.point(at));
            let across = (x.hypot(y) - RAILING + RAIL_HALF) / (2.0 * RAIL_HALF);
            self.sloped(at, rail_top(up), wood::on_rail(up, 1.0 + 3.0 * across))
        });
        // from above, the handrail hides the steps. From below, the steps hide the handrail
        self.painter.floor(start, end);
        self.stairs(until);
        self.painter
            .ceiling(start.below(RAIL_TALL), end.below(RAIL_TALL));
    }

    fn edge(&self, step: i32) -> [f32; 2] {
        MAP.edges[step.rem_euclid(LAP_STEPS as i32) as usize]
    }

    /// Distance to the front edge of a step, or infinity when it is behind.
    fn distance_to(&self, step: i32) -> f32 {
        let edge = self.edge(step);
        let aside = cross(self.ray.eye, edge);
        if self.at == 0.0 && aside.abs() < ABOVE {
            return 0.0;
        }
        let at = -aside / cross(self.ray.way, edge);
        if at > self.at - 1e-4 {
            at.max(self.at)
        } else {
            f32::INFINITY
        }
    }

    /// The place on the current step, in the picture of the wood.
    fn spot(&self, at: f32) -> [f32; 2] {
        let (point, edge) = (self.ray.point(at), self.edge(self.step));
        wood::on_step(self.step, dot(point, edge) - SHAFT, cross(edge, point))
    }

    /// Distance from the lamp to the plane of a round face.
    fn round_plane(&self) -> f32 {
        let [x, y] = self.ray.point(self.at);
        let radius = x.hypot(y);
        (radius - dot(self.ray.lamp, [x, y]) / radius).abs()
    }

    /// An end of the handrail, which climbs all the time.
    fn sloped(&self, at: f32, height: f32, spot: [f32; 2]) -> End {
        let [x, y] = self.ray.point(at);
        let steep = LAP_HEIGHT / TAU / (x * x + y * y);
        let [gx, gy] = [y * steep, -x * steep];
        let size = (1.0 + gx * gx + gy * gy).sqrt();
        let [lx, ly] = self.ray.lamp;
        End {
            at,
            height,
            lean: [((x - lx) * gx + (y - ly) * gy) / size, 1.0 / size],
            spot,
        }
    }
}

/// The top of the handrail above a place of the slope.
fn rail_top(slope: f32) -> f32 {
    slope + RISE / 2.0 + RAIL_HEIGHT
}

fn dot(a: [f32; 2], b: [f32; 2]) -> f32 {
    a[0] * b[0] + a[1] * b[1]
}

/// Positive when `b` is to the right of `a` for the person.
fn cross(a: [f32; 2], b: [f32; 2]) -> f32 {
    a[0] * b[1] - a[1] * b[0]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::random::SeededRandom;
    use crate::sight::{Eyes, Hit};
    use crate::tower::{FLOOR_HEIGHT, keep_inside};
    use crate::wood::BALUSTER;

    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Thing {
        Step,
        Rail,
        Baluster,
        Wall,
    }

    /// What is at a point of the tower, from its mathematical definition. A baluster is a flat picture that faces the ray, which goes
    /// `forward`.
    fn thing_at([x, y]: [f32; 2], height: f32, forward: [f32; 2]) -> Option<Thing> {
        if (0..WALLS)
            .map(outward)
            .any(|[ox, oy]| x * ox + y * oy > WALL)
        {
            return Some(Thing::Wall);
        }
        let (slope, radius) = (slope([x, y]), x.hypot(y));
        let above = |low: f32| (height - low).rem_euclid(FLOOR_HEIGHT);
        let top = ((slope / RISE).floor() + 1.0) * RISE;
        if radius > SHAFT && above(top - 0.0625) < 0.0625 {
            return Some(Thing::Step);
        }
        let rail = |slope: f32| slope + 0.1 + 1.05 - 0.06;
        if (radius - RAILING).abs() < RAIL_HALF && above(rail(slope)) < 0.06 {
            return Some(Thing::Rail);
        }
        // in the middle of the step
        let middle = top - RISE / 2.0;
        let (sin, cos) = (middle / LAP_HEIGHT * TAU).sin_cos();
        let part = above(top) / (rail(middle) - top);
        let wide = BALUSTER.get((part * 24.0) as usize)?;
        let way = [x - cos * RAILING, y - sin * RAILING];
        let is_baluster = dot(way, forward).abs() < 0.0015 && cross(way, forward).abs() < *wide;
        is_baluster.then_some(Thing::Baluster)
    }

    #[test]
    fn rays_meet_the_same_things_as_tiny_steps() {
        let mut random = SeededRandom::new(5);
        let mut number = |from: f32, to: f32| from + random.share() as f32 * (to - from);
        let mut wrong = vec![];
        for n in 0..10_000 {
            let eye = keep_inside([number(-5.0, 5.0), number(-5.0, 5.0)]);
            // eyes above an edge do not see its side
            let edge = (slope(eye) / RISE).round() / LAP_STEPS as f32 * TAU;
            if cross(eye, [edge.cos(), edge.sin()]).abs() < ABOVE {
                continue;
            }
            // a tilted picture has rays that go far to the side, and they are steep
            let [farthest, steepest] = if n % 2 == 0 { [0.9, 1.7] } else { [9.0, 14.0] };
            let right = number(-farthest, farthest);
            let long = right.hypot(1.0);
            // half of the rays go along the railing
            let beside = (number(RAILING - 0.1, RAILING + 0.1) / eye[0].hypot(eye[1])).asin();
            let along = (-eye[1]).atan2(-eye[0]) - right.atan();
            let angle = match n % 5 {
                0 => along - beside,
                1 => along + beside,
                // through the exact middle
                2 => along,
                _ => number(0.0, TAU),
            };
            let (sin, cos) = angle.sin_cos();
            let height = slope(eye) + 2.1;
            let rise = number(-steepest, steepest);
            let mut eyes = Eyes::new(height, rise * long);
            cast(&Ray::new(eye, [cos, sin], right), &mut eyes);
            let (thing, at) = match (eyes.baluster, eyes.sight.hit) {
                (Some((at, _)), _) => (Thing::Baluster, at),
                (_, Some(Hit::Wall(point))) => (Thing::Wall, point.at),
                (_, Some(Hit::Wood(at, [x, _]))) if x < 2400.0 => (Thing::Step, at),
                (_, Some(Hit::Wood(at, _))) => (Thing::Rail, at),
                _ => panic!("a ray left the tower"),
            };
            // tiny steps along the same line, moved a little
            let step = 0.002_f32.min(0.01 / rise.abs());
            let slow = |aside: f32, above: f32| {
                let way = [cos - sin * right, sin + cos * right].map(|part| part / long);
                let start = [eye[0] - way[1] * aside, eye[1] + way[0] * aside];
                (1..(12.0 / step) as i32)
                    .map(|n| n as f32 * step)
                    .find_map(|far| {
                        let point = [start[0] + way[0] * far, start[1] + way[1] * far];
                        thing_at(point, height + above + rise * far, way).map(|thing| (thing, far))
                    })
                    .expect("a wall is at the end")
            };
            let is_same = |slow: (Thing, f32)| slow.0 == thing && (slow.1 - at * long).abs() < 0.03;
            // at an edge both sides are right
            let moved = [[0, 0], [5, 0], [-5, 0], [0, 5], [0, -5]]
                .map(|way| way.map(|mm| mm as f32 / 1000.0));
            if !moved
                .iter()
                .any(|[aside, above]| is_same(slow(*aside, *above * (1.0 + rise.abs()))))
            {
                wrong.push(format!(
                    "{n}: {thing:?} after {}, tiny steps: {:?}",
                    at * long,
                    slow(0.0, 0.0)
                ));
            }
        }
        assert!(
            wrong.is_empty(),
            "{}: {:#?}",
            wrong.len(),
            &wrong[..wrong.len().min(40)]
        );
    }

    #[test]
    fn nobody_sees_the_edge_under_the_own_feet() {
        // a little before and a little behind the edge between step 0 and step 1, along this edge
        let (sin, cos) = (TAU / LAP_STEPS as f32).sin_cos();
        for aside in [-0.014, -0.005, -0.0006, 0.0006, 0.005, 0.014] {
            let eye = [3.4 * cos + aside * sin, 3.4 * sin - aside * cos];
            for right in (-40..40).map(|n| (n as f32 + 0.5) * 0.001) {
                let mut eyes = Eyes::new(2.4, -9.0);
                cast(&Ray::new(eye, [cos, sin], right), &mut eyes);
                let Some(Hit::Wood(at, [_, y])) = eyes.sight.hit else {
                    panic!("no wood")
                };
                assert!(at < 0.25 && y >= 1.0, "{aside} {right}: {at} {y}");
            }
        }
    }

    #[test]
    fn grain_goes_on_from_the_side_of_a_board_to_its_top() {
        // on step 0, in front of step 1: its edge is at a height of 0.4
        let eye = [3.4, 0.05];
        let ray = Ray::new(eye, [0.0, 1.0], 0.0);
        let edge = 3.4 * (TAU / LAP_STEPS as f32).tan() - 0.05;
        let spot = |at: f32, height: f32| {
            let mut eyes = Eyes::new(2.0, (height - 2.0) / at);
            cast(&ray, &mut eyes);
            let Some(Hit::Wood(_, spot)) = eyes.sight.hit else {
                panic!("no wood")
            };
            spot
        };
        let [side, top] = [spot(edge, 0.39), spot(edge + 0.01, 0.4)];
        assert!((side[0] - top[0]).abs() < 0.1, "{side:?} {top:?}");
        assert!(
            side[1] == 0.0 && (top[1] - 1.16).abs() < 0.02,
            "{side:?} {top:?}"
        );
    }
}
