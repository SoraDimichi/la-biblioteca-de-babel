//! The game: what a person does, sees and reads. Nothing here knows about the browser.

use crate::address::Address;
use crate::overlay;
use crate::picture::View;
use crate::player::Player;
use crate::raycaster::Raycaster;
use crate::shelf::Aim;
use crate::sight;
use crate::text::PAGES;

/// Turn for one pixel of the mouse, and for one second with an arrow key.
const MOUSE_TURN: f32 = 0.0025;
const KEY_TURN: f32 = 2.0;
/// Steps to the side are slower than steps forward.
const SIDE_STEP: f32 = 0.7;

pub struct Game {
    pub map: Raycaster,
    pub player: Player,
    aim: Option<Aim>,
    open: Option<Book>,
    held: Vec<String>,
    is_caught: bool,
    is_measured: bool,
}

struct Book {
    address: Address,
    /// Left page, from 0.
    left: usize,
}

impl Game {
    pub fn new() -> Self {
        Self {
            map: Raycaster::new(),
            player: Player::new(),
            aim: None,
            open: None,
            held: vec![],
            is_caught: false,
            is_measured: true,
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
            "MouseX" => self.player.turn(value as f32 * MOUSE_TURN, 0.0),
            "MouseY" => self.player.turn(0.0, -value as f32 * MOUSE_TURN),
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

    /// Lets some time pass.
    pub fn step(&mut self, seconds: f32) {
        if self.is_reading() {
            return;
        }
        let push = |keys: &[&str]| f32::from(u8::from(keys.iter().any(|key| self.is_held(key))));
        let turn = push(&["ArrowRight"]) - push(&["ArrowLeft"]);
        let forward = push(&["KeyW", "ArrowUp"]) - push(&["KeyS", "ArrowDown"]);
        let right = push(&["KeyD"]) - push(&["KeyA"]);
        self.player.turn(turn * KEY_TURN * seconds, 0.0);
        self.player.walk(forward, right * SIDE_STEP, seconds);
        self.aim = sight::aim(&self.map, &self.player.view(None));
    }

    fn is_held(&self, key: &str) -> bool {
        self.held.iter().any(|held| held == key)
    }

    pub fn is_reading(&self) -> bool {
        self.open.is_some()
    }

    pub fn view(&self) -> View {
        self.player.view(self.aim)
    }

    /// `fps` is the number of frames of a second, or 0 when nobody knows it yet.
    pub fn overlay(&self, fps: u32) -> String {
        if let Some(book) = &self.open {
            return overlay::reading(book.address, book.left);
        }
        overlay::walking(
            self.aim.map(|aim| aim.address),
            self.is_caught,
            Some(fps).filter(|fps| self.is_measured && *fps > 0),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: f32 = 1.0 / 60.0;
    const SPEED: u32 = 60;

    /// The mouse is caught, and the eyes point at a book on wall 3, where the person starts.
    fn at_a_book() -> Game {
        let mut game = Game::new();
        game.input("Lock", 1.0);
        game.input("MouseX", -889.0);
        game.input("MouseY", -20.0);
        game.step(0.0);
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
    fn walk_with(key: &str) -> [f32; 2] {
        let mut game = Game::new();
        game.input(key, 1.0);
        (0..60).for_each(|_| game.step(FRAME));
        game.view().place
    }

    #[test]
    fn click_opens_the_aimed_book_and_space_closes_it() {
        let mut game = at_a_book();
        assert!(
            game.overlay(SPEED)
                .contains("Floor 0 · Wall 3 · Shelf 3 · Book ")
        );
        assert!(!game.is_reading());
        game.input("Click", 1.0);
        assert!(game.is_reading());
        assert!(
            game.overlay(SPEED)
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
        // down along the stairs
        let mut game = Game::new();
        game.input("Lock", 1.0);
        game.input("MouseX", -388.0);
        game.input("MouseY", 2000.0);
        game.step(FRAME);
        game.input("Click", 1.0);
        assert!(!game.is_reading());
    }

    #[test]
    fn pages_turn_two_by_two_and_stop_at_the_covers() {
        let mut game = with_open_book();
        tap(&mut game, "KeyA");
        assert!(game.overlay(SPEED).contains("<p>1</p>"));
        (0..300).for_each(|_| tap(&mut game, "KeyD"));
        assert!(
            game.overlay(SPEED).contains("<p>409</p>")
                && game.overlay(SPEED).contains("<p>410</p>")
        );
        tap(&mut game, "KeyA");
        assert!(game.overlay(SPEED).contains("<p>407</p>"));
    }

    #[test]
    fn key_that_stays_down_turns_one_page() {
        let mut game = with_open_book();
        (0..5).for_each(|_| game.input("KeyD", 1.0));
        assert!(game.overlay(SPEED).contains("<p>3</p>"));
    }

    #[test]
    fn click_during_reading_keeps_the_page() {
        let mut game = with_open_book();
        tap(&mut game, "KeyD");
        game.input("Click", 1.0);
        assert!(game.overlay(SPEED).contains("<p>3</p>"));
    }

    #[test]
    fn reader_stands_still() {
        let mut game = with_open_book();
        let before = game.view();
        game.input("KeyW", 1.0);
        game.input("MouseX", 300.0);
        (0..60).for_each(|_| game.step(FRAME));
        assert!(game.view() == before);
    }

    #[test]
    fn keys_walk_in_four_directions() {
        let start = Game::new().view();
        let [fx, fy] = start.forward;
        let moved = |key: &str| {
            let [x, y] = [0, 1].map(|n| walk_with(key)[n] - start.place[n]);
            [x * fx + y * fy, fx * y - fy * x]
        };
        assert!(moved("KeyW")[0] > 0.2 && moved("KeyS")[0] < -0.2);
        assert!(moved("KeyD")[1] > 0.2 && moved("KeyA")[1] < -0.2);
        assert_eq!(walk_with("ArrowUp"), walk_with("KeyW"));
        assert_eq!(walk_with("ArrowDown"), walk_with("KeyS"));
    }

    #[test]
    fn right_arrow_turns_right() {
        let mut game = Game::new();
        let [fx, fy] = game.view().forward;
        game.input("ArrowRight", 1.0);
        (0..20).for_each(|_| game.step(FRAME));
        let [x, y] = game.view().forward;
        assert!(fx * y - fy * x > 0.3);
    }

    #[test]
    fn free_mouse_does_not_turn_the_eyes() {
        let mut game = Game::new();
        let before = game.view();
        game.input("MouseX", 100.0);
        assert!(game.view() == before);
    }

    #[test]
    fn window_without_keyboard_stops_the_walk() {
        let mut game = Game::new();
        game.input("KeyW", 1.0);
        game.input("Blur", 1.0);
        let before = game.view().place;
        (0..60).for_each(|_| game.step(FRAME));
        assert_eq!(game.view().place, before);
    }

    #[test]
    fn view_marks_the_aimed_book() {
        let aim = at_a_book().view().aim.unwrap();
        assert_eq!(
            (aim.address.floor, aim.address.wall, aim.address.shelf),
            (0, 3, 3)
        );
        assert!(Game::new().view().aim.is_none());
    }

    #[test]
    fn f3_hides_and_shows_the_meter() {
        let mut game = Game::new();
        assert!(game.overlay(SPEED).contains("60 fps") && !game.overlay(0).contains("fps"));
        tap(&mut game, "F3");
        assert!(!game.overlay(SPEED).contains("fps"));
        tap(&mut game, "F3");
        assert!(game.overlay(SPEED).contains("60 fps"));
    }
}
