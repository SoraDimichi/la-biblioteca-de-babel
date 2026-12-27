//! Follows one ray over the flat map of the tower, and tells a painter what the ray meets, from near to far.

use std::f32::consts::TAU;

use crate::shelf::{CASES, WALLS};
use crate::tower::{LAP_HEIGHT, LAP_STEPS, RAILING, RISE, SHAFT, SLAB, WALL, outward, slope};

const RAIL_HEIGHT: f32 = 1.05;
const RAIL_TALL: f32 = 0.06;
const RAIL_HALF: f32 = 0.045;
pub const BAR_HALF: f32 = 0.013;
/// The front of a step is pale.
const PALE: f32 = 0.05;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Surface {
    Step,
    PaleStep,
    Underside,
    Front,
    Rail,
    Bar,
}

pub struct Ray {
    pub eye: [f32; 2],
    /// Where the eyes look, and how far the ray goes to the right for every meter forward.
    pub forward: [f32; 2],
    pub right: f32,
    /// The light, just behind the eyes.
    pub lamp: [f32; 2],
}

/// One end of a floor or a ceiling. `lean` gives the distance from the lamp to its plane: lean[0] + height above the lamp * lean[1].
#[derive(Clone, Copy)]
pub struct End {
    pub at: f32,
    pub height: f32,
    pub lean: [f32; 2],
}

pub struct WallPoint {
    pub at: f32,
    pub wall: usize,
    /// From the left end to the right end of the wall, from 0 to 1, and how much of it a step of 1 to the right on the screen takes.
    pub u: f32,
    pub spread: f32,
    pub plane: f32,
}

impl WallPoint {
    /// The height of the lowest pixel of the wall picture. Every bookcase starts one shelf higher than the one before it.
    pub fn bottom(&self) -> f32 {
        ((self.wall as f32 + self.u.clamp(0.0, 0.999_99)) * CASES as f32).floor()
    }
}

/// Distances are along the view. Heights repeat with every floor. `plane` is the distance from the lamp to the plane of a face:
/// it says how much light the face gets.
pub trait Painter {
    fn face(&mut self, surface: Surface, at: f32, heights: [f32; 2], plane: f32);
    fn floor(&mut self, surface: Surface, from: End, to: End);
    fn ceiling(&mut self, surface: Surface, from: End, to: End);
    /// A thin bar. `aside` is the way from the ray to its middle.
    fn bar(&mut self, at: f32, heights: [f32; 2], aside: f32);
    fn wall(&mut self, point: WallPoint);
    /// Nothing behind is visible.
    fn is_done(&self) -> bool;
}

pub struct Raycaster {
    walls: [[f32; 2]; WALLS],
    /// Directions from the middle to the front edges of the steps, and to the bars.
    edges: Vec<[f32; 2]>,
    bars: Vec<[f32; 2]>,
}

impl Raycaster {
    pub fn new() -> Self {
        let around = |n: f32| {
            let (sin, cos) = (n / LAP_STEPS as f32 * TAU).sin_cos();
            [cos, sin]
        };
        Self {
            walls: [0, 1, 2, 3, 4, 5].map(outward),
            edges: (0..LAP_STEPS).map(|n| around(n as f32)).collect(),
            bars: (0..LAP_STEPS).map(|n| around(n as f32 + 0.5)).collect(),
        }
    }

    pub fn cast(&self, ray: &Ray, painter: &mut impl Painter) {
        let [fx, fy] = ray.forward;
        let way = [fx - fy * ray.right, fy + fx * ray.right];
        let turn = if cross(ray.eye, way) < 0.0 { -1 } else { 1 };
        let up = slope(ray.eye);
        let step = (up / RISE) as i32;
        let mut walk = Walk {
            map: self,
            ray,
            way,
            painter,
            turn,
            start: up,
            step,
            at: 0.0,
            up,
        };
        let end = walk.wall();
        // the ray is nearest to the middle of the tower here
        let size = dot(way, way);
        let middle = -dot(ray.eye, way) / size;
        let nearest = walk.point(middle);
        let half = |radius: f32| ((radius * radius - dot(nearest, nearest)) / size).sqrt();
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
}

/// The way of one ray over the stairs.
struct Walk<'a, P> {
    map: &'a Raycaster,
    ray: &'a Ray,
    way: [f32; 2],
    painter: &'a mut P,
    /// 1 when the ray turns up the stairs, -1 when it turns down.
    turn: i32,
    /// The slope under the eye. Angles are counted from there, so they never jump at the end of a lap.
    start: f32,
    step: i32,
    at: f32,
    up: f32,
}

impl<P: Painter> Walk<'_, P> {
    fn point(&self, at: f32) -> [f32; 2] {
        [
            self.ray.eye[0] + self.way[0] * at,
            self.ray.eye[1] + self.way[1] * at,
        ]
    }

    fn slope_at(&self, at: f32) -> f32 {
        let point = self.point(at);
        self.start + cross(self.ray.eye, point).atan2(dot(self.ray.eye, point)) / TAU * LAP_HEIGHT
    }

    /// The end of the ray.
    fn wall(&self) -> WallPoint {
        let distance = |wall: &[f32; 2]| {
            let speed = dot(self.way, *wall);
            if speed > 0.0 {
                (WALL - dot(self.ray.eye, *wall)) / speed
            } else {
                f32::INFINITY
            }
        };
        let distances = [0, 1, 2, 3, 4, 5].map(|n| distance(&self.map.walls[n]));
        let nearest = |a: usize, b: usize| if distances[b] < distances[a] { b } else { a };
        let wall = (1..WALLS).fold(0, nearest);
        let at = distances[wall];
        let outward = self.map.walls[wall];
        let along = cross(outward, self.point(at));
        let speed = dot(self.way, outward);
        let from_eye = WALL - dot(self.ray.eye, outward);
        // a side of the hexagon is as long as its corners are away from the middle
        WallPoint {
            at,
            wall,
            u: along / 5.0 + 0.5,
            spread: from_eye / (speed * speed) / 5.0,
            plane: WALL - dot(self.ray.lamp, outward),
        }
    }

    /// Goes on over the stairs up to a distance.
    fn stairs(&mut self, until: f32) {
        while self.at < until && !self.painter.is_done() {
            let edge = if self.turn > 0 {
                self.step + 1
            } else {
                self.step
            };
            let next = self.distance_to(edge);
            let is_edge = next < until;
            let (end, up) = if is_edge {
                (next, edge as f32 * RISE)
            } else {
                (until, self.slope_at(until))
            };
            self.step_top(end);
            let [from, to] = [
                self.sloped(self.at, self.up - SLAB),
                self.sloped(end, up - SLAB),
            ];
            self.painter.ceiling(Surface::Underside, from, to);
            (self.at, self.up) = (end, up);
            if is_edge {
                self.step += self.turn;
            }
            if is_edge && self.turn > 0 {
                let plane = cross(self.ray.lamp, self.edge(edge)).abs();
                self.painter
                    .face(Surface::Front, end, [up, up + RISE], plane);
            }
        }
    }

    fn step_top(&mut self, end: f32) {
        let height = (self.step + 1) as f32 * RISE;
        let edge = self.edge(self.step);
        // the pale front ends here
        let pale =
            ((-PALE - cross(self.ray.eye, edge)) / cross(self.way, edge)).clamp(self.at, end);
        let is_going_away = cross(self.way, edge) < 0.0;
        let [near, far] = if is_going_away {
            [Surface::PaleStep, Surface::Step]
        } else {
            [Surface::Step, Surface::PaleStep]
        };
        let [from, middle, to] = [self.at, pale, end].map(|at| End {
            at,
            height,
            lean: [0.0, 1.0],
        });
        self.painter.floor(near, from, middle);
        self.painter.floor(far, middle, to);
    }

    /// Goes over the shaft. On the other side is the side of the stairs.
    fn jump(&mut self, to: f32) {
        self.at = to;
        self.up = self.slope_at(to);
        self.step = (self.up / RISE).floor() as i32;
        let heights = [self.up - SLAB, (self.step + 1) as f32 * RISE];
        let plane = self.round_plane(to);
        self.painter.face(Surface::Front, to, heights, plane);
    }

    /// Goes on under the handrail up to a distance. A ray can follow the handrail for a long way. The stairs, the bars and the
    /// handrail hide each other there, so they come in turns.
    fn rail(&mut self, until: f32) {
        if self.painter.is_done() {
            return;
        }
        let plane = self.round_plane(self.at);
        let top = rail_top(self.up);
        self.painter
            .face(Surface::Rail, self.at, [top - RAIL_TALL, top], plane);
        // the bars stand in the middle of the steps
        let turn = self.turn;
        let ahead = |slope: f32| (slope / RISE - 0.5) * turn as f32;
        let [first, last] = [ahead(self.up) - 0.2, ahead(self.slope_at(until)) + 0.2];
        for n in (first.ceil() as i32..=last.floor() as i32).map(|n| n * turn) {
            let [x, y] =
                self.map.bars[n.rem_euclid(LAP_STEPS as i32) as usize].map(|part| part * RAILING);
            let to_bar = [x - self.ray.eye[0], y - self.ray.eye[1]];
            let at = dot(to_bar, self.ray.forward);
            self.under_rail(at.clamp(self.at, until));
            let heights = [
                (n + 1) as f32 * RISE,
                rail_top((n as f32 + 0.5) * RISE) - RAIL_TALL,
            ];
            let aside = cross(self.ray.forward, to_bar) - at * self.ray.right;
            self.painter.bar(at, heights, aside);
        }
        self.under_rail(until);
    }

    /// The handrail and the stairs below it, up to a distance.
    fn under_rail(&mut self, until: f32) {
        let [start, end] = [(self.at, self.up), (until, self.slope_at(until))]
            .map(|(at, slope)| self.sloped(at, rail_top(slope)));
        self.painter.floor(Surface::Rail, start, end);
        let [start, end] = [start, end].map(|end| End {
            height: end.height - RAIL_TALL,
            ..end
        });
        self.painter.ceiling(Surface::Rail, start, end);
        self.stairs(until);
    }

    fn edge(&self, step: i32) -> [f32; 2] {
        self.map.edges[step.rem_euclid(LAP_STEPS as i32) as usize]
    }

    /// Distance to the front edge of a step, or infinity when it is behind.
    fn distance_to(&self, step: i32) -> f32 {
        let edge = self.edge(step);
        let at = -cross(self.ray.eye, edge) / cross(self.way, edge);
        if at > self.at - 1e-4 {
            at.max(self.at)
        } else {
            f32::INFINITY
        }
    }

    /// An end of something that climbs like the stairs: the underside and the handrail.
    fn sloped(&self, at: f32, height: f32) -> End {
        let [x, y] = self.point(at);
        let steep = LAP_HEIGHT / TAU / (x * x + y * y);
        let [gx, gy] = [y * steep, -x * steep];
        let size = (1.0 + gx * gx + gy * gy).sqrt();
        let [lx, ly] = self.ray.lamp;
        End {
            at,
            height,
            lean: [((x - lx) * gx + (y - ly) * gy) / size, 1.0 / size],
        }
    }

    /// Distance from the lamp to the plane of a round face.
    fn round_plane(&self, at: f32) -> f32 {
        let [x, y] = self.point(at);
        let radius = x.hypot(y);
        (radius - dot(self.ray.lamp, [x, y]) / radius).abs()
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
    use crate::sight::{Hit, Sight};
    use crate::tower::{FLOOR_HEIGHT, keep_inside};

    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Thing {
        Stairs,
        Rail,
        Bar,
        Wall,
    }

    /// A line of sight that sees the bars too.
    struct Eyes(Sight);

    impl Painter for Eyes {
        fn face(&mut self, surface: Surface, at: f32, heights: [f32; 2], plane: f32) {
            self.0.face(surface, at, heights, plane);
        }

        fn floor(&mut self, surface: Surface, from: End, to: End) {
            self.0.floor(surface, from, to);
        }

        fn ceiling(&mut self, surface: Surface, from: End, to: End) {
            self.0.ceiling(surface, from, to);
        }

        fn bar(&mut self, at: f32, heights: [f32; 2], aside: f32) {
            if aside.abs() < BAR_HALF {
                self.0.face(Surface::Bar, at, heights, 0.0);
            }
        }

        fn wall(&mut self, point: WallPoint) {
            self.0.wall(point);
        }

        fn is_done(&self) -> bool {
            self.0.is_done()
        }
    }

    /// What is at a point of the tower, from its mathematical definition.
    fn thing_at([x, y]: [f32; 2], height: f32, bar_half: f32) -> Option<Thing> {
        if (0..WALLS)
            .map(outward)
            .any(|[ox, oy]| x * ox + y * oy > WALL)
        {
            return Some(Thing::Wall);
        }
        let slope = slope([x, y]);
        let is_between = |low: f32, high: f32| (height - low).rem_euclid(FLOOR_HEIGHT) < high - low;
        let step = (slope / RISE).floor() * RISE;
        let rail = |slope: f32| slope + RISE / 2.0 + RAIL_HEIGHT;
        if x.hypot(y) > SHAFT && is_between(slope - SLAB, step + RISE) {
            return Some(Thing::Stairs);
        }
        if (x.hypot(y) - RAILING).abs() < RAIL_HALF
            && is_between(rail(slope) - RAIL_TALL, rail(slope))
        {
            return Some(Thing::Rail);
        }
        // a bar stands in the middle of every step
        let middle = step + RISE / 2.0;
        let (sin, cos) = (middle / LAP_HEIGHT * TAU).sin_cos();
        let is_bar = (x - cos * RAILING).hypot(y - sin * RAILING) < bar_half
            && is_between(step + RISE, rail(middle) - RAIL_TALL);
        is_bar.then_some(Thing::Bar)
    }

    #[test]
    fn rays_meet_the_same_things_as_tiny_steps() {
        let raycaster = Raycaster::new();
        let mut random = SeededRandom::new(5);
        let mut number = |from: f32, to: f32| from + random.share() as f32 * (to - from);
        let mut wrong = vec![];
        for n in 0..3000 {
            let eye = keep_inside([number(-5.0, 5.0), number(-5.0, 5.0)]);
            let right = number(-0.9, 0.9);
            // half of the rays go along the railing
            let beside = ((RAILING + number(-0.1, 0.1)) / eye[0].hypot(eye[1])).asin();
            let along = (-eye[1]).atan2(-eye[0]) - right.atan();
            let angle = match n % 4 {
                0 => along - beside,
                1 => along + beside,
                _ => number(0.0, TAU),
            };
            let (sin, cos) = angle.sin_cos();
            let ray = Ray {
                eye,
                forward: [cos, sin],
                right,
                lamp: eye,
            };
            let height = slope(eye) + 2.1;
            let rise = number(-1.7, 1.7);
            let mut eyes = Eyes(Sight {
                height,
                rise,
                hit: None,
            });
            raycaster.cast(&ray, &mut eyes);
            let (thing, at) = match eyes.0.hit {
                Some(Hit::Wall(point)) => (Thing::Wall, point.at),
                Some(Hit::Other(Surface::Rail, at)) => (Thing::Rail, at),
                Some(Hit::Other(Surface::Bar, at)) => (Thing::Bar, at),
                Some(Hit::Other(_, at)) => (Thing::Stairs, at),
                None => panic!("a ray left the tower"),
            };
            // bars face the eyes, so a slanted line meets a narrow bar
            let bar_half = BAR_HALF / (1.0 + right * right).sqrt();
            // tiny steps along the same line, moved a little
            let slow = |aside: f32, above: f32| {
                let start = [eye[0] - sin * aside, eye[1] + cos * aside];
                let way = [cos - sin * right, sin + cos * right];
                (1..6000)
                    .map(|n| n as f32 * 0.002)
                    .find_map(|at| {
                        let point = [start[0] + way[0] * at, start[1] + way[1] * at];
                        thing_at(point, height + above + rise * at, bar_half)
                            .map(|thing| (thing, at))
                    })
                    .expect("a wall is at the end")
            };
            let is_same =
                |(slow, slow_at): (Thing, f32)| slow == thing && (slow_at - at).abs() < 0.02;
            // at an edge both sides are right
            let moved = [
                [0.0, 0.0],
                [0.005, 0.0],
                [-0.005, 0.0],
                [0.0, 0.005],
                [0.0, -0.005],
            ];
            if !moved
                .iter()
                .any(|[aside, above]| is_same(slow(*aside, *above)))
            {
                wrong.push(format!(
                    "{n}: {thing:?} at {at}, tiny steps: {:?}",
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
}
