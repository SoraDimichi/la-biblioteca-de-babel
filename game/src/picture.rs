//! Paints a picture, line by line: the lens knows the lines, and the brush paints them.

use std::ops::Range;

use crate::brush::Brush;
use crate::lens::{Lens, pack};
use crate::stack::Stack;
use crate::view::View;

/// Paints some columns of a picture, from left to right. Every column goes from top to bottom.
pub fn paint(
    pixels: &mut [u32],
    [width, height]: [usize; 2],
    columns: Range<usize>,
    view: &View,
    stack: &Stack,
) {
    let lens = Lens::new(height, view.pitch);
    let mut brush = Brush::new(view, stack, &lens);
    let [left, right] = [columns.start, columns.end].map(|x| x as f32 - width as f32 / 2.0);
    if !lens.is_tilted() {
        let zoom = lens.zoom(0.0);
        for (n, column) in pixels.chunks_exact_mut(height).enumerate() {
            let right = (left + n as f32 + 0.5) / zoom;
            column.copy_from_slice(brush.paint(right, 1.0 / zoom, 0..height));
        }
        return;
    }
    let mut mixed = vec![0; pixels.len()];
    for slant in lens.slants([left, right]) {
        let line = brush.paint(slant.right, slant.wide, slant.rows.clone());
        slant.mix(line, &mut mixed);
    }
    for (pixel, mixed) in pixels.iter_mut().zip(mixed) {
        *pixel = pack(mixed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::brush::FARTHEST;
    use crate::lens::STEEPEST;
    use crate::light::Light;
    use crate::random::SeededRandom;
    use crate::raycaster::cast;
    use crate::sight::{Eyes, Hit, Sight, aim};
    use crate::tower::{FINE, FLOOR_HEIGHT, keep_inside};
    use std::f32::consts::TAU;

    fn random_view(random: &mut SeededRandom) -> View {
        let mut number = |from: f32, to: f32| from + random.share() as f32 * (to - from);
        let place = keep_inside([number(-5.0, 5.0), number(-5.0, 5.0)]);
        let (sin, cos) = number(0.0, TAU).sin_cos();
        // often steep
        let pitch = number(0.0, TAU).sin() * STEEPEST;
        View::new(place, [cos, sin], pitch, 0)
    }

    /// The pictures of everything around floor 0.
    fn stack() -> Stack {
        let mut stack = Stack::new();
        stack.follow(0);
        stack
    }

    fn painted(size: [usize; 2], view: &View, stack: &Stack) -> Vec<u32> {
        let mut pixels = vec![0; size[0] * size[1]];
        paint(&mut pixels, size, 0..size[0], view, stack);
        pixels
    }

    /// Compares pixels with single lines of sight, which know nothing about rows.
    #[test]
    fn picture_shows_what_the_eyes_meet() {
        // the paints of the wood are different grays, and everything on the walls is almost white
        let mut stack = Stack::new();
        let woods = stack.light.number([0; 3], 0.0);
        stack.follow(0);
        stack.light = Light::by_paint(|paint| paint.min(woods.into()) * 15);
        let mut random = SeededRandom::new(8);
        let mut wrong = vec![];
        for n in 0..40 {
            let view = random_view(&mut random);
            let lens = Lens::new(90, view.pitch);
            let pixels = painted([160, 90], &view, &stack);
            for (place, pixel) in pixels.iter().enumerate() {
                let (x, y) = (place / 90, place % 90);
                // the gray of one line of sight, and how close to it the pixel must be
                let gray = |right: f32, down: f32| {
                    // a slanted line can cover a part of this pixel, and have its middle beside it
                    let right = if lens.is_tilted() {
                        (right - 0.5) * 2.5 + 0.5
                    } else {
                        right
                    };
                    let row = y as f32 + down;
                    let mut eyes = Eyes::new(view.height, lens.slope(row));
                    let right = (x as f32 - 80.0 + right) / lens.zoom(y as f32 + 0.5);
                    cast(&view.ray(right), &mut eyes);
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
                    (stack.light.shade(paint, 0.0) & 255, close)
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
        let mut stack = stack();
        stack.light = Light::by_paint(|paint| paint);
        let mut random = SeededRandom::new(4);
        let (mut right, mut aimed) = (0, 0);
        for _ in 0..800 {
            let view = random_view(&mut random);
            let Some(aim) = aim(&view) else {
                continue;
            };
            let [left, foot, end, top] = aim.edges.map(|edge| edge as usize);
            let mut sight = Sight::new(view.height, view.rise());
            cast(&view.ray(0.0), &mut sight);
            let Some(Hit::Wall(point)) = &sight.hit else {
                continue;
            };
            let height = sight.height_at(point.at) - point.bottom();
            // the eyes can point above a low book
            if !(foot..top).contains(&((height.rem_euclid(FLOOR_HEIGHT) * FINE as f32) as usize)) {
                continue;
            }
            // one column in the middle, and many rows
            let pixels = painted([3, 720], &view, &stack);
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
        let stack = stack();
        let mut random = SeededRandom::new(6);
        let (mut brighter, mut aimed) = (0, 0);
        for _ in 0..600 {
            let view = random_view(&mut random);
            let aim = aim(&view);
            if aim.is_none() {
                continue;
            }
            let [with, without] =
                [aim, None].map(|aim| painted([1, 90], &View { aim, ..view }, &stack)[45] & 255);
            aimed += 1;
            brighter += usize::from(with > without);
        }
        // the eyes can point above a low book
        assert!(aimed > 200 && brighter * 2 > aimed, "{brighter} of {aimed}");
    }

    #[test]
    fn every_row_gets_paint_exactly_once() {
        // the walls are not painted: they have paint 0, which is there
        let mut stack = Stack::new();
        stack.light = Light::by_paint(|_| 200);
        let mut random = SeededRandom::new(3);
        for _ in 0..100 {
            let view = random_view(&mut random);
            let pixels = painted([160, 90], &view, &stack);
            // A row without paint is darker, and a row with too much paint is brighter. Many small parts can round up a little. Only
            // places far up and down stay dark.
            let lens = Lens::new(90, view.pitch);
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
