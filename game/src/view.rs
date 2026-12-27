//! Where the eyes are and where they look. The game makes a view, and the picture shows what is in it.

use crate::raycaster::Ray;
use crate::shelf::Aim;
use crate::tower::climb;

const EYE_HEIGHT: f32 = 2.0;

#[derive(Clone, Copy, PartialEq)]
pub struct View {
    pub place: [f32; 2],
    /// Height of the eyes above the start of the current floor.
    pub height: f32,
    /// The direction on the map.
    pub forward: [f32; 2],
    /// The angle up or down, in radians. It is positive when the eyes look up.
    pub pitch: f32,
    pub floor: i32,
    /// The book in the middle of the view.
    pub aim: Option<Aim>,
}

impl View {
    /// A person stands at a place on the stairs.
    pub fn new(place: [f32; 2], forward: [f32; 2], pitch: f32, floor: i32) -> Self {
        Self {
            place,
            height: climb(place) + EYE_HEIGHT,
            forward,
            pitch,
            floor,
            aim: None,
        }
    }

    /// How much the middle of the view rises for every meter forward.
    pub fn rise(&self) -> f32 {
        self.pitch.tan()
    }

    /// The ray that goes `right` meters to the right for every meter forward.
    pub fn ray(&self, right: f32) -> Ray {
        Ray::new(self.place, self.forward, right)
    }
}
