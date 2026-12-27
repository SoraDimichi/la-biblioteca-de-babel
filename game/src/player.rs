//! The person who walks: where the feet are and where the eyes look.

use crate::tower::{FLOOR_HEIGHT, climb, keep_inside};

/// Meters per second.
const SPEED: f64 = 3.5;
const EYE_HEIGHT: f64 = 2.0;

pub struct Player {
    place: [f64; 2],
    yaw: f64,
    pitch: f64,
    pub floor: i32,
    /// Height of the feet above the start of the current floor.
    feet: f64,
}

impl Player {
    pub fn new() -> Self {
        let place = [-3.766, -0.8];
        Self {
            place,
            yaw: 5.472,
            pitch: -0.2,
            floor: 0,
            feet: climb(place) * FLOOR_HEIGHT,
        }
    }

    /// Turns the eyes, in radians.
    pub fn turn(&mut self, right: f64, up: f64) {
        self.yaw += right;
        self.pitch = (self.pitch + up).clamp(-1.45, 1.45);
    }

    /// `forward` and `right` go from -1 to 1.
    pub fn walk(&mut self, forward: f64, right: f64, seconds: f64) {
        let (sin, cos) = self.yaw.sin_cos();
        let way = SPEED * seconds;
        let [x, y] = self.place;
        let before = climb(self.place);
        self.place = keep_inside([
            x + (cos * forward - sin * right) * way,
            y + (sin * forward + cos * right) * way,
        ]);
        let after = climb(self.place);
        // the lap ends where the next floor starts
        let floors = (before - after).round();
        self.floor += floors as i32;
        self.feet -= floors * FLOOR_HEIGHT;
        self.feet += (after * FLOOR_HEIGHT - self.feet) * (1.0 - (-12.0 * seconds).exp());
    }

    pub fn eye(&self) -> [f64; 3] {
        [self.place[0], self.place[1], self.feet + EYE_HEIGHT]
    }

    /// Directions of the eyes: right, up and forward.
    pub fn axes(&self) -> [[f64; 3]; 3] {
        let (sin, cos) = self.yaw.sin_cos();
        let (rise, flat) = self.pitch.sin_cos();
        [
            [-sin, cos, 0.0],
            [-cos * rise, -sin * rise, flat],
            [cos * flat, sin * flat, rise],
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn height(player: &Player) -> f64 {
        f64::from(player.floor) * FLOOR_HEIGHT + player.eye()[2]
    }

    /// Follows the walkway for one lap, and gives the heights of the eyes on the way.
    fn lap(player: &mut Player, forward: f64, seconds: f64) -> Vec<f64> {
        let angle = |player: &Player| player.place[1].atan2(player.place[0]);
        let mut walked = 0.0;
        let mut heights = vec![height(player)];
        while walked < std::f64::consts::TAU {
            let before = angle(player);
            player.yaw = before + std::f64::consts::FRAC_PI_2;
            player.walk(forward, 0.0, seconds);
            walked += (angle(player) - before).sin().abs();
            heights.push(height(player));
        }
        heights
    }

    #[test]
    fn one_lap_goes_one_floor_up_or_down() {
        for fps in [30.0, 144.0] {
            let mut player = Player::new();
            let up = lap(&mut player, 1.0, 1.0 / fps);
            assert_eq!(player.floor, 1);
            assert!(
                (up[up.len() - 1] - up[0] - FLOOR_HEIGHT).abs() < 0.2,
                "{fps} fps"
            );
            lap(&mut player, -1.0, 1.0 / fps);
            assert_eq!(player.floor, 0);
        }
    }

    #[test]
    fn eyes_never_jump_on_the_stairs() {
        let heights = lap(&mut Player::new(), 1.0, 1.0 / 60.0);
        let highest = heights
            .windows(2)
            .map(|pair| (pair[1] - pair[0]).abs())
            .fold(0.0, f64::max);
        assert!(highest < 0.06, "{highest}");
    }

    #[test]
    fn person_starts_on_the_floor() {
        let mut player = Player::new();
        let before = height(&player);
        player.walk(0.0, 0.0, 10.0);
        assert!((height(&player) - before).abs() < 0.01);
    }

    #[test]
    fn right_is_right_of_forward() {
        let mut player = Player::new();
        let [right, _, forward] = player.axes();
        player.turn(0.1, 0.0);
        let [_, _, turned] = player.axes();
        let part = |a: [f64; 3], b: [f64; 3]| a.iter().zip(b).map(|(a, b)| a * b).sum::<f64>();
        assert!(part(turned, right) > 0.09 && part(turned, forward) < 1.0);
        let start = player.place;
        player.walk(0.0, 1.0, 0.05);
        assert!(
            (player.place[0] - start[0]) * right[0] + (player.place[1] - start[1]) * right[1] > 0.0
        );
    }

    #[test]
    fn eyes_look_almost_straight_up_and_down() {
        let mut player = Player::new();
        player.turn(0.0, 100.0);
        assert!((0.99..1.0).contains(&player.axes()[2][2]));
        player.turn(0.0, -100.0);
        assert!((-1.0..-0.99).contains(&player.axes()[2][2]));
    }
}
