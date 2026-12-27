//! Follows one ray over the flat map of the tower, and tells a painter what the ray meets, from near to far.

use std::f32::consts::TAU;

use crate::shelf::{CASES, WALLS};
use crate::stone;
use crate::tower::{
    LAP_HEIGHT, LAP_STEPS, PARAPET, PARAPET_HEIGHT, RISE, SHAFT, SLAB, WALL, outward, slope,
};

pub struct Ray {
    pub eye: [f32; 2],
    /// Where the eyes look, and how far the ray goes to the right for every meter forward.
    pub forward: [f32; 2],
    pub right: f32,
    /// The light, just behind the eyes.
    pub lamp: [f32; 2],
}

/// One end of a floor or a ceiling.
#[derive(Clone, Copy)]
pub struct End {
    pub at: f32,
    pub height: f32,
    /// The distance from the lamp to the plane: lean[0] + height above the lamp * lean[1].
    pub lean: [f32; 2],
    /// The place in the picture of the stone.
    pub spot: [f32; 2],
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

/// Distances are along the view. Heights repeat with every floor. Everything is stone, only the walls are not.
pub trait Painter {
    /// `plane` is the distance from the lamp to the plane of the face: it says how much light the face gets. `spot` is the place
    /// of its lower edge in the picture of the stone.
    fn face(&mut self, at: f32, heights: [f32; 2], plane: f32, spot: [f32; 2]);
    fn floor(&mut self, from: End, to: End);
    fn ceiling(&mut self, from: End, to: End);
    fn wall(&mut self, point: WallPoint);
    /// Nothing behind is visible.
    fn is_done(&self) -> bool;
}

pub struct Raycaster {
    walls: [[f32; 2]; WALLS],
    /// Directions from the middle to the front edges of the steps.
    edges: Vec<[f32; 2]>,
}

impl Raycaster {
    pub fn new() -> Self {
        let edge = |step: usize| {
            let (sin, cos) = (step as f32 / LAP_STEPS as f32 * TAU).sin_cos();
            [cos, sin]
        };
        Self {
            walls: [0, 1, 2, 3, 4, 5].map(outward),
            edges: (0..LAP_STEPS).map(edge).collect(),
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
        let [outer, inner] = [PARAPET, SHAFT].map(half);
        // a circle that the ray does not meet has no half
        if middle > 0.0 && outer > 0.0 {
            walk.go(middle - outer, false);
            if inner > 0.0 {
                walk.parapet(middle - inner);
                walk.jump(middle + inner);
            }
            walk.parapet(middle + outer);
        }
        walk.go(end.at, false);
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
        // the ray never turns back: near the middle, only rounding could change the sign
        let angle = cross(self.ray.eye, point)
            .abs()
            .atan2(dot(self.ray.eye, point));
        self.start + self.turn as f32 * angle / TAU * LAP_HEIGHT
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

    /// Goes on up to a distance, step by step, over the stairs or over the parapet.
    fn go(&mut self, until: f32, is_parapet: bool) {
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
            let ends = [(self.at, self.up), (end, up)];
            let [from, to] = ends.map(|(at, up)| {
                if is_parapet {
                    self.parapet_top(at, up)
                } else {
                    self.step_top(at)
                }
            });
            self.painter.floor(from, to);
            let [from, to] = ends.map(|(at, up)| self.sloped(at, up - SLAB, self.spot(at)));
            self.painter.ceiling(from, to);
            (self.at, self.up) = (end, up);
            if is_edge {
                self.step += self.turn;
            }
            if is_edge && self.turn > 0 && !is_parapet {
                self.step_front();
            }
        }
    }

    fn step_top(&self, at: f32) -> End {
        End {
            at,
            height: (self.step + 1) as f32 * RISE,
            lean: [0.0, 1.0],
            spot: self.spot(at),
        }
    }

    fn step_front(&mut self) {
        let edge = self.edge(self.step);
        let plane = cross(self.ray.lamp, edge).abs();
        let along = dot(self.point(self.at), edge) - SHAFT;
        let spot = stone::on_step(self.step, along, -RISE);
        self.painter
            .face(self.at, [self.up, self.up + RISE], plane, spot);
    }

    fn parapet_top(&self, at: f32, up: f32) -> End {
        let [x, y] = self.point(at);
        let spot = stone::on_parapet(self.step, up, PARAPET_HEIGHT + SLAB + x.hypot(y) - SHAFT);
        self.sloped(at, up + PARAPET_HEIGHT, spot)
    }

    /// Meets the side of the parapet, and goes on over its top up to a distance.
    fn parapet(&mut self, until: f32) {
        let [x, y] = self.point(self.at);
        let radius = x.hypot(y);
        let plane = (radius - dot(self.ray.lamp, [x, y]) / radius).abs();
        let heights = [self.up - SLAB, self.up + PARAPET_HEIGHT];
        let spot = stone::on_parapet(self.step, self.up, 0.0);
        self.painter.face(self.at, heights, plane, spot);
        self.go(until, true);
    }

    /// Goes over the shaft.
    fn jump(&mut self, to: f32) {
        self.at = to;
        self.up = self.slope_at(to);
        self.step = (self.up / RISE).floor() as i32;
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

    /// The place on the current step, in the picture of the stone.
    fn spot(&self, at: f32) -> [f32; 2] {
        let (point, edge) = (self.point(at), self.edge(self.step));
        // a rounded 0 must not be on the front of the step
        let deep = cross(edge, point).max(0.001);
        stone::on_step(self.step, dot(point, edge) - SHAFT, deep)
    }

    /// An end of something that climbs like the stairs: the underside and the top of the parapet.
    fn sloped(&self, at: f32, height: f32, spot: [f32; 2]) -> End {
        let [x, y] = self.point(at);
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

    /// Is this point of the tower in a wall (true), in the stone (false), or in the air? From the mathematical definition.
    fn is_wall_at([x, y]: [f32; 2], height: f32) -> Option<bool> {
        if (0..WALLS)
            .map(outward)
            .any(|[ox, oy]| x * ox + y * oy > WALL)
        {
            return Some(true);
        }
        let (slope, radius) = (slope([x, y]), x.hypot(y));
        let top = if radius < PARAPET {
            slope + PARAPET_HEIGHT
        } else {
            ((slope / RISE).floor() + 1.0) * RISE
        };
        let low = slope - SLAB;
        let is_stone = radius > SHAFT && (height - low).rem_euclid(FLOOR_HEIGHT) < top - low;
        is_stone.then_some(false)
    }

    #[test]
    fn stone_continues_from_the_front_of_a_step_to_its_top() {
        // on step 0, in front of step 1: its edge is at a height of 0.4
        let eye = [3.4, 0.05];
        let ray = Ray {
            eye,
            forward: [0.0, 1.0],
            right: 0.0,
            lamp: eye,
        };
        let edge = 3.4 * (TAU / LAP_STEPS as f32).tan() - 0.05;
        let spot = |at: f32, height: f32| {
            let mut sight = Sight {
                height: 2.0,
                rise: (height - 2.0) / at,
                hit: None,
            };
            Raycaster::new().cast(&ray, &mut sight);
            let Some(Hit::Stone(_, spot)) = sight.hit else {
                panic!("no stone")
            };
            spot
        };
        let [front, top] = [spot(edge, 0.39), spot(edge + 0.01, 0.4)];
        assert!((front[0] - top[0]).abs() < 0.1, "{front:?} {top:?}");
        assert!(
            (front[1] - 2.85).abs() < 0.02 && (top[1] - 3.15).abs() < 0.02,
            "{front:?} {top:?}"
        );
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
            // half of the rays go along the parapet
            let beside = (number(SHAFT - 0.1, PARAPET + 0.1) / eye[0].hypot(eye[1])).asin();
            let along = (-eye[1]).atan2(-eye[0]) - right.atan();
            let angle = match n % 5 {
                0 => along - beside,
                1 => along + beside,
                // through the exact middle
                2 => along,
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
            let mut sight = Sight {
                height,
                rise,
                hit: None,
            };
            raycaster.cast(&ray, &mut sight);
            let hit = match sight.hit {
                Some(Hit::Wall(point)) => (true, point.at),
                Some(Hit::Stone(at, _)) => (false, at),
                None => panic!("a ray left the tower"),
            };
            // tiny steps along the same line, moved a little
            let slow = |aside: f32, above: f32| {
                let start = [eye[0] - sin * aside, eye[1] + cos * aside];
                let way = [cos - sin * right, sin + cos * right];
                (1..6000)
                    .map(|n| n as f32 * 0.002)
                    .find_map(|at| {
                        let point = [start[0] + way[0] * at, start[1] + way[1] * at];
                        is_wall_at(point, height + above + rise * at).map(|is_wall| (is_wall, at))
                    })
                    .expect("a wall is at the end")
            };
            let is_same = |slow: (bool, f32)| slow.0 == hit.0 && (slow.1 - hit.1).abs() < 0.02;
            // at an edge both sides are right
            let moved = [[0, 0], [5, 0], [-5, 0], [0, 5], [0, -5]]
                .map(|way| way.map(|mm| mm as f32 / 1000.0));
            if !moved
                .iter()
                .any(|[aside, above]| is_same(slow(*aside, *above)))
            {
                wrong.push(format!("{n}: {hit:?}, tiny steps: {:?}", slow(0.0, 0.0)));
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
