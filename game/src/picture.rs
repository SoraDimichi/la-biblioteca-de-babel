//! Paints the picture, column by column. In a tilted picture, slanted lines take the place of the columns. Things come from near to far. Every thing covers rows that are still open, so every
//! row gets paint once. Only the balusters are thinner than a column: they mix with what is behind them.

use std::ops::Range;

use crate::lens::Lens;
use crate::light::Light;
use crate::raycaster::{End, Painter, Ray, Raycaster, WallPoint};
use crate::shelf::{Aim, CASES, HIGH, WIDE};
use crate::stack::{SIGHT, Stack};
use crate::tower::FLOOR_HEIGHT;
use crate::wood::BALUSTER;

/// The lamp is this far behind the eyes.
const LAMP: f32 = 0.3;
/// Pixels of a wall in one meter.
const FINE: i32 = 16;
/// From the bottom to the top, the picture has this number of exact places and exact values of the light on wood. In between
/// they go straight.
const EXACT: f32 = 64.0;
const PARTS: usize = BALUSTER.len();
/// One ray paints a line of this width into a tilted picture, in columns. Wider lines have rough edges.
const LINE: f32 = 1.5;
/// Nothing is visible that is higher above the eyes, or lower below them.
const FARTHEST: f32 = SIGHT as f32 * FLOOR_HEIGHT;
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
    /// The angle of the eyes, in radians. It is positive when they look up.
    pub pitch: f32,
    pub floor: i32,
    pub aim: Option<Aim>,
}

impl View {
    /// How much the middle of the view rises for every meter forward.
    pub fn rise(&self) -> f32 {
        self.pitch.tan()
    }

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
    let lens = Lens::new(height, view.pitch);
    let (mut open, mut balusters) = (vec![], vec![]);
    // one ray: it goes `right` meters to the right for every meter forward, and what it paints is `wide`
    let mut paint_line = |pixels: &mut [u32], rows: Range<usize>, right: f32, wide: f32| {
        pixels[rows.clone()].fill(BLACK);
        open.clear();
        open.push([rows.start as f32, rows.end as f32]);
        let mut column = Column {
            pixels,
            open: &mut open,
            balusters: &mut balusters,
            view,
            stack,
            light,
            lens: &lens,
            wide,
            size: 1.0 + right * right,
            span: (height as f32 / EXACT).ceil(),
        };
        map.cast(&view.ray(right), &mut column);
        column.paint_balusters();
    };

    let [left, right] = [columns.start, columns.end].map(|x| x as f32 - width as f32 / 2.0);
    let [top, bottom] = [0.0, height as f32].map(|row| lens.zoom(row));
    if !lens.is_tilted() {
        for (n, pixels) in pixels.chunks_exact_mut(height).enumerate() {
            let right = (left + n as f32 + 0.5) / top;
            paint_line(pixels, 0..height, right, 1.0 / top);
        }
        return;
    }

    // Upright lines run together, so every ray paints a slanted line. `LINE` is its width at its widest place in this part of the
    // picture.
    let mut line = vec![BLACK; height];
    let mut mixed = vec![0; pixels.len()];
    let [least, most] = [top.min(bottom), top.max(bottom)];
    let mut from = left / if left < 0.0 { least } else { most };
    let last = right / if right > 0.0 { least } else { most };
    while from < last {
        let wide = LINE * (from / if from > 0.0 { right } else { left }).max(1.0 / most);
        let slant = Slant {
            edges: [from, from + wide],
            top,
            step: (bottom - top) / height as f32,
            left,
        };
        let rows = slant.rows(right, height);
        if !rows.is_empty() {
            paint_line(&mut line, rows.clone(), from + wide / 2.0, wide);
            slant.mix(&line, rows, &mut mixed, height);
        }
        from += wide;
    }
    for (pixel, mixed) in pixels.iter_mut().zip(mixed) {
        *pixel = pack(mixed);
    }
}

/// A line that one ray paints into a tilted picture. Its two edges are straight: both move evenly from row to row.
struct Slant {
    /// Meters to the right for every meter forward.
    edges: [f32; 2],
    /// `Lens::zoom` at the top of the picture, and how much it changes from row to row.
    top: f32,
    step: f32,
    /// The first column of this part of the picture, from the middle of the whole picture.
    left: f32,
}

impl Slant {
    /// The rows where this line is in the part of the picture that ends at the column `right`.
    fn rows(&self, right: f32, height: usize) -> Range<usize> {
        let [from, to] = self.edges;
        let [mut start, mut end] = [0.0, height as f32];
        // it has to end after the left side, and to start before the right side
        for (first, step) in [
            (to * self.top - self.left, to * self.step),
            (right - from * self.top, -from * self.step),
        ] {
            let border = -first / step;
            if step > 0.0 {
                start = border.max(start);
            } else if step < 0.0 {
                end = border.min(end);
            }
        }
        start as usize..end.ceil() as usize
    }

    /// Adds the line to the picture. Two neighbours share an edge, so all lines together cover every pixel exactly once.
    fn mix(&self, line: &[u32], rows: Range<usize>, mixed: &mut [u64], height: usize) {
        // columns from the left side, in parts of 65536
        let edges = self.edges.map(|edge| {
            let start = edge * (self.top + self.step / 2.0) - self.left;
            [start, edge * self.step].map(|part| (part * 65536.0) as i64)
        });
        let last = (mixed.len() / height * 256) as i64;
        for row in rows {
            let [mut from, to] =
                edges.map(|[start, step]| ((start + step * row as i64) >> 8).clamp(0, last));
            let color = unpack(line[row]);
            while from < to {
                let column = from >> 8;
                let next = ((column + 1) << 8).min(to);
                mixed[column as usize * height + row] += color * (next - from) as u64;
                from = next;
            }
        }
    }
}

/// A color with more room for red, green and blue: 256 parts of it add up exactly.
fn unpack(color: u32) -> u64 {
    let color = u64::from(color);
    color & 0xff | (color & 0xff00) << 8 | (color & 0xff_0000) << 16
}

fn pack(mixed: u64) -> u32 {
    let mixed = (mixed + 0x80_0080_0080) >> 8;
    BLACK | (mixed & 0xff | mixed >> 8 & 0xff00 | mixed >> 16 & 0xff_0000) as u32
}

struct Column<'a> {
    pixels: &'a mut [u32],
    /// Rows without paint, from top to bottom.
    open: &'a mut Vec<[f32; 2]>,
    balusters: &'a mut Vec<Baluster>,
    view: &'a View,
    stack: &'a Stack,
    light: &'a Light,
    lens: &'a Lens,
    /// Meters from the left to the right side of what this ray paints, for every meter forward.
    wide: f32,
    /// Length of the ray for a distance of 1 along the view, squared.
    size: f32,
    /// Rows between two exact values.
    span: f32,
}

/// A baluster covers only a share of every pixel, so it waits until everything behind it has its paint.
struct Baluster {
    /// The heights of its foot and its head above the eyes, and the rows of it that are visible.
    heights: [f32; 2],
    seen: [f32; 2],
    at: f32,
    aside: f32,
}

impl Column<'_> {
    /// The row that shows a height above the eyes.
    fn row(&self, height: f32, at: f32) -> f32 {
        self.lens.row(height / at.max(1e-3))
    }

    /// From the lamp to a place on the ray, over the map, squared.
    fn far(&self, at: f32) -> f32 {
        at * at * self.size + 2.0 * LAMP * at + LAMP * LAMP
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
        let (lens, light) = (self.lens, self.light);
        let [size, lamp] = [self.size, LAMP];
        self.wood(from, to, |row| {
            let at = (start / (lens.slope(row) - steep)).clamp(near.at, far.at);
            let part = (at - near.at) / (far.at - near.at);
            let between = |a: [f32; 2], b: [f32; 2]| [0, 1].map(|n| a[n] + (b[n] - a[n]) * part);
            let ([x, y], lean) = (between(near.spot, far.spot), between(near.lean, far.lean));
            let height = start + steep * at;
            let far = at * at * size + 2.0 * lamp * at + lamp * lamp + height * height;
            [x, y, light.level(far, (lean[0] + height * lean[1]).abs())]
        });
    }

    fn paint_balusters(self) {
        let (light, paints) = (self.light, self.stack.wood.baluster);
        for baluster in self.balusters.iter().rev() {
            let Baluster {
                heights: [foot, head],
                seen,
                at,
                aside,
            } = *baluster;
            let (pixel, far) = (at * self.wide / self.size.sqrt(), self.far(at));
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
                let pixels = &mut self.pixels[from as usize..to.ceil() as usize];
                for (row, pixel) in (from as usize..).zip(pixels) {
                    let rows = to.min(row as f32 + 1.0) - from.max(row as f32);
                    let [left, right] = shares.map(|share| (share * rows * 256.0) as u32);
                    *pixel = BLACK
                        | (weigh(*pixel, 256 - left - right)
                            + weigh(colors[0], left)
                            + weigh(colors[1], right));
                }
            }
        }
        self.balusters.clear();
    }

    /// The pale frame around the aimed book, when this column goes through it. `book` has the rows of the book, from top to bottom.
    /// `spread` is the part of the wall in this column, for every meter that the column is wide.
    fn frame(&mut self, x: f32, spread: f32, edges: [f32; 4], [above, below]: [f32; 2]) {
        let [left, _, right, _] = edges;
        let border = FRAME_WIDTH * spread / self.lens.zoom((above + below) / 2.0);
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

    fn face(&mut self, at: f32, heights: [f32; 2], plane: f32, spot: [f32; 2]) {
        for eyes in self.copies([at, at], heights) {
            let [to, from] = heights.map(|height| self.row(height + eyes, at));
            let (lens, light, map) = (self.lens, self.light, self.far(at));
            self.wood(from, to, |row| {
                let far = map + (lens.slope(row) * at).powi(2);
                [spot[0], spot[1], light.level(far, plane)]
            });
        }
    }

    fn floor(&mut self, from: End, to: End) {
        if to.at > from.at {
            // the highest one hides the others
            for eyes in self
                .copies([from.at, to.at], [from.height, to.height])
                .rev()
            {
                self.slope([to, from], eyes);
            }
        }
    }

    fn ceiling(&mut self, from: End, to: End) {
        if to.at > from.at {
            for eyes in self.copies([from.at, to.at], [from.height, to.height]) {
                self.slope([from, to], eyes);
            }
        }
    }

    fn wall(&mut self, point: WallPoint) {
        let [x, spread] = [point.u, point.spread].map(|part| part * WIDE as f32);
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
                spread,
                aim.edges,
                [top, foot].map(|n| self.row(height(n), point.at)),
            );
            if x >= left && x <= right {
                aimed = foot..top;
            }
        }

        let parts = parts(x, spread * self.wide);
        let (light, map) = (self.light, self.far(point.at));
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

/// A part of a color, without its alpha.
fn part(color: u32, share: f32) -> u32 {
    weigh(color, (share * 256.0 + 0.5) as u32)
}

/// `share` counts parts of 256.
fn weigh(color: u32, share: u32) -> u32 {
    (((color & 0xff_00ff) * share + 0x80_0080) >> 8 & 0xff_00ff)
        | (((color >> 8 & 0xff) * share + 0x80) & 0xff00)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lens::STEEPEST;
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
            // often steep
            pitch: number(0.0, TAU).sin() * STEEPEST,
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
        let mut wrong = vec![];
        for n in 0..40 {
            let view = random_view(&mut random);
            let lens = Lens::new(SIZE[1], view.pitch);
            let mut pixels = vec![0; SIZE[0] * SIZE[1]];
            paint(&mut pixels, SIZE, 0..SIZE[0], &view, &map, &stack, &light);
            for (place, pixel) in pixels.iter().enumerate() {
                let (x, y) = (place / 90, place % 90);
                // the gray of one line of sight, and how close to it the pixel must be
                let gray = |right: f32, down: f32| {
                    // a slanted line can cover a part of this pixel, and have its middle beside it
                    let right = if lens.is_tilted() {
                        (right - 0.5) * (1.0 + LINE) + 0.5
                    } else {
                        right
                    };
                    let row = y as f32 + down;
                    let mut eyes = Eyes::new(view.height, lens.slope(row));
                    let right = (x as f32 - 80.0 + right) / lens.zoom(y as f32 + 0.5);
                    map.cast(&view.ray(right), &mut eyes);
                    let (at, paint) = match (eyes.baluster, eyes.sight.hit) {
                        (Some((at, side)), _) => (at, stack.wood.baluster[side]),
                        (_, Some(Hit::Wood(at, spot))) => (at, stack.wood.paint(spot)),
                        (_, Some(Hit::Wall(point))) => (point.at, woods),
                        _ => panic!("a ray left the tower"),
                    };
                    if (at * lens.slope(row)).abs() > FARTHEST {
                        return (0, 10);
                    }
                    // two balusters in one pixel are less exact
                    let close = if eyes.baluster.is_some() { 30 } else { 10 };
                    (light.shade(paint, 0.0) & 255, close)
                };
                let shown = pixel & 255;
                // a pixel can mix several paints: more lines find all of them
                let is_between = |[wide, high]: [u32; 2]| {
                    let part = |n: u32, of: u32| (n as f32 + 0.5) / of as f32;
                    let (mut is_above, mut is_below) = (false, false);
                    (0..wide * high).any(|n| {
                        // not in order: neighbours often show the same
                        let n = n * 389 % (wide * high);
                        let (gray, close) = gray(part(n % wide, wide), part(n / wide, high));
                        is_above |= shown + close >= gray;
                        is_below |= shown <= gray + close;
                        is_above && is_below
                    })
                };
                if ![[1, 1], [1, 3], [1, 60], [30, 30]]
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
        for _ in 0..800 {
            let view = random_view(&mut random);
            let Some(aim) = aim(&map, &view) else {
                continue;
            };
            let [left, foot, end, top] = aim.edges.map(|edge| edge as usize);
            let mut sight = Sight {
                height: view.height,
                rise: view.rise(),
                hit: None,
            };
            map.cast(&view.ray(0.0), &mut sight);
            let Some(Hit::Wall(point)) = sight.hit else {
                continue;
            };
            let height = view.height + view.rise() * point.at - point.bottom();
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
            // A row without paint is darker, and a row with too much paint is brighter. Many small parts can round up a little. Only
            // places far up and down stay dark.
            let lens = Lens::new(SIZE[1], view.pitch);
            let least = |row: usize| {
                let is_far = lens.slope(row as f32 + 0.5).abs() * 11.0 > FARTHEST;
                if is_far { 0 } else { 194 }
            };
            let wrong = pixels
                .iter()
                .enumerate()
                .position(|(n, pixel)| !(least(n % 90)..=206).contains(&(pixel & 255)));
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
