//! The screen: what the page must change to show the game.
//!
//! Several copies of the game can play in step. They get the same keys and the same frames, so all of them see the same. Every
//! copy paints only its part of the picture.

use std::mem::replace;
use std::ops::Range;

use crate::game::Game;
use crate::pace::{Meter, Pace};
use crate::picture;
use crate::stack::Stack;
use crate::view::View;

/// A pause between two frames is not a long walk. In seconds.
const LONGEST_STEP: f64 = 0.05;
/// A picture has at most this number of pixels.
const LARGEST: f64 = 4_000_000.0;

pub struct Screen {
    pub game: Game,
    pace: Pace,
    meter: Meter,
    stack: Stack,
    /// Width and height of the window, in pixels of the screen.
    window: [f64; 2],
    time: f64,
    overlay: String,
    /// Which part of the picture this copy paints, and the number of all parts.
    pub part: [usize; 2],
    /// Columns and rows of the whole picture, and the pixels of this part.
    size: [usize; 2],
    pixels: Vec<u32>,
    /// The view in the picture.
    view: Option<View>,
    /// The last frame painted a picture.
    is_painted: bool,
}

/// One frame. It has only the things that changed.
pub struct Frame<'a> {
    pub overlay: Option<&'a str>,
    pub strip: Option<Strip<'a>>,
}

/// Some columns of a picture.
pub struct Strip<'a> {
    pub pixels: &'a [u32],
    pub first_column: usize,
    /// Columns and rows of the whole picture.
    pub size: [usize; 2],
}

impl Screen {
    pub fn new() -> Self {
        Self {
            game: Game::new(),
            pace: Pace::new(),
            meter: Meter::new(),
            stack: Stack::new(),
            window: [0.0; 2],
            time: 0.0,
            overlay: String::new(),
            part: [0, 1],
            size: [0; 2],
            pixels: vec![],
            view: None,
            is_painted: false,
        }
    }

    /// Something happened to a control. The window has `Width` and `Height`, in pixels of the screen. For all others see
    /// `Game::input`.
    pub fn input(&mut self, control: &str, value: f64) {
        match control {
            "Width" => self.window[0] = value,
            "Height" => self.window[1] = value,
            _ => self.game.input(control, value),
        }
    }

    /// Time is in milliseconds.
    pub fn frame(&mut self, time: f64) -> Frame<'_> {
        self.play(time);
        let is_written = self.write();
        self.is_painted = self.paint();
        Frame {
            overlay: is_written.then_some(&self.overlay),
            strip: self.is_painted.then(|| Strip {
                pixels: &self.pixels,
                first_column: self.columns().start,
                size: self.size,
            }),
        }
    }

    fn play(&mut self, time: f64) {
        let ms = time - replace(&mut self.time, time);
        self.meter.count(time);
        if self.is_painted {
            self.pace.add(ms);
        }
        self.game.step((ms / 1000.0).min(LONGEST_STEP) as f32);
    }

    /// Writes the overlay, and tells if it is new.
    fn write(&mut self) -> bool {
        let before = replace(&mut self.overlay, self.game.overlay(self.meter.fps));
        self.overlay != before
    }

    /// Paints this part of the picture when it is a new picture, and tells if it did.
    fn paint(&mut self) -> bool {
        let finest = (self.window[0] * self.window[1] / LARGEST).sqrt().ceil() as usize;
        let coarse = self.pace.coarse.max(finest);
        let size = self.window.map(|side| (side as usize / coarse).max(1));
        let view = self.game.view();
        // an open book covers the picture
        if self.game.is_reading() || (size, Some(view)) == (self.size, self.view) {
            return false;
        }
        (self.size, self.view) = (size, Some(view));
        let columns = self.columns();
        self.pixels.resize(columns.len() * size[1], 0);
        self.stack.follow(view.floor);
        picture::paint(&mut self.pixels, size, columns, &view, &self.stack);
        true
    }

    /// The columns of the picture that this copy paints.
    fn columns(&self) -> Range<usize> {
        let [start, end] = [0, 1].map(|n| self.size[0] * (self.part[0] + n) / self.part[1]);
        start..end
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WINDOW: [f64; 2] = [160.0, 90.0];

    impl Screen {
        fn open(window: [f64; 2]) -> Self {
            let mut screen = Self::new();
            screen.resize(window);
            screen
        }

        fn resize(&mut self, [width, height]: [f64; 2]) {
            self.input("Width", width);
            self.input("Height", height);
        }
    }

    /// A screen that already shows the game.
    fn shown() -> Screen {
        let mut screen = Screen::open(WINDOW);
        screen.frame(16.0);
        screen
    }

    #[test]
    fn first_frame_has_everything() {
        let mut screen = Screen::open(WINDOW);
        let frame = screen.frame(16.0);
        assert!(frame.overlay.unwrap().contains("click to look around"));
        let strip = frame.strip.unwrap();
        assert_eq!((strip.size, strip.first_column), ([160, 90], 0));
        assert_eq!(strip.pixels.len(), 160 * 90);
    }

    #[test]
    fn copies_paint_the_parts_of_one_picture() {
        // more copies than columns in the last window
        let mut copies: Vec<_> = (0..5).map(|_| Screen::new()).collect();
        for (part, copy) in copies.iter_mut().enumerate() {
            copy.part = [part, 5];
        }
        let mut alone = Screen::new();
        for n in 1..40 {
            let window = if n < 38 { WINDOW } else { [3.0, 20.0] };
            let play = |screen: &mut Screen| {
                screen.game.input("Lock", 1.0);
                screen.game.input("KeyW", f64::from(n % 3));
                screen.game.input("MouseX", 60.0);
                screen.resize(window);
                let strip = screen.frame(f64::from(n) * 40.0).strip.unwrap();
                (strip.first_column * strip.size[1], strip.pixels.to_vec())
            };
            let (_, whole) = play(&mut alone);
            let mut end = 0;
            for copy in &mut copies {
                let (start, pixels) = play(copy);
                assert_eq!(start, end);
                end += pixels.len();
                assert!(whole[start..end] == pixels, "frame {n}");
            }
            assert_eq!(end, whole.len());
        }
    }

    #[test]
    fn nothing_changes_when_nobody_moves() {
        let frame = &mut shown();
        let frame = frame.frame(32.0);
        assert!(frame.overlay.is_none() && frame.strip.is_none());
    }

    #[test]
    fn a_step_brings_a_new_picture() {
        let mut screen = shown();
        screen.game.input("KeyW", 1.0);
        assert!(screen.frame(32.0).strip.is_some());
    }

    #[test]
    fn picture_follows_the_window() {
        let mut screen = shown();
        screen.resize([50.0, 30.0]);
        let strip = screen.frame(32.0).strip.unwrap();
        assert_eq!((strip.size, strip.pixels.len()), ([50, 30], 1500));
        screen.resize([0.0, 0.0]);
        let strip = screen.frame(48.0).strip.unwrap();
        assert_eq!((strip.size, strip.pixels.len()), ([1, 1], 1));
    }

    #[test]
    fn meter_counts_the_frames_of_a_second() {
        let mut screen = shown();
        // it counts also when nobody moves
        let meters: Vec<_> = (1..=300)
            .filter_map(|n| {
                screen
                    .frame(16.0 + f64::from(n) * 6.95)
                    .overlay
                    .map(str::to_owned)
            })
            .collect();
        assert!(
            meters[0].contains("<p class=\"meter\">144 fps</p>"),
            "{}",
            meters[0]
        );
        assert_eq!(meters.len(), 1);
    }

    #[test]
    fn very_large_window_gets_larger_pixels() {
        let size = |window: [f64; 2]| Screen::open(window).frame(16.0).strip.unwrap().size;
        assert_eq!(size([1920.0, 1080.0]), [1920, 1080]);
        assert_eq!(size([3840.0, 2160.0]), [1920, 1080]);
    }

    #[test]
    fn slow_machine_gets_larger_pixels() {
        let mut screen = shown();
        screen.game.input("ArrowRight", 1.0);
        let sizes: Vec<_> = (1..15)
            .map(|n| {
                let frame = screen.frame(f64::from(n) * 100.0);
                frame.strip.unwrap().size
            })
            .collect();
        assert!(sizes[0] == [160, 90] && sizes.contains(&[80, 45]));
    }

    #[test]
    fn long_pause_is_one_short_step() {
        let mut screen = shown();
        let [x, y] = screen.game.view().place;
        screen.game.input("KeyW", 1.0);
        screen.frame(60_000.0);
        let after = screen.game.view().place;
        assert!((after[0] - x).hypot(after[1] - y) < 0.2);
    }

    #[test]
    fn open_book_covers_the_picture() {
        let mut screen = shown();
        screen.game.input("Lock", 1.0);
        screen.game.input("Click", 1.0);
        screen.resize([50.0, 30.0]);
        let frame = screen.frame(32.0);
        assert!(frame.overlay.unwrap().contains("<h1>"));
        assert!(frame.strip.is_none());
        screen.game.input("Space", 1.0);
        let frame = screen.frame(48.0);
        assert!(!frame.overlay.unwrap().contains("<h1>"));
        assert_eq!(frame.strip.unwrap().size, [50, 30]);
    }

    #[test]
    fn a_lap_up_shows_new_floors() {
        // the same place two floors higher has other books
        let mut screen = shown();
        let before = screen.pixels.clone();
        screen.game.player.floor += 2;
        screen.frame(32.0);
        let changed = before
            .iter()
            .zip(&screen.pixels)
            .filter(|(a, b)| a != b)
            .count();
        assert!(changed * 4 > before.len(), "{changed}");
    }
}
