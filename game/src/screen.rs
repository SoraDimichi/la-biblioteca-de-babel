//! The screen: what the page must change to show the game.

use crate::game::Game;
use crate::stack::Stack;
use crate::view::View;

pub struct Screen {
    pub game: Game,
    stack: Stack,
    overlay: String,
    size: [u32; 2],
}

/// One frame. It has only the things that are not on the screen yet.
pub struct Frame<'a> {
    pub overlay: Option<&'a str>,
    pub size: Option<[u32; 2]>,
    /// The number of the first new picture, and the pixels of all new pictures.
    pub pictures: Option<(usize, &'a [u8])>,
    /// An open book covers the picture, so there is no view.
    pub view: Option<View>,
}

impl Screen {
    pub fn new() -> Self {
        Self {
            game: Game::new(),
            stack: Stack::new(),
            overlay: String::new(),
            size: [0; 2],
        }
    }

    /// The graphics card is new and empty.
    pub fn forget_pictures(&mut self) {
        self.stack = Stack::new();
        self.size = [0; 2];
    }

    /// Time is in milliseconds, the window is in CSS pixels, and `density` is the number of screen pixels in one of them.
    pub fn frame(&mut self, time: f64, window: [f64; 2], density: f64) -> Frame<'_> {
        self.game.step(time);
        let html = self.game.overlay();
        let is_new = html != self.overlay;
        self.overlay = html;
        let overlay = is_new.then_some(self.overlay.as_str());
        if self.game.is_reading() {
            return Frame {
                overlay,
                size: None,
                pictures: None,
                view: None,
            };
        }
        let scale = density.min(2.0) * self.game.pace.scale;
        let size = window.map(|side| (side * scale).round().max(1.0) as u32);
        let is_resized = size != self.size;
        self.size = size;
        Frame {
            overlay,
            size: is_resized.then_some(size),
            pictures: self.stack.follow(self.game.player.floor),
            view: Some(self.game.view(window[0] / window[1])),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shelf::{WALL_BYTES, WALLS, paint_floor};
    use crate::tower::LAP_FLOORS;

    const WINDOW: [f64; 2] = [800.0, 600.0];

    /// Follows the stairs up for one frame, with the keys and the mouse.
    fn climb(game: &mut Game) {
        let [x, y, _] = game.player.eye();
        let [_, _, [to_x, to_y, _]] = game.player.axes();
        let to_the_wall = (to_x * x + to_y * y) / (x.hypot(y) * to_x.hypot(to_y));
        game.input("MouseX", to_the_wall.asin() * 400.0);
        game.input("KeyW", 1.0);
    }

    /// A screen that already shows the game.
    fn shown() -> Screen {
        let mut screen = Screen::new();
        screen.frame(16.0, WINDOW, 1.0);
        screen
    }

    #[test]
    fn first_frame_has_everything() {
        let mut screen = Screen::new();
        let frame = screen.frame(16.0, WINDOW, 1.0);
        assert!(frame.overlay.unwrap().contains("click to look around"));
        assert_eq!(frame.size, Some([800, 600]));
        assert_eq!(
            frame.pictures.map(|(first, pixels)| (first, pixels.len())),
            Some((0, 21 * WALLS * WALL_BYTES))
        );
        assert!(frame.view.is_some());
    }

    #[test]
    fn next_frame_has_only_the_view() {
        let mut screen = shown();
        let frame = screen.frame(32.0, WINDOW, 1.0);
        assert!(
            frame.overlay.is_none()
                && frame.size.is_none()
                && frame.pictures.is_none()
                && frame.view.is_some()
        );
    }

    #[test]
    fn picture_follows_the_window_and_the_density_of_the_screen() {
        let mut screen = shown();
        assert_eq!(
            screen.frame(32.0, [500.0, 300.0], 1.0).size,
            Some([500, 300])
        );
        assert_eq!(
            screen.frame(48.0, [500.0, 300.0], 1.5).size,
            Some([750, 450])
        );
        assert_eq!(
            screen.frame(64.0, [500.0, 300.0], 3.0).size,
            Some([1000, 600])
        );
        assert_eq!(screen.frame(80.0, [0.0, 0.0], 1.0).size, Some([1, 1]));
    }

    #[test]
    fn slow_machine_gets_a_smaller_picture() {
        let mut screen = shown();
        let sizes: Vec<_> = (1..30)
            .filter_map(|n| screen.frame(f64::from(n) * 100.0, WINDOW, 1.0).size)
            .collect();
        assert!(sizes[0][0] < 400 && sizes[0][1] < 300, "{sizes:?}");
    }

    #[test]
    fn a_lap_up_brings_the_books_of_the_new_floors() {
        let mut screen = shown();
        let mut shown_pictures = vec![0; 21 * WALLS * WALL_BYTES];
        let mut keep = |frame: Frame| {
            if let Some((first, pixels)) = frame.pictures {
                shown_pictures[first * WALL_BYTES..][..pixels.len()].copy_from_slice(pixels);
            }
        };
        screen.forget_pictures();
        keep(screen.frame(32.0, WINDOW, 1.0));
        let mut time = 32.0;
        screen.game.input("Lock", 1.0);
        while screen.game.player.floor < LAP_FLOORS as i32 {
            climb(&mut screen.game);
            time += 50.0;
            keep(screen.frame(time, WINDOW, 1.0));
        }
        // the card must have the picture of the wall next to the person, at the place that the shaders use
        let floor = screen.game.player.floor;
        let mut expected = vec![0; WALLS * WALL_BYTES];
        paint_floor(floor, &mut expected);
        let base = screen.frame(time + 16.0, WINDOW, 1.0).view.unwrap().base as usize;
        assert!(shown_pictures[base * WALLS * WALL_BYTES..][..expected.len()] == expected);
    }

    #[test]
    fn open_book_covers_the_picture() {
        let mut screen = shown();
        screen.game.input("Lock", 1.0);
        screen.game.input("Click", 1.0);
        let frame = screen.frame(32.0, [500.0, 300.0], 1.0);
        assert!(frame.overlay.unwrap().contains("<h1>"));
        assert!(frame.view.is_none() && frame.size.is_none());
        screen.game.input("Space", 1.0);
        let frame = screen.frame(48.0, [500.0, 300.0], 1.0);
        assert!(!frame.overlay.unwrap().contains("<h1>"));
        assert!(frame.view.is_some() && frame.size.is_some());
    }

    #[test]
    fn new_graphics_card_gets_all_pictures_again() {
        let mut screen = shown();
        screen.forget_pictures();
        let frame = screen.frame(32.0, WINDOW, 1.0);
        assert_eq!(frame.size, Some([800, 600]));
        assert_eq!(
            frame.pictures.map(|(first, pixels)| (first, pixels.len())),
            Some((0, 21 * WALLS * WALL_BYTES))
        );
        assert!(frame.overlay.is_none());
    }
}
