//! The game: what a person does, sees and reads. Nothing here knows about the browser.

use crate::address::Address;
use crate::overlay;
use crate::pace::Pace;
use crate::player::Player;
use crate::shelf::{Aim, book_at};
use crate::text::PAGES;
use crate::tower::{self, Vertex};
use crate::view::View;

/// Radians per pixel of the mouse, and per second with an arrow key.
const MOUSE_TURN: f64 = 0.0025;
const KEY_TURN: f64 = 2.0;
/// Steps to the side are slower than steps forward.
const SIDE_STEP: f64 = 0.7;
const LONGEST_STEP: f64 = 0.05;

pub struct Game {
    pub mesh: Vec<Vertex>,
    pub player: Player,
    pub pace: Pace,
    aim: Option<Aim>,
    open: Option<Book>,
    held: Vec<String>,
    is_caught: bool,
    is_measured: bool,
    time: f64,
}

struct Book {
    address: Address,
    /// Left page, from 0.
    left: usize,
}

impl Game {
    pub fn new() -> Self {
        Self {
            mesh: tower::mesh(),
            player: Player::new(),
            pace: Pace::new(),
            aim: None,
            open: None,
            held: vec![],
            is_caught: false,
            is_measured: false,
            time: 0.0,
        }
    }

    /// Something happened to a control:
    /// - a key, by its `KeyboardEvent.code`: 1 is down, 0 is up
    /// - `MouseX`, `MouseY`: the mouse moved by this number of pixels
    /// - `Click`: a mouse button went down
    /// - `Lock`: the page caught the mouse (1) or lost it (0)
    /// - `Blur`: the window lost the keyboard
    pub fn input(&mut self, control: &str, value: f64) {
        let is_on = value != 0.0;
        match control {
            "Lock" => self.is_caught = is_on,
            "Blur" => self.held.clear(),
            "Click" => self.click(),
            "MouseX" | "MouseY" if !self.is_caught || self.is_reading() => {}
            "MouseX" => self.player.turn(value * MOUSE_TURN, 0.0),
            "MouseY" => self.player.turn(0.0, -value * MOUSE_TURN),
            key if is_on => self.press(key),
            key => self.held.retain(|held| held != key),
        }
    }

    fn click(&mut self) {
        let Some(aim) = self.aim.filter(|_| self.is_caught && !self.is_reading()) else {
            return;
        };
        self.open = Some(Book {
            address: aim.address,
            left: 0,
        });
    }

    fn press(&mut self, key: &str) {
        let is_repeat = self.is_held(key);
        if is_repeat {
            return;
        }
        self.held.push(key.to_owned());
        if key == "F3" {
            self.is_measured = !self.is_measured;
        }
        let Some(book) = &mut self.open else { return };
        match key {
            "Space" => self.open = None,
            "KeyD" => book.left = (book.left + 2).min(PAGES - 2),
            "KeyA" => book.left = book.left.saturating_sub(2),
            _ => {}
        }
    }

    /// Moves everything on to `time`, in milliseconds.
    pub fn step(&mut self, time: f64) {
        let ms = time - self.time;
        self.time = time;
        self.pace.add(ms);
        if self.is_reading() {
            return;
        }
        let seconds = (ms / 1000.0).min(LONGEST_STEP);
        let push = |keys: &[&str]| f64::from(keys.iter().any(|key| self.is_held(key)));
        let turn = push(&["ArrowRight"]) - push(&["ArrowLeft"]);
        let forward = push(&["KeyW", "ArrowUp"]) - push(&["KeyS", "ArrowDown"]);
        let right = push(&["KeyD"]) - push(&["KeyA"]);
        self.player.turn(turn * KEY_TURN * seconds, 0.0);
        self.player.walk(forward, right * SIDE_STEP, seconds);
        let [_, _, eyes] = self.player.axes();
        let spot = tower::look(&self.mesh, self.player.eye(), eyes);
        self.aim = spot
            .and_then(|spot| book_at(self.player.floor + spot.floor, spot.wall, spot.u, spot.v));
    }

    fn is_held(&self, key: &str) -> bool {
        self.held.iter().any(|held| held == key)
    }

    pub fn is_reading(&self) -> bool {
        self.open.is_some()
    }

    pub fn view(&self, ratio: f64) -> View {
        View::new(&self.player, self.aim, ratio)
    }

    pub fn overlay(&self) -> String {
        if let Some(book) = &self.open {
            return overlay::reading(book.address, book.left);
        }
        let speed = self
            .is_measured
            .then(|| [self.pace.fps(), self.pace.scale * 100.0].map(|part| part.round() as u32));
        overlay::walking(self.aim.map(|aim| aim.address), self.is_caught, speed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The mouse is caught, and the eyes point at a book on wall 3, where the person starts.
    fn at_a_book() -> Game {
        let mut game = Game::new();
        game.input("Lock", 1.0);
        game.input("MouseX", -889.0);
        game.input("MouseY", -20.0);
        game.step(16.0);
        game
    }

    fn with_open_book() -> Game {
        let mut game = at_a_book();
        game.input("Click", 1.0);
        game
    }

    fn tap(game: &mut Game, key: &str) {
        game.input(key, 1.0);
        game.input(key, 0.0);
    }

    /// Where the person stands after a second with one key down.
    fn walk_with(key: &str) -> [f64; 3] {
        let mut game = Game::new();
        game.input(key, 1.0);
        (0..=60).for_each(|frame| game.step(f64::from(frame) * 16.7));
        game.player.eye()
    }

    #[test]
    fn click_opens_the_aimed_book_and_space_closes_it() {
        let mut game = at_a_book();
        assert!(
            game.overlay()
                .contains("Floor 0 · Wall 3 · Shelf 3 · Book ")
        );
        assert!(!game.is_reading());
        game.input("Click", 1.0);
        assert!(game.is_reading());
        assert!(
            game.overlay()
                .contains("<h1>Floor 0 · Wall 3 · Shelf 3 · Book ")
        );
        tap(&mut game, "Space");
        assert!(!game.is_reading());
    }

    #[test]
    fn first_click_only_catches_the_mouse() {
        let mut game = at_a_book();
        game.input("Lock", 0.0);
        game.input("Click", 1.0);
        assert!(!game.is_reading());
    }

    #[test]
    fn click_on_no_book_opens_nothing() {
        let mut game = at_a_book();
        game.input("MouseY", 600.0);
        game.step(32.0);
        game.input("Click", 1.0);
        assert!(!game.is_reading());
    }

    #[test]
    fn pages_turn_two_by_two_and_stop_at_the_covers() {
        let mut game = with_open_book();
        tap(&mut game, "KeyA");
        assert!(game.overlay().contains("<p>1</p>"));
        (0..300).for_each(|_| tap(&mut game, "KeyD"));
        assert!(game.overlay().contains("<p>409</p>") && game.overlay().contains("<p>410</p>"));
        tap(&mut game, "KeyA");
        assert!(game.overlay().contains("<p>407</p>"));
    }

    #[test]
    fn key_that_stays_down_turns_one_page() {
        let mut game = with_open_book();
        (0..5).for_each(|_| game.input("KeyD", 1.0));
        assert!(game.overlay().contains("<p>3</p>"));
    }

    #[test]
    fn click_during_reading_keeps_the_page() {
        let mut game = with_open_book();
        tap(&mut game, "KeyD");
        game.input("Click", 1.0);
        assert!(game.overlay().contains("<p>3</p>"));
    }

    #[test]
    fn reader_stands_still() {
        let mut game = with_open_book();
        let before = (game.player.eye(), game.player.axes());
        game.input("KeyW", 1.0);
        game.input("MouseX", 300.0);
        (2..60).for_each(|frame| game.step(f64::from(frame) * 16.0));
        assert_eq!((game.player.eye(), game.player.axes()), before);
    }

    #[test]
    fn keys_walk_in_four_directions() {
        let start = Game::new().player;
        let [right, _, forward] = start.axes();
        let moved = |key: &str, axis: [f64; 3]| {
            let [x, y] = [0, 1].map(|n| walk_with(key)[n] - start.eye()[n]);
            x * axis[0] + y * axis[1]
        };
        assert!(moved("KeyW", forward) > 1.0 && moved("KeyS", forward) < -1.0);
        assert!(moved("KeyD", right) > 0.2 && moved("KeyA", right) < -0.2);
        assert_eq!(walk_with("ArrowUp"), walk_with("KeyW"));
        assert_eq!(walk_with("ArrowDown"), walk_with("KeyS"));
    }

    #[test]
    fn right_arrow_turns_right() {
        let mut game = Game::new();
        let [right, _, _] = game.player.axes();
        game.input("ArrowRight", 1.0);
        (0..20).for_each(|frame| game.step(f64::from(frame) * 16.7));
        let [_, _, forward] = game.player.axes();
        assert!(forward[0] * right[0] + forward[1] * right[1] > 0.3);
    }

    #[test]
    fn free_mouse_does_not_turn_the_eyes() {
        let mut game = Game::new();
        let before = game.player.axes();
        game.input("MouseX", 100.0);
        assert_eq!(game.player.axes(), before);
    }

    #[test]
    fn window_without_keyboard_stops_the_walk() {
        let mut game = Game::new();
        game.input("KeyW", 1.0);
        game.input("Blur", 1.0);
        let before = game.player.eye();
        (0..60).for_each(|frame| game.step(f64::from(frame) * 16.7));
        assert!((game.player.eye()[0] - before[0]).abs() < 1e-9);
    }

    #[test]
    fn long_pause_is_one_short_step() {
        let mut game = Game::new();
        game.input("KeyW", 1.0);
        let before = game.player.eye();
        game.step(60_000.0);
        assert!((game.player.eye()[0] - before[0]).hypot(game.player.eye()[1] - before[1]) < 0.2);
    }

    #[test]
    fn view_marks_the_aimed_book() {
        let view = at_a_book().view(1.6);
        assert_eq!(view.aimed, 3);
        assert!(view.edges[0] < view.edges[2] && view.edges[1] < view.edges[3]);
        assert_eq!(Game::new().view(1.6).aimed, -1);
    }

    #[test]
    fn view_is_as_wide_as_the_window() {
        let [across, up] = Game::new().view(2.0).lens;
        assert!((up / across - 2.0).abs() < 1e-6);
    }

    #[test]
    fn f3_shows_and_hides_the_speed() {
        let mut game = Game::new();
        tap(&mut game, "F3");
        assert!(game.overlay().contains("fps"));
        tap(&mut game, "F3");
        assert!(!game.overlay().contains("fps"));
    }
}
