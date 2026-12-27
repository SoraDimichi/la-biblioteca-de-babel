//! What the graphics card gets: two shaders, and the numbers that change with every frame.

use crate::player::Player;
use crate::shelf::{Aim, HIGH, WALLS, WIDE};
use crate::stack::{FLOORS, place};
use crate::tower::{FLOOR_HEIGHT, FRONT, LAP_HEIGHT, RAIL, STEP, UNDERSIDE};

/// From the bottom to the top of the picture, in degrees.
const FIELD_OF_VIEW: f64 = 58.0;

/// The shaders see this as the block `View` below, member by member.
#[repr(C)]
pub struct View {
    pub eye: [f32; 3],
    pub floor_height: f32,
    pub right: [f32; 4],
    pub up: [f32; 4],
    pub forward: [f32; 4],
    /// Edges of the aimed book, in pixels of its wall.
    pub edges: [f32; 4],
    pub lens: [f32; 2],
    /// Place of the current floor in the stack of pictures.
    pub base: i32,
    /// The picture with the aimed book, or -1.
    pub aimed: i32,
}

impl View {
    /// `ratio` is the width of the picture for a height of 1.
    pub fn new(player: &Player, aim: Option<Aim>, ratio: f64) -> Self {
        let wide = |[x, y, z]: [f64; 3]| [x as f32, y as f32, z as f32, 0.0];
        let [right, up, forward] = player.axes().map(wide);
        let lens = 1.0 / (FIELD_OF_VIEW / 2.0).to_radians().tan();
        Self {
            eye: player.eye().map(|part| part as f32),
            floor_height: FLOOR_HEIGHT as f32,
            right,
            up,
            forward,
            edges: aim.map_or([0.0; 4], |aim| aim.edges),
            lens: [(lens / ratio) as f32, lens as f32],
            base: place(player.floor) as i32,
            aimed: aim.map_or(-1, |aim| {
                (place(aim.address.floor) * WALLS + aim.address.wall) as i32
            }),
        }
    }
}

pub fn shaders() -> [String; 2] {
    let head = format!(
        "#version 300 es
precision highp float;
precision highp int;
const vec2 PICTURE = vec2({WIDE}, {HIGH});
const float LAP_HEIGHT = {}., TAU = 6.2831853;
const int FLOORS = {FLOORS}, WALLS = {WALLS}, STEP = {STEP}, UNDERSIDE = {UNDERSIDE}, FRONT = {FRONT}, RAIL = {RAIL};
layout(std140) uniform View {{
  vec3 eye;
  float floor_height;
  vec3 right, up, forward;
  vec4 edges;
  vec2 lens;
  int base, aimed;
}};
",
        LAP_HEIGHT as u32
    );
    [include_str!("tower.vert"), include_str!("tower.frag")].map(|shader| format!("{head}{shader}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shaders_start_with_their_version_and_know_the_tower() {
        for shader in shaders() {
            assert!(shader.starts_with("#version 300 es\n"));
            assert!(shader.contains("FLOORS = 21, WALLS = 6, STEP = 6"));
            assert!(shader.contains("void main()"));
        }
    }
}
