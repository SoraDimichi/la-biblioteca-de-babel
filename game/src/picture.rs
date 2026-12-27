//! Paints the picture, column by column. Things come from near to far. Every thing covers rows that are still open, so every
//! row gets paint once.

use crate::light::Light;
use crate::raycaster::{BAR_HALF, End, Painter, Ray, Raycaster, Surface, WallPoint};
use crate::shelf::{Aim, CASES, HIGH, WIDE};
use crate::stack::Stack;
use crate::tower::FLOOR_HEIGHT;

/// From the bottom to the top of the picture, in degrees.
const FIELD_OF_VIEW: f32 = 58.0;
/// The lamp is this far behind the eyes.
const LAMP: f32 = 0.3;
/// Pixels of a wall in one meter.
const FINE: i32 = 16;
/// Rows between two exact values of the light. In between it goes straight.
const LIGHT_ROWS: f32 = 16.0;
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

/// The pixels of all columns, from left to right. Every column goes from top to bottom.
pub fn paint(
    pixels: &mut [u32],
    [width, height]: [usize; 2],
    view: &View,
    map: &Raycaster,
    stack: &Stack,
    light: &Light,
) {
    let half = height as f32 / 2.0;
    let focal = half / (FIELD_OF_VIEW / 2.0).to_radians().tan();
    let (mut open, mut bars) = (vec![], vec![]);
    for (x, pixels) in pixels.chunks_exact_mut(height).enumerate() {
        pixels.fill(BLACK);
        open.clear();
        open.push([0.0, height as f32]);
        let ray = view.ray((x as f32 + 0.5 - width as f32 / 2.0) / focal);
        let mut column = Column {
            pixels,
            open: &mut open,
            bars: &mut bars,
            view,
            stack,
            light,
            focal,
            horizon: half + focal * view.rise,
            size: 1.0 + ray.right * ray.right,
        };
        map.cast(&ray, &mut column);
        column.paint_bars();
    }
}

struct Column<'a> {
    pixels: &'a mut [u32],
    /// Rows without paint, from top to bottom.
    open: &'a mut Vec<[f32; 2]>,
    bars: &'a mut Vec<Bar>,
    view: &'a View,
    stack: &'a Stack,
    light: &'a Light,
    /// Rows for a height of 1 at a distance of 1.
    focal: f32,
    horizon: f32,
    /// Length of the ray for a distance of 1 along the view, squared.
    size: f32,
}

/// A thin bar covers only a part of a column. It waits until everything behind it has its paint.
struct Bar {
    rows: [f32; 2],
    at: f32,
    share: f32,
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
        let mut n = 0;
        while n < self.open.len() {
            let [start, end] = self.open[n];
            let [from, to] = [from.max(start), to.min(end)];
            if from >= to {
                n += 1;
                continue;
            }
            paint(self.pixels, from, to);
            let rest = [[start, from], [to, end]]
                .into_iter()
                .filter(|[from, to]| from < to);
            let count = self.open.len();
            self.open.splice(n..=n, rest);
            n += self.open.len() + 1 - count;
        }
    }

    /// Paints rows of a surface with one color. `level` gives the light at a row.
    fn plain(&mut self, surface: Surface, from: f32, to: f32, level: impl Fn(f32) -> f32) {
        let colors = self.light.colors(surface as u8);
        self.cover(from, to, |pixels, from, to| {
            let mut from = from;
            let mut start = level(from);
            while from < to {
                let next = (from.floor() + LIGHT_ROWS).min(to);
                let end = level(next);
                let step = (end - start) / (next - from);
                fill(pixels, from, next, |row| {
                    colors[(start + (row as f32 + 0.5 - from) * step) as usize & 1023]
                });
                (from, start) = (next, end);
            }
        });
    }

    /// Rows between two ends of a floor or a ceiling, which is a slope in general.
    fn slope(&mut self, surface: Surface, [above, below]: [End; 2]) {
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
            self.plain(surface, from, to, |row| {
                let at = (-focal * start / (row - horizon)).clamp(near.at, far.at);
                let part = (at - near.at) / (far.at - near.at);
                let height = start + steep * at;
                let lean = [0, 1].map(|n| near.lean[n] + (far.lean[n] - near.lean[n]) * part);
                let far = at * at * size + 2.0 * lamp * at + lamp * lamp + height * height;
                light.level(far, (lean[0] + height * lean[1]).abs())
            });
        }
    }

    fn paint_bars(self) {
        let light = self.light;
        let colors = light.colors(Surface::Bar as u8);
        let bars = std::mem::take(self.bars);
        for Bar {
            rows: [from, to],
            at,
            share,
        } in bars.iter().rev()
        {
            let [horizon, tall] = [self.horizon, at / self.focal];
            let (map, plane) = (self.far(*at), self.far(*at).sqrt());
            let level = |row: f32| light.level(map + ((horizon - row) * tall).powi(2), plane);
            let [start, end] = [level(*from), level(*to)];
            for row in *from as usize..(to.ceil() as usize).min(self.pixels.len()) {
                let part = ((row as f32 + 0.5 - from) / (to - from)).clamp(0.0, 1.0);
                let covered = (to.min(row as f32 + 1.0) - from.max(row as f32)) * share;
                self.pixels[row] = mix(
                    self.pixels[row],
                    colors[(start + (end - start) * part) as usize],
                    covered,
                );
            }
        }
        *self.bars = bars;
        self.bars.clear();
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
    fn face(&mut self, surface: Surface, at: f32, [low, high]: [f32; 2], plane: f32) {
        for eyes in self.copies([at, at], low, high) {
            let [from, to] = [high, low].map(|height| self.row(height + eyes, at));
            let [horizon, tall, map] = [self.horizon, at / self.focal, self.far(at)];
            let light = self.light;
            self.plain(surface, from, to, |row| {
                light.level(map + ((horizon - row) * tall).powi(2), plane)
            });
        }
    }

    fn floor(&mut self, surface: Surface, from: End, to: End) {
        if to.at > from.at {
            self.slope(surface, [to, from]);
        }
    }

    fn ceiling(&mut self, surface: Surface, from: End, to: End) {
        if to.at > from.at {
            self.slope(surface, [from, to]);
        }
    }

    fn bar(&mut self, at: f32, [low, high]: [f32; 2], aside: f32) {
        // half of a column, at this distance
        let half = at / self.focal / 2.0;
        let share = ((aside + BAR_HALF).min(half) - (aside - BAR_HALF).max(-half)) / (2.0 * half);
        if share <= 0.0 {
            return;
        }
        for eyes in self.copies([at, at], low, high) {
            let [from, to] = [high, low].map(|height| self.row(height + eyes, at));
            let seen = self
                .open
                .iter()
                .map(|[start, end]| [from.max(*start), to.min(*end)])
                .filter(|[from, to]| from < to);
            self.bars.extend(seen.map(|rows| Bar { rows, at, share }));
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

/// Adds paint to some rows. A row that is covered only in part gets this part of the paint, so edges are smooth.
fn fill(pixels: &mut [u32], from: f32, to: f32, paint: impl Fn(usize) -> u32) {
    let (first, last) = (from as usize, to as usize);
    if first == last {
        if let Some(pixel) = pixels.get_mut(first) {
            *pixel += part(paint(first), to - from);
        }
        return;
    }
    pixels[first] += part(paint(first), (first + 1) as f32 - from);
    for (row, pixel) in (first + 1..last).zip(&mut pixels[first + 1..last]) {
        *pixel = paint(row);
    }
    if let Some(pixel) = pixels.get_mut(last) {
        *pixel += part(paint(last), to - last as f32);
    }
}

/// A part of a color, without its alpha.
fn part(color: u32, share: f32) -> u32 {
    let share = (share * 256.0 + 0.5) as u32;
    (((color & 0xff_00ff) * share + 0x80_0080) >> 8 & 0xff_00ff)
        | (((color >> 8 & 0xff) * share + 0x80) & 0xff00)
}

fn mix(below: u32, above: u32, share: f32) -> u32 {
    BLACK | (part(below, 1.0 - share) + part(above, share))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::random::SeededRandom;
    use crate::sight::{Hit, Sight, aim};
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

    /// Looks for a bar in one column.
    struct Bars {
        focal: f32,
        is_found: bool,
    }

    impl Painter for Bars {
        fn face(&mut self, _: Surface, _: f32, _: [f32; 2], _: f32) {}
        fn floor(&mut self, _: Surface, _: End, _: End) {}
        fn ceiling(&mut self, _: Surface, _: End, _: End) {}
        fn bar(&mut self, at: f32, _: [f32; 2], aside: f32) {
            self.is_found |= aside.abs() < BAR_HALF + at / self.focal / 2.0;
        }
        fn wall(&mut self, _: WallPoint) {}
        fn is_done(&self) -> bool {
            false
        }
    }

    /// Compares pixels with single lines of sight, which know nothing about rows.
    #[test]
    fn picture_shows_what_the_eyes_meet() {
        const SIZE: [usize; 2] = [160, 90];
        let (map, mut light) = (Raycaster::new(), Light::new());
        let mut stack = Stack::new();
        stack.follow(0, &mut light);
        let light = Light::by_paint();
        let mut random = SeededRandom::new(8);
        let mut seen = 0;
        for _ in 0..60 {
            let view = random_view(&mut random);
            let mut pixels = vec![0; SIZE[0] * SIZE[1]];
            paint(&mut pixels, SIZE, &view, &map, &stack, &light);
            let focal = 45.0 / 29_f32.to_radians().tan();
            for (x, column) in pixels.chunks(90).enumerate() {
                // a bar in this column mixes its paint into the others, and a line of sight does not know bars
                let mut bars = Bars {
                    focal,
                    is_found: false,
                };
                map.cast(&view.ray((x as f32 - 79.5) / focal), &mut bars);
                if bars.is_found {
                    continue;
                }
                for (y, three) in column.windows(3).enumerate() {
                    // an edge mixes two paints
                    let gray = three[1] & 255;
                    if three[0] != three[1] || three[1] != three[2] || gray % 20 != 0 {
                        continue;
                    }
                    let [right, up] = [x as f32 - 79.5, 43.5 - y as f32].map(|part| part / focal);
                    let mut sight = Sight {
                        height: view.height,
                        rise: view.rise + up,
                        hit: None,
                    };
                    map.cast(&view.ray(right), &mut sight);
                    let expected = match sight.hit {
                        Some(Hit::Other(surface, _)) => Light::gray(surface as u8),
                        _ => Light::gray(255),
                    };
                    assert_eq!(gray, expected, "column {x}, row {}", y + 1);
                    seen += 1;
                }
            }
        }
        assert!(seen > 300_000, "{seen}");
    }

    #[test]
    fn middle_of_the_picture_shows_the_aimed_book() {
        // one column in the middle, and many rows
        const SIZE: [usize; 2] = [3, 720];
        let (map, mut light) = (Raycaster::new(), Light::new());
        let mut stack = Stack::new();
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
            paint(&mut pixels, SIZE, &view, &map, &stack, &light);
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
    fn every_row_gets_paint_exactly_once() {
        const SIZE: [usize; 2] = [160, 90];
        let (map, light) = (Raycaster::new(), Light::even(200));
        // plain walls: the paint of a surface that is there
        let stack = Stack::new();
        let mut random = SeededRandom::new(3);
        for _ in 0..100 {
            let view = random_view(&mut random);
            let mut pixels = vec![0; SIZE[0] * SIZE[1]];
            paint(&mut pixels, SIZE, &view, &map, &stack, &light);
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
