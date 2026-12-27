//! Paints the picture, column by column. Things come from near to far. Every thing covers rows that are still open, so every
//! row gets paint once. Only the balusters are thinner than a column: they mix with what is behind them.

use std::ops::Range;

use crate::light::Light;
use crate::raycaster::{End, Painter, Ray, Raycaster, WallPoint};
use crate::shelf::{Aim, CASES, HIGH, WIDE};
use crate::stack::Stack;
use crate::tower::FLOOR_HEIGHT;
use crate::wood::BALUSTER;

/// From the bottom to the top of the picture, in degrees.
const FIELD_OF_VIEW: f32 = 58.0;
/// The lamp is this far behind the eyes.
const LAMP: f32 = 0.3;
/// Pixels of a wall in one meter.
const FINE: i32 = 16;
/// From the bottom to the top, the picture has this number of exact places and exact values of the light on wood. In between
/// they go straight.
const EXACT: f32 = 64.0;
const PARTS: usize = BALUSTER.len();
const BLACK: u32 = 0xff00_0000;
/// The frame around the aimed book: its color, and its width in pixels of the screen.
const FRAME: u32 = 0xffcc_f0fc;
const FRAME_WIDTH: f32 = 2.0;

/// What the eyes see from here.
#[derive(Clone, Copy, PartialEq)]
pub struct View {
    pub place: [f32; 2],
    /// Height of the eyes above the start of the current floor.
    pub height: f32,
    pub forward: [f32; 2],
    /// How much the middle of the view rises for every meter forward.
    pub rise: f32,
    pub floor: i32,
    pub aim: Option<Aim>,
}

impl View {
    /// The ray that goes `right` meters to the right for every meter forward.
    pub fn ray(&self, right: f32) -> Ray {
        let [x, y] = self.place;
        let [fx, fy] = self.forward;
        Ray {
            eye: self.place,
            forward: self.forward,
            right,
            lamp: [x - fx * LAMP, y - fy * LAMP],
        }
    }
}

/// Paints some columns of a picture, from left to right. Every column goes from top to bottom.
pub fn paint(
    pixels: &mut [u32],
    [width, height]: [usize; 2],
    columns: Range<usize>,
    view: &View,
    map: &Raycaster,
    stack: &Stack,
    light: &Light,
) {
    let half = height as f32 / 2.0;
    let focal = half / (FIELD_OF_VIEW / 2.0).to_radians().tan();
    let (mut open, mut balusters) = (vec![], vec![]);
    for (x, pixels) in columns.zip(pixels.chunks_exact_mut(height)) {
        pixels.fill(BLACK);
        open.clear();
        open.push([0.0, height as f32]);
        let ray = view.ray((x as f32 + 0.5 - width as f32 / 2.0) / focal);
        let mut column = Column {
            pixels,
            open: &mut open,
            balusters: &mut balusters,
            view,
            stack,
            light,
            focal,
            horizon: half + focal * view.rise,
            size: 1.0 + ray.right * ray.right,
            span: (height as f32 / EXACT).ceil(),
        };
        map.cast(&ray, &mut column);
        column.paint_balusters();
    }
}

struct Column<'a> {
    pixels: &'a mut [u32],
    /// Rows without paint, from top to bottom.
    open: &'a mut Vec<[f32; 2]>,
    balusters: &'a mut Vec<Baluster>,
    view: &'a View,
    stack: &'a Stack,
    light: &'a Light,
    /// Rows for a height of 1 at a distance of 1.
    focal: f32,
    horizon: f32,
    /// Length of the ray for a distance of 1 along the view, squared.
    size: f32,
    /// Rows between two exact values.
    span: f32,
}

/// A baluster covers only a share of every pixel, so it waits until everything behind it has its paint.
struct Baluster {
    /// From its head to its foot, and the rows of it that are visible.
    rows: [f32; 2],
    seen: [f32; 2],
    at: f32,
    aside: f32,
}

impl Column<'_> {
    fn row(&self, height: f32, at: f32) -> f32 {
        self.horizon - height * self.focal / at
    }

    /// From the lamp to a place on the ray, over the map, squared.
    fn far(&self, at: f32) -> f32 {
        at * at * self.size + 2.0 * LAMP * at + LAMP * LAMP
    }

    /// Everything repeats with every floor. These are the heights of the copies that can be in sight between two distances,
    /// above the eyes.
    fn copies(
        &self,
        [near, far]: [f32; 2],
        low: f32,
        high: f32,
    ) -> impl Iterator<Item = f32> + use<> {
        let top = self.open.first().map_or(0.0, |[top, _]| *top);
        let bottom = self.open.last().map_or(0.0, |[_, bottom]| *bottom);
        let [top, bottom] =
            [top, bottom].map(|row| [near, far].map(|at| (self.horizon - row) * at / self.focal));
        let eyes = self.view.height;
        let first = ((bottom[0].min(bottom[1]) - high + eyes) / FLOOR_HEIGHT).ceil() as i32;
        let last = ((top[0].max(top[1]) - low + eyes) / FLOOR_HEIGHT).floor() as i32;
        (first..=last).map(move |n| n as f32 * FLOOR_HEIGHT - eyes)
    }

    /// Closes rows, and paints those that were open.
    fn cover(&mut self, from: f32, to: f32, paint: impl Fn(&mut [u32], f32, f32)) {
        let mut n = self.open.partition_point(|[_, end]| *end <= from);
        while n < self.open.len() && self.open[n][0] < to {
            let [start, end] = self.open[n];
            let [from, to] = [from.max(start), to.min(end)];
            paint(self.pixels, from, to);
            if to < end {
                self.open[n][0] = to;
            } else {
                self.open.remove(n);
            }
            if start < from {
                self.open.insert(n, [start, from]);
                n += 1;
            }
            n += usize::from(to < end);
        }
    }

    /// Paints rows of wood. `exact` gives the place in the picture of the wood and the light at a row.
    fn wood(&mut self, from: f32, to: f32, exact: impl Fn(f32) -> [f32; 3]) {
        let (light, wood, span) = (self.light, &self.stack.wood, self.span);
        self.cover(from, to, |pixels, from, to| {
            let (mut from, mut start) = (from, exact(from));
            while from < to {
                let next = (from.floor() + span).min(to);
                let end = exact(next);
                let step = [0, 1, 2].map(|n| (end[n] - start[n]) / (next - from));
                fill(pixels, from, next, |row| {
                    let [x, y, level] = [0, 1, 2].map(|n| start[n] + (row - from) * step[n]);
                    light.shade(wood.paint([x, y]), level)
                });
                (from, start) = (next, end);
            }
        });
    }

    /// Rows between two ends of a floor or a ceiling, which is a slope in general.
    fn slope(&mut self, [above, below]: [End; 2]) {
        let [near, far] = if above.at < below.at {
            [above, below]
        } else {
            [below, above]
        };
        let steep = (far.height - near.height) / (far.at - near.at);
        let [low, high] = [near.height.min(far.height), near.height.max(far.height)];
        for eyes in self.copies([near.at, far.at], low, high) {
            let [from, to] =
                [above, below].map(|end| self.row(end.height + eyes, end.at.max(1e-3)));
            if from >= to {
                continue;
            }
            // a slope has its own horizon
            let start = near.height + eyes - steep * near.at;
            let horizon = self.horizon - self.focal * steep;
            let (focal, light) = (self.focal, self.light);
            let [size, lamp] = [self.size, LAMP];
            self.wood(from, to, |row| {
                let at = (-focal * start / (row - horizon)).clamp(near.at, far.at);
                let part = (at - near.at) / (far.at - near.at);
                let between =
                    |a: [f32; 2], b: [f32; 2]| [0, 1].map(|n| a[n] + (b[n] - a[n]) * part);
                let ([x, y], lean) = (between(near.spot, far.spot), between(near.lean, far.lean));
                let height = start + steep * at;
                let far = at * at * size + 2.0 * lamp * at + lamp * lamp + height * height;
                [x, y, light.level(far, (lean[0] + height * lean[1]).abs())]
            });
        }
    }

    fn paint_balusters(self) {
        let (light, paints) = (self.light, self.stack.wood.baluster);
        for baluster in self.balusters.iter().rev() {
            let Baluster {
                rows: [head, foot],
                seen,
                at,
                aside,
            } = *baluster;
            let (pixel, far) = (at / self.focal, self.far(at));
            // the parts change between two rows, so nothing shines through there
            let border = |n: usize| match n {
                0 => foot,
                PARTS => head,
                _ => (foot + (head - foot) * n as f32 / PARTS as f32).round(),
            };
            for (n, wide) in BALUSTER.into_iter().enumerate() {
                let [from, to] = [border(n + 1).max(seen[0]), border(n).min(seen[1])];
                let share = |left: f32, right: f32| {
                    (right.min(pixel / 2.0) - left.max(-pixel / 2.0)).max(0.0) / pixel
                };
                let shares = [share(aside - wide, aside), share(aside, aside + wide)];
                if from >= to || shares == [0.0; 2] {
                    continue;
                }
                let height = (self.horizon - (from + to) / 2.0) * pixel;
                let level = light.level(far + height * height, far.sqrt());
                let colors = paints.map(|paint| light.shade(paint, level));
                let pixels = &mut self.pixels[from as usize..to.ceil() as usize];
                for (row, pixel) in (from as usize..).zip(pixels) {
                    let rows = to.min(row as f32 + 1.0) - from.max(row as f32);
                    let [left, right] = shares.map(|share| share * rows);
                    *pixel = BLACK
                        | (part(*pixel, 1.0 - left - right)
                            + part(colors[0], left)
                            + part(colors[1], right));
                }
            }
        }
        self.balusters.clear();
    }

    /// The pale frame around the aimed book, when this column goes through it. `book` has the rows of the book, from top to bottom.
    fn frame(&mut self, x: f32, wide: f32, edges: [f32; 4], [above, below]: [f32; 2]) {
        let [left, _, right, _] = edges;
        let border = FRAME_WIDTH * wide;
        if x < left - border || x > right + border {
            return;
        }
        let is_beside = x < left || x > right;
        let [middle, rest] = if is_beside {
            [below, below]
        } else {
            [above, below]
        };
        for [from, to] in [[above - FRAME_WIDTH, middle], [rest, below + FRAME_WIDTH]] {
            self.cover(from, to, |pixels, from, to| {
                fill(pixels, from, to, |_| FRAME)
            });
        }
    }
}

impl Painter for Column<'_> {
    fn baluster(&mut self, at: f32, [low, high]: [f32; 2], aside: f32) {
        for eyes in self.copies([at, at], low, high) {
            let rows = [high, low].map(|height| self.row(height + eyes, at));
            let seen = self
                .open
                .iter()
                .map(|[start, end]| [rows[0].max(*start), rows[1].min(*end)])
                .filter(|[from, to]| from < to);
            self.balusters.extend(seen.map(|seen| Baluster {
                rows,
                seen,
                at,
                aside,
            }));
        }
    }

    fn face(&mut self, at: f32, [low, high]: [f32; 2], plane: f32, spot: [f32; 2]) {
        for eyes in self.copies([at, at], low, high) {
            let [from, to] = [high, low].map(|height| self.row(height + eyes, at));
            let [horizon, tall, map] = [self.horizon, at / self.focal, self.far(at)];
            let light = self.light;
            self.wood(from, to, |row| {
                let far = map + ((horizon - row) * tall).powi(2);
                [spot[0], spot[1], light.level(far, plane)]
            });
        }
    }

    fn floor(&mut self, from: End, to: End) {
        if to.at > from.at {
            self.slope([to, from]);
        }
    }

    fn ceiling(&mut self, from: End, to: End) {
        if to.at > from.at {
            self.slope([from, to]);
        }
    }

    fn wall(&mut self, point: WallPoint) {
        let [x, wide] = [point.u, point.spread / self.focal].map(|part| part * WIDE as f32);
        let bottom = point.bottom() - self.view.height;
        // pixels of the wall count up from the start of the current floor
        let height = |n: i32| bottom + n as f32 / FINE as f32;
        let mut aimed = 0..0;
        if let Some(aim) = self.view.aim.filter(|aim| aim.address.wall == point.wall) {
            let [left, foot, right, top] = aim.edges;
            let floor = (aim.address.floor - self.view.floor) * HIGH as i32;
            let [foot, top] = [foot, top].map(|y| floor + y as i32);
            self.frame(
                x,
                wide,
                aim.edges,
                [top, foot].map(|n| self.row(height(n), point.at)),
            );
            if x >= left && x <= right {
                aimed = foot..top;
            }
        }

        let parts = parts(x, wide);
        let (light, map) = (self.light, self.far(point.at));
        let level =
            |n: i32| light.level(map + (height(n) + 0.5 / FINE as f32).powi(2), point.plane);
        while let Some([start, end]) = self.open.pop() {
            let mut row = start;
            let mut n = (((self.horizon - start) * point.at / self.focal - bottom) * FINE as f32)
                .ceil() as i32
                - 1;
            let (mut now, mut step, mut exact) = (0.0, 0.0, n);
            while row < end {
                if n == exact {
                    // the light is exact at every meter, and goes straight in between
                    exact = n - FINE;
                    now = level(n);
                    step = (level(exact) - now) / FINE as f32;
                }
                let next = self.row(height(n), point.at).min(end).max(row);
                let level = if aimed.contains(&n) {
                    Light::bright(now)
                } else {
                    now
                };
                let (floor, y) = (
                    self.view.floor + n.div_euclid(HIGH as i32),
                    n.rem_euclid(HIGH as i32) as usize,
                );
                let color =
                    |x: usize| light.shade(self.stack.column(floor, point.wall, x)[y], level);
                let color = match parts[..] {
                    [(x, _)] => color(x),
                    _ => {
                        BLACK
                            | parts
                                .iter()
                                .map(|(x, share)| part(color(*x), *share))
                                .sum::<u32>()
                    }
                };
                fill(self.pixels, row, next, |_| color);
                (row, n, now) = (next, n - 1, now + step);
            }
        }
    }

    fn is_done(&self) -> bool {
        self.open.is_empty()
    }
}

/// The pixels of a wall in one column, and the share of each: one or two in front, more when the wall is seen from the side.
/// A column never mixes two bookcases, because they start at different heights.
fn parts(x: f32, wide: f32) -> Vec<(usize, f32)> {
    let case = (WIDE / CASES) as f32;
    let start = (x / case).floor().min(CASES as f32 - 1.0) * case;
    let [left, right] =
        [x - wide / 2.0, x + wide / 2.0].map(|x| x.clamp(start, start + case - 0.001));
    let share = |n: usize| (right.min(n as f32 + 1.0) - left.max(n as f32)) / (right - left);
    (left as usize..=right as usize)
        .map(|n| (n, share(n)))
        .collect()
}

/// Adds paint to some rows. A row that is covered only in part gets this part of the paint, so edges are smooth. `paint` gives
/// the color in the middle of the covered part.
fn fill(pixels: &mut [u32], from: f32, to: f32, paint: impl Fn(f32) -> u32) {
    let (first, last) = (from as usize, to as usize);
    let middle = |from: f32, to: f32| part(paint((from + to) / 2.0), to - from);
    if first == last {
        if let Some(pixel) = pixels.get_mut(first) {
            *pixel += middle(from, to);
        }
        return;
    }
    pixels[first] += middle(from, (first + 1) as f32);
    for (row, pixel) in (first + 1..last).zip(&mut pixels[first + 1..last]) {
        *pixel = paint(row as f32 + 0.5);
    }
    if let Some(pixel) = pixels.get_mut(last) {
        *pixel += middle(last as f32, to);
    }
}

/// A part of a color, without its alpha.
fn part(color: u32, share: f32) -> u32 {
    let share = (share * 256.0 + 0.5) as u32;
    (((color & 0xff_00ff) * share + 0x80_0080) >> 8 & 0xff_00ff)
        | (((color >> 8 & 0xff) * share + 0x80) & 0xff00)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::random::SeededRandom;
    use crate::sight::{Eyes, Hit, Sight, aim};
    use crate::tower::{climb, keep_inside};
    use std::f32::consts::TAU;

    fn random_view(random: &mut SeededRandom) -> View {
        let mut number = |from: f32, to: f32| from + random.share() as f32 * (to - from);
        let place = keep_inside([number(-5.0, 5.0), number(-5.0, 5.0)]);
        let (sin, cos) = number(0.0, TAU).sin_cos();
        View {
            place,
            height: climb(place) + 2.0,
            forward: [cos, sin],
            rise: number(-1.1, 1.1),
            floor: 0,
            aim: None,
        }
    }

    /// Compares pixels with single lines of sight, which know nothing about rows.
    #[test]
    fn picture_shows_what_the_eyes_meet() {
        const SIZE: [usize; 2] = [160, 90];
        let (map, mut light) = (Raycaster::new(), Light::new());
        let mut stack = Stack::new(&mut light);
        let woods = light.number([0; 3], 0.0);
        stack.follow(0, &mut light);
        let light = Light::by_wood(woods);
        let mut random = SeededRandom::new(8);
        let focal = 45.0 / 29_f32.to_radians().tan();
        let mut wrong = vec![];
        for n in 0..30 {
            let view = random_view(&mut random);
            let mut pixels = vec![0; SIZE[0] * SIZE[1]];
            paint(&mut pixels, SIZE, 0..SIZE[0], &view, &map, &stack, &light);
            for (place, pixel) in pixels.iter().enumerate() {
                let (x, y) = (place / 90, place % 90);
                let gray = |right: f32, down: f32| {
                    let up = (45.0 - y as f32 - down) / focal;
                    let mut eyes = Eyes::new(view.height, view.rise + up);
                    map.cast(&view.ray((x as f32 - 80.0 + right) / focal), &mut eyes);
                    let paint = match (eyes.baluster, eyes.sight.hit) {
                        (Some((_, side)), _) => stack.wood.baluster[side],
                        (_, Some(Hit::Wood(_, spot))) => stack.wood.paint(spot),
                        _ => woods,
                    };
                    light.shade(paint, 0.0) & 255
                };
                let shown = pixel & 255;
                // A pixel can mix several paints: more lines find all of them. Two balusters in one pixel are less exact.
                let is_between = |[wide, high, close]: [u32; 3]| {
                    let part = |n: u32, of: u32| (n as f32 + 0.5) / of as f32;
                    let (mut is_above, mut is_below) = (false, false);
                    (0..wide * high).any(|n| {
                        // not in order: neighbours often show the same
                        let n = n * 389 % (wide * high);
                        let gray = gray(part(n % wide, wide), part(n / wide, high));
                        is_above |= shown + close >= gray;
                        is_below |= shown <= gray + close;
                        is_above && is_below
                    })
                };
                if ![[1, 1, 4], [1, 3, 4], [1, 60, 4], [30, 30, 20]]
                    .into_iter()
                    .any(is_between)
                {
                    wrong.push(format!("view {n}, column {x}, row {y}: {shown}"));
                }
            }
        }
        assert!(
            wrong.is_empty(),
            "{}: {:#?}",
            wrong.len(),
            &wrong[..wrong.len().min(20)]
        );
    }

    #[test]
    fn middle_of_the_picture_shows_the_aimed_book() {
        // one column in the middle, and many rows
        const SIZE: [usize; 2] = [3, 720];
        let (map, mut light) = (Raycaster::new(), Light::new());
        let mut stack = Stack::new(&mut light);
        stack.follow(0, &mut light);
        let light = Light::by_number();
        let mut random = SeededRandom::new(4);
        let (mut right, mut aimed) = (0, 0);
        for _ in 0..600 {
            let view = random_view(&mut random);
            let Some(aim) = aim(&map, &view) else {
                continue;
            };
            let [left, foot, end, top] = aim.edges.map(|edge| edge as usize);
            let mut sight = Sight {
                height: view.height,
                rise: view.rise,
                hit: None,
            };
            map.cast(&view.ray(0.0), &mut sight);
            let Some(Hit::Wall(point)) = sight.hit else {
                continue;
            };
            let height = view.height + view.rise * point.at - point.bottom();
            // the eyes can point above a low book
            if !(foot..top).contains(&((height.rem_euclid(FLOOR_HEIGHT) * FINE as f32) as usize)) {
                continue;
            }
            let mut pixels = vec![0; SIZE[0] * SIZE[1]];
            paint(&mut pixels, SIZE, 0..SIZE[0], &view, &map, &stack, &light);
            let shown = (pixels[720 + 360] & 255) as u8;
            let is_paint_of_book = (left..end).any(|x| {
                stack.column(aim.address.floor, aim.address.wall, x)[foot..top].contains(&shown)
            });
            aimed += 1;
            right += usize::from(is_paint_of_book);
        }
        // a bar can be in between, and a column can mix two paints
        assert!(aimed > 200 && right * 5 > aimed * 4, "{right} of {aimed}");
    }

    #[test]
    fn aimed_book_is_brighter() {
        let (map, mut light) = (Raycaster::new(), Light::new());
        let mut stack = Stack::new(&mut light);
        stack.follow(0, &mut light);
        let mut random = SeededRandom::new(6);
        let (mut brighter, mut aimed) = (0, 0);
        for _ in 0..600 {
            let view = random_view(&mut random);
            let aim = aim(&map, &view);
            if aim.is_none() {
                continue;
            }
            let [with, without] = [aim, None].map(|aim| {
                let mut pixels = vec![0; 90];
                paint(
                    &mut pixels,
                    [1, 90],
                    0..1,
                    &View { aim, ..view },
                    &map,
                    &stack,
                    &light,
                );
                pixels[45] & 255
            });
            aimed += 1;
            brighter += usize::from(with > without);
        }
        // the eyes can point above a low book
        assert!(aimed > 200 && brighter * 2 > aimed, "{brighter} of {aimed}");
    }

    #[test]
    fn every_row_gets_paint_exactly_once() {
        const SIZE: [usize; 2] = [160, 90];
        let (map, mut light) = (Raycaster::new(), Light::even(200));
        // the walls are not painted: they have paint 0, which is there
        let stack = Stack::new(&mut light);
        let mut random = SeededRandom::new(3);
        for _ in 0..100 {
            let view = random_view(&mut random);
            let mut pixels = vec![0; SIZE[0] * SIZE[1]];
            paint(&mut pixels, SIZE, 0..SIZE[0], &view, &map, &stack, &light);
            // a row without paint is darker, and a row with too much paint is brighter
            let wrong = pixels
                .iter()
                .position(|pixel| !(196..=204).contains(&(pixel & 255)));
            assert!(
                wrong.is_none(),
                "column {}, row {}: {}",
                wrong.unwrap() / 90,
                wrong.unwrap() % 90,
                pixels[wrong.unwrap()] & 255
            );
        }
    }
}
