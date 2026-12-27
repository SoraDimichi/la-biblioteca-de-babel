//! The person who walks: where the feet are and where the eyes look.

use crate::tower::{LAP_FLOORS, LAP_HEIGHT, climb, keep_inside};

/// Meters per second.
const SPEED: f64 = 3.5;
const EYE_HEIGHT: f64 = 2.0;

pub struct Player {
    place: [f64; 2],
    yaw: f64,
    pitch: f64,
    pub floor: i32,
}

impl Player {
    pub fn new() -> Self {
        Self {
            place: [-3.766, -0.8],
            yaw: 5.89,
            pitch: -0.05,
            floor: 0,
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
        let place = keep_inside([
            x + (cos * forward - sin * right) * way,
            y + (sin * forward + cos * right) * way,
        ]);
        // a lap ends where the next one starts
        let laps = ((climb(self.place) - climb(place)) / LAP_HEIGHT).round() as i32;
        self.floor += laps * LAP_FLOORS as i32;
        self.place = place;
    }

    pub fn eye(&self) -> [f64; 3] {
        [self.place[0], self.place[1], climb(self.place) + EYE_HEIGHT]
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
    use crate::tower::FLOOR_HEIGHT;
    use std::f64::consts::{FRAC_PI_2, TAU};

    fn height(player: &Player) -> f64 {
        f64::from(player.floor) * FLOOR_HEIGHT + player.eye()[2]
    }

    /// Follows the stairs for one lap, and gives the heights of the eyes on the way.
    fn lap(player: &mut Player, forward: f64, seconds: f64) -> Vec<f64> {
        let angle = |player: &Player| player.place[1].atan2(player.place[0]);
        let mut walked = 0.0;
        let mut heights = vec![height(player)];
        while walked < TAU {
            let before = angle(player);
            player.yaw = before + FRAC_PI_2;
            player.walk(forward, 0.0, seconds);
            walked += (angle(player) - before).sin().abs();
            heights.push(height(player));
        }
        heights
    }

    #[test]
    fn one_lap_goes_two_floors_up_or_down() {
        for fps in [30.0, 144.0] {
            let mut player = Player::new();
            let up = lap(&mut player, 1.0, 1.0 / fps);
            assert_eq!(player.floor, 2);
            assert!(
                (up[up.len() - 1] - up[0] - LAP_HEIGHT).abs() < 0.2,
                "{fps} fps"
            );
            lap(&mut player, -1.0, 1.0 / fps);
            assert_eq!(player.floor, 0);
        }
    }

    #[test]
    fn eyes_rise_evenly() {
        let heights = lap(&mut Player::new(), 1.0, 1.0 / 60.0);
        let rises: Vec<_> = heights.windows(2).map(|pair| pair[1] - pair[0]).collect();
        assert!(rises.iter().all(|rise| (0.02..0.05).contains(rise)));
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
