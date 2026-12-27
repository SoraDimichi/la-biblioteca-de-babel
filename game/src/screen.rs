//! The screen: what the page must change to show the game.

use crate::game::Game;
use crate::light::Light;
use crate::pace::{Meter, Pace};
use crate::picture::{self, View};
use crate::stack::Stack;

/// A pause between two frames is not a long walk. In seconds.
const LONGEST_STEP: f64 = 0.05;
/// A picture has at most this number of pixels.
const LARGEST: f64 = 4_000_000.0;

pub struct Screen {
    pub game: Game,
    pace: Pace,
    meter: Meter,
    stack: Stack,
    light: Light,
    time: f64,
    overlay: String,
    /// Columns and rows of the picture, and its pixels.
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
    pub size: Option<[usize; 2]>,
    pub pixels: Option<&'a [u32]>,
}

impl Screen {
    pub fn new() -> Self {
        let mut light = Light::new();
        Self {
            game: Game::new(),
            pace: Pace::new(),
            meter: Meter::new(),
            stack: Stack::new(&mut light),
            light,
            time: 0.0,
            overlay: String::new(),
            size: [0; 2],
            pixels: vec![],
            view: None,
            is_painted: false,
        }
    }

    /// Time is in milliseconds, and the window is in pixels of the screen.
    pub fn frame(&mut self, time: f64, window: [f64; 2]) -> Frame<'_> {
        self.meter.count(time);
        let ms = time - self.time;
        self.time = time;
        if self.is_painted {
            self.pace.add(ms);
        }
        self.is_painted = false;
        self.game.step((ms / 1000.0).min(LONGEST_STEP) as f32);

        let finest = (window[0] * window[1] / LARGEST).sqrt().ceil() as usize;
        let coarse = self.pace.coarse.max(finest);
        let html = self.game.overlay(self.meter.fps);
        let is_new = html != self.overlay;
        self.overlay = html;
        let overlay = is_new.then_some(self.overlay.as_str());
        // an open book covers the picture
        if self.game.is_reading() {
            return Frame {
                overlay,
                size: None,
                pixels: None,
            };
        }

        let size = window.map(|side| (side as usize / coarse).max(1));
        let is_resized = size != self.size;
        let view = self.game.view();
        if is_resized || self.view != Some(view) {
            self.pixels.resize(size[0] * size[1], 0);
            self.stack.follow(view.floor, &mut self.light);
            picture::paint(
                &mut self.pixels,
                size,
                &view,
                &self.game.map,
                &self.stack,
                &self.light,
            );
            (self.size, self.view, self.is_painted) = (size, Some(view), true);
            return Frame {
                overlay,
                size: is_resized.then_some(size),
                pixels: Some(&self.pixels),
            };
        }
        Frame {
            overlay,
            size: None,
            pixels: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WINDOW: [f64; 2] = [160.0, 90.0];

    /// A screen that already shows the game.
    fn shown() -> Screen {
        let mut screen = Screen::new();
        screen.frame(16.0, WINDOW);
        screen
    }

    #[test]
    fn first_frame_has_everything() {
        let mut screen = Screen::new();
        let frame = screen.frame(16.0, WINDOW);
        assert!(frame.overlay.unwrap().contains("click to look around"));
        assert_eq!(frame.size, Some([160, 90]));
        assert_eq!(frame.pixels.unwrap().len(), 160 * 90);
    }

    #[test]
    fn nothing_changes_when_nobody_moves() {
        let frame = &mut shown();
        let frame = frame.frame(32.0, WINDOW);
        assert!(frame.overlay.is_none() && frame.size.is_none() && frame.pixels.is_none());
    }

    #[test]
    fn a_step_brings_a_new_picture() {
        let mut screen = shown();
        screen.game.input("KeyW", 1.0);
        let frame = screen.frame(32.0, WINDOW);
        assert!(frame.pixels.is_some() && frame.size.is_none());
    }

    #[test]
    fn picture_follows_the_window() {
        let mut screen = shown();
        let frame = screen.frame(32.0, [50.0, 30.0]);
        assert_eq!(
            (frame.size, frame.pixels.map(<[u32]>::len)),
            (Some([50, 30]), Some(1500))
        );
        assert_eq!(screen.frame(48.0, [0.0, 0.0]).size, Some([1, 1]));
    }

    #[test]
    fn meter_counts_the_frames_of_a_second() {
        let mut screen = shown();
        // it counts also when nobody moves
        let meters: Vec<_> = (1..=300)
            .filter_map(|n| {
                screen
                    .frame(16.0 + f64::from(n) * 6.95, WINDOW)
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
        let size = |window: [f64; 2]| Screen::new().frame(16.0, window).size;
        assert_eq!(size([1920.0, 1080.0]), Some([1920, 1080]));
        assert_eq!(size([3840.0, 2160.0]), Some([1920, 1080]));
    }

    #[test]
    fn slow_machine_gets_larger_pixels() {
        let mut screen = shown();
        screen.game.input("ArrowRight", 1.0);
        let sizes: Vec<_> = (1..15)
            .filter_map(|n| screen.frame(f64::from(n) * 100.0, WINDOW).size)
            .collect();
        assert_eq!(sizes[0], [80, 45]);
    }

    #[test]
    fn long_pause_is_one_short_step() {
        let mut screen = shown();
        let [x, y] = screen.game.view().place;
        screen.game.input("KeyW", 1.0);
        screen.frame(60_000.0, WINDOW);
        let after = screen.game.view().place;
        assert!((after[0] - x).hypot(after[1] - y) < 0.2);
    }

    #[test]
    fn open_book_covers_the_picture() {
        let mut screen = shown();
        screen.game.input("Lock", 1.0);
        screen.game.input("Click", 1.0);
        let frame = screen.frame(32.0, [50.0, 30.0]);
        assert!(frame.overlay.unwrap().contains("<h1>"));
        assert!(frame.pixels.is_none() && frame.size.is_none());
        screen.game.input("Space", 1.0);
        let frame = screen.frame(48.0, [50.0, 30.0]);
        assert!(!frame.overlay.unwrap().contains("<h1>"));
        assert!(frame.pixels.is_some() && frame.size.is_some());
    }

    #[test]
    fn a_lap_up_shows_new_floors() {
        // the same place two floors higher has other books
        let mut screen = shown();
        let before = screen.pixels.clone();
        screen.game.player.floor += 2;
        screen.frame(32.0, WINDOW);
        let changed = before
            .iter()
            .zip(&screen.pixels)
            .filter(|(a, b)| a != b)
            .count();
        assert!(changed * 4 > before.len(), "{changed}");
    }
}
