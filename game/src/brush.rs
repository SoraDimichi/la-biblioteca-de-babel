//! Paints one line of the picture: everything that one ray meets. A line is a column, or a slanted line in a tilted picture.
//!
//! Things come from near to far. Every thing covers rows that are still open, so every row gets paint once. Only the balusters are
//! thinner than a line: they mix with what is behind them.

use std::ops::Range;

use crate::lens::Lens;
use crate::light::{BLACK, Light};
use crate::raycaster::{End, Painter, Ray, WallPoint, cast};
use crate::shelf::HIGH;
use crate::stack::{SIGHT, Stack};
use crate::tower::{CASE, FINE, FLOOR_HEIGHT};
use crate::view::View;
use crate::wood::BALUSTER;

/// Nothing is visible that is higher above the eyes, or lower below them.
pub const FARTHEST: f32 = SIGHT as f32 * FLOOR_HEIGHT;
/// From the bottom to the top, the picture has this number of exact places and exact values of the light on wood. In between
/// they go straight.
const EXACT: f32 = 64.0;
const PARTS: usize = BALUSTER.len();
/// The frame around the aimed book: its color, and its width in pixels of the screen.
const FRAME: u32 = 0xffcc_f0fc;
const FRAME_WIDTH: f32 = 2.0;

pub struct Brush<'a> {
    view: &'a View,
    stack: &'a Stack,
    lens: &'a Lens,
    ray: Ray,
    /// Meters from the left to the right side of the line, for every meter forward.
    wide: f32,
    pixels: Vec<u32>,
    /// Rows without paint, from top to bottom.
    open: Vec<[f32; 2]>,
    balusters: Vec<Baluster>,
}

/// A baluster covers only a share of every pixel, so it waits until everything behind it has its paint.
struct Baluster {
    /// The heights of its foot and its head above the eyes, and the rows of it that are visible.
    heights: [f32; 2],
    seen: [f32; 2],
    at: f32,
    aside: f32,
}

impl<'a> Brush<'a> {
    pub fn new(view: &'a View, stack: &'a Stack, lens: &'a Lens) -> Self {
        Self {
            view,
            stack,
            lens,
            ray: view.ray(0.0),
            wide: 0.0,
            pixels: vec![BLACK; lens.height],
            open: vec![],
            balusters: vec![],
        }
    }

    /// Paints some rows of a line. Its ray goes `right` meters to the right for every meter forward, and the line is `wide` there.
    pub fn paint(&mut self, right: f32, wide: f32, rows: Range<usize>) -> &[u32] {
        let ray = self.view.ray(right);
        (self.ray, self.wide) = (ray, wide);
        self.pixels[rows.clone()].fill(BLACK);
        self.open.clear();
        self.open.push([rows.start as f32, rows.end as f32]);
        cast(&ray, self);
        self.paint_balusters();
        &self.pixels[rows]
    }

    /// The row that shows a height above the eyes.
    fn row(&self, height: f32, at: f32) -> f32 {
        self.lens.row(height / at.max(1e-3))
    }

    /// Everything repeats with every floor. These are the heights of the copies that can be in sight between two distances,
    /// above the eyes. The light does not reach copies that are too far up or down.
    fn copies(
        &self,
        [near, far]: [f32; 2],
        [a, b]: [f32; 2],
    ) -> impl DoubleEndedIterator<Item = f32> + use<> {
        let top = self.open.first().map_or(0.0, |[top, _]| *top);
        let bottom = self.open.last().map_or(0.0, |[_, bottom]| *bottom);
        let [top, bottom] = [top, bottom].map(|row| {
            let slope = self.lens.slope(row);
            [near, far].map(|at| (slope * at).clamp(-FARTHEST, FARTHEST))
        });
        let eyes = self.view.height;
        let first = ((bottom[0].min(bottom[1]) - a.max(b) + eyes) / FLOOR_HEIGHT).ceil() as i32;
        let last = ((top[0].max(top[1]) - a.min(b) + eyes) / FLOOR_HEIGHT).floor() as i32;
        (first..=last).map(move |n| n as f32 * FLOOR_HEIGHT - eyes)
    }

    /// Closes rows, and paints those that were open.
    fn cover(&mut self, from: f32, to: f32, paint: impl Fn(&mut [u32], f32, f32)) {
        let mut n = self.open.partition_point(|[_, end]| *end <= from);
        while n < self.open.len() && self.open[n][0] < to {
            let [start, end] = self.open[n];
            let [from, to] = [from.max(start), to.min(end)];
            paint(&mut self.pixels, from, to);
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
        let (light, wood) = (&self.stack.light, &self.stack.wood);
        let span = (self.lens.height as f32 / EXACT).ceil();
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

    /// Paints one copy of a floor or a ceiling, which is a slope in general. One end is in the rows above the other one.
    fn slope(&mut self, [above, below]: [End; 2], eyes: f32) {
        let [from, to] = [above, below].map(|end| self.row(end.height + eyes, end.at));
        if from >= to {
            return;
        }
        let [near, far] = if above.at < below.at {
            [above, below]
        } else {
            [below, above]
        };
        let steep = (far.height - near.height) / (far.at - near.at);
        let start = near.height + eyes - steep * near.at;
        let (light, lens, ray) = (&self.stack.light, self.lens, self.ray);
        self.wood(from, to, |row| {
            let at = (start / (lens.slope(row) - steep)).clamp(near.at, far.at);
            let part = (at - near.at) / (far.at - near.at);
            let between = |a: [f32; 2], b: [f32; 2]| [0, 1].map(|n| a[n] + (b[n] - a[n]) * part);
            let ([x, y], lean) = (between(near.spot, far.spot), between(near.lean, far.lean));
            let height = start + steep * at;
            let plane = (lean[0] + height * lean[1]).abs();
            [x, y, light.level(ray.far(at) + height * height, plane)]
        });
    }

    /// Mixes the balusters with what is behind them, from far to near.
    fn paint_balusters(&mut self) {
        let (light, paints) = (&self.stack.light, self.stack.wood.baluster);
        while let Some(baluster) = self.balusters.pop() {
            let Baluster {
                heights: [foot, head],
                seen,
                at,
                aside,
            } = baluster;
            let (pixel, far) = (self.ray.across(at * self.wide), self.ray.far(at));
            let mut below = self.row(foot, at);
            for (n, wide) in (1..).zip(BALUSTER) {
                let mut above = self.row(foot + (head - foot) * n as f32 / PARTS as f32, at);
                if n < PARTS {
                    // the parts change between two rows, so nothing shines through there
                    above = above.round();
                }
                let [from, to] = [above.max(seen[0]), below.min(seen[1])];
                below = above;
                let share = |left: f32, right: f32| {
                    (right.min(pixel / 2.0) - left.max(-pixel / 2.0)).max(0.0) / pixel
                };
                let shares = [share(aside - wide, aside), share(aside, aside + wide)];
                if from >= to || shares == [0.0; 2] {
                    continue;
                }
                let height = self.lens.slope((from + to) / 2.0) * at;
                let level = light.level(far + height * height, far.sqrt());
                let colors = paints.map(|paint| light.shade(paint, level));
                mix(&mut self.pixels, from, to, colors, shares);
            }
        }
    }

    /// Paints the pale frame around the aimed book, when it is on this wall. Gives the pixels of the wall that are the book, counted
    /// up from the start of the current floor.
    fn frame(&mut self, point: &WallPoint) -> Range<i32> {
        let Some(aim) = self.view.aim.filter(|aim| aim.address.wall == point.wall) else {
            return 0..0;
        };
        let [left, foot, right, top] = aim.edges;
        let floor = (aim.address.floor - self.view.floor) * HIGH as i32;
        let book = floor + foot as i32..floor + top as i32;
        let [above, below] = [book.end, book.start].map(|n| {
            let height = point.bottom() - self.view.height + n as f32 / FINE as f32;
            self.row(height, point.at)
        });
        let border = FRAME_WIDTH * point.spread / self.lens.zoom((above + below) / 2.0);
        let mut paint = |from: f32, to: f32| {
            self.cover(from, to, |pixels, from, to| {
                fill(pixels, from, to, |_| FRAME)
            });
        };
        if (left..=right).contains(&point.column) {
            paint(above - FRAME_WIDTH, above);
            paint(below, below + FRAME_WIDTH);
            return book;
        }
        if (left - border..=right + border).contains(&point.column) {
            paint(above - FRAME_WIDTH, below + FRAME_WIDTH);
        }
        0..0
    }
}

impl Painter for Brush<'_> {
    fn face(&mut self, at: f32, heights: [f32; 2], plane: f32, spot: [f32; 2]) {
        for eyes in self.copies([at, at], heights) {
            let [to, from] = heights.map(|height| self.row(height + eyes, at));
            let (light, lens, map) = (&self.stack.light, self.lens, self.ray.far(at));
            self.wood(from, to, |row| {
                let far = map + (lens.slope(row) * at).powi(2);
                [spot[0], spot[1], light.level(far, plane)]
            });
        }
    }

    fn floor(&mut self, from: End, to: End) {
        // the highest copy hides the others
        let copies = self.copies([from.at, to.at], [from.height, to.height]);
        for eyes in copies.rev() {
            self.slope([to, from], eyes);
        }
    }

    fn ceiling(&mut self, from: End, to: End) {
        for eyes in self.copies([from.at, to.at], [from.height, to.height]) {
            self.slope([from, to], eyes);
        }
    }

    fn baluster(&mut self, at: f32, heights: [f32; 2], aside: f32) {
        for eyes in self.copies([at, at], heights) {
            let heights = heights.map(|height| height + eyes);
            let [foot, head] = heights.map(|height| self.row(height, at));
            let seen = self
                .open
                .iter()
                .map(|[start, end]| [head.max(*start), foot.min(*end)])
                .filter(|[from, to]| from < to);
            self.balusters.extend(seen.map(|seen| Baluster {
                heights,
                seen,
                at,
                aside,
            }));
        }
    }

    fn wall(&mut self, point: WallPoint) {
        let aimed = self.frame(&point);
        let parts = parts(&point, point.spread * self.wide);
        // pixels of the wall count up from the start of the current floor
        let bottom = point.bottom() - self.view.height;
        let height = |n: i32| bottom + n as f32 / FINE as f32;
        let (light, map) = (&self.stack.light, self.ray.far(point.at));
        let level =
            |n: i32| light.level(map + (height(n) + 0.5 / FINE as f32).powi(2), point.plane);
        let [highest, lowest] = [FARTHEST, -FARTHEST].map(|height| self.row(height, point.at));
        while let Some([start, end]) = self.open.pop() {
            let [mut row, end] = [start.max(highest), end.min(lowest)];
            let height_at = self.lens.slope(row) * point.at;
            let mut n = ((height_at - bottom) * FINE as f32).ceil() as i32 - 1;
            let (mut now, mut step, mut exact) = (0.0, 0.0, n);
            while row < end {
                if n == exact {
                    // the light is exact at every meter, and goes straight in between
                    exact = n - FINE as i32;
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
                fill(&mut self.pixels, row, next, |_| color);
                (row, n, now) = (next, n - 1, now + step);
            }
        }
    }

    fn is_done(&self) -> bool {
        self.open.is_empty()
    }
}

/// The pixel columns of a wall in one line, and the share of each: one or two in front, more when the wall is seen from the side.
/// A line never mixes two bookcases, because they start at different heights.
fn parts(point: &WallPoint, wide: f32) -> Vec<(usize, f32)> {
    let start = (point.case() * CASE) as f32;
    let [left, right] = [-wide, wide]
        .map(|wide| (point.column + wide / 2.0).clamp(start, start + CASE as f32 - 0.001));
    let share = |n: usize| (right.min(n as f32 + 1.0) - left.max(n as f32)) / (right - left);
    (left as usize..=right as usize)
        .map(|n| (n, share(n)))
        .collect()
}

/// Adds paint to some rows. A row that is covered only in part gets this part of the paint, so edges are smooth. `paint` gives
/// the color in the middle of the covered part.
fn fill(pixels: &mut [u32], from: f32, to: f32, paint: impl Fn(f32) -> u32) {
    let (first, last) = (from as usize, to as usize);
    let middle = |from: f32, to: f32| {
        // neighbours share a border, so all parts of a row add up exactly
        let [start, end] = [from, to].map(|row| (row * 256.0) as u32);
        weigh(paint((from + to) / 2.0), end - start)
    };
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

/// Puts two colors side by side over some rows. Each covers its share of the line, and the rest stays visible.
fn mix(pixels: &mut [u32], from: f32, to: f32, colors: [u32; 2], shares: [f32; 2]) {
    let rows = from as usize..to.ceil() as usize;
    for (row, pixel) in rows.clone().zip(&mut pixels[rows]) {
        let covered = to.min(row as f32 + 1.0) - from.max(row as f32);
        let [left, right] = shares.map(|share| (share * covered * 256.0) as u32);
        *pixel = BLACK
            | (weigh(*pixel, 256 - left - right)
                + weigh(colors[0], left)
                + weigh(colors[1], right));
    }
}

/// A part of a color, without its alpha.
fn part(color: u32, share: f32) -> u32 {
    weigh(color, (share * 256.0 + 0.5) as u32)
}

/// `share` counts parts of 256.
fn weigh(color: u32, share: u32) -> u32 {
    (((color & 0xff_00ff) * share + 0x80_0080) >> 8 & 0xff_00ff)
        | (((color >> 8 & 0xff) * share + 0x80) & 0xff00)
}
