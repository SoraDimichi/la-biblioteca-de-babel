//! The person who walks over the map: where the feet are and where the eyes look.

use crate::picture::View;
use crate::shelf::Aim;
use crate::tower::{LAP_FLOORS, LAP_HEIGHT, climb, keep_inside};

/// Meters per second.
const SPEED: f32 = 3.5;
const EYE_HEIGHT: f32 = 2.0;
/// Up and down, the picture only slides. More than this looks wrong.
const HIGHEST_RISE: f32 = 1.2;

pub struct Player {
    place: [f32; 2],
    /// The direction of the eyes on the map, in radians.
    yaw: f32,
    /// How much the middle of the view rises for every meter forward.
    rise: f32,
    pub floor: i32,
}

impl Player {
    pub fn new() -> Self {
        Self {
            place: [-3.766, -0.8],
            yaw: 5.89,
            rise: -0.05,
            floor: 0,
        }
    }

    pub fn turn(&mut self, right: f32, up: f32) {
        self.yaw += right;
        self.rise = (self.rise + up).clamp(-HIGHEST_RISE, HIGHEST_RISE);
    }

    /// `forward` and `right` go from -1 to 1.
    pub fn walk(&mut self, forward: f32, right: f32, seconds: f32) {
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

    pub fn view(&self, aim: Option<Aim>) -> View {
        let (sin, cos) = self.yaw.sin_cos();
        View {
            place: self.place,
            height: climb(self.place) + EYE_HEIGHT,
            forward: [cos, sin],
            rise: self.rise,
            floor: self.floor,
            aim,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tower::FLOOR_HEIGHT;
    use std::f32::consts::{FRAC_PI_2, TAU};

    fn height(player: &Player) -> f32 {
        player.floor as f32 * FLOOR_HEIGHT + player.view(None).height
    }

    /// Follows the stairs for one lap, and gives the heights of the eyes on the way.
    fn lap(player: &mut Player, forward: f32, seconds: f32) -> Vec<f32> {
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
        assert!(
            heights
                .windows(2)
                .all(|pair| (0.02..0.05).contains(&(pair[1] - pair[0])))
        );
    }

    #[test]
    fn right_is_right_of_forward() {
        let mut player = Player::new();
        let [fx, fy] = player.view(None).forward;
        let right = |[x, y]: [f32; 2]| fx * y - fy * x;
        player.turn(0.1, 0.0);
        assert!(right(player.view(None).forward) > 0.09);
        let [x, y] = player.place;
        player.walk(0.0, 1.0, 0.05);
        assert!(right([player.place[0] - x, player.place[1] - y]) > 0.1);
    }

    #[test]
    fn eyes_do_not_look_straight_up_or_down() {
        let mut player = Player::new();
        player.turn(0.0, 100.0);
        assert_eq!(player.view(None).rise, HIGHEST_RISE);
        player.turn(0.0, -100.0);
        assert_eq!(player.view(None).rise, -HIGHEST_RISE);
    }
}
