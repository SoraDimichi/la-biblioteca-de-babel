//! What the eyes point at: the middle of the picture. It uses the same rays as the picture, so the aimed book is the visible book.

use crate::picture::View;
use crate::raycaster::{End, Painter, Raycaster, Surface, WallPoint};
use crate::shelf::{Aim, book_at};
use crate::tower::FLOOR_HEIGHT;

/// Eyes read no books that are further away.
const FARTHEST: f32 = 12.0;

/// The book in the middle of the view. Steps hide books, and the handrail too. The thin bars do not.
pub fn aim(map: &Raycaster, view: &View) -> Option<Aim> {
    let mut sight = Sight {
        height: view.height,
        rise: view.rise,
        hit: None,
    };
    map.cast(&view.ray(0.0), &mut sight);
    let Some(Hit::Wall(point)) = &sight.hit else {
        return None;
    };
    if point.at * (1.0 + view.rise * view.rise).sqrt() > FARTHEST {
        return None;
    }
    let floors = (sight.height_at(point.at) - point.bottom()) / FLOOR_HEIGHT;
    let floor = view.floor + floors.floor() as i32;
    book_at(
        floor,
        point.wall,
        f64::from(point.u),
        f64::from(floors - floors.floor()),
    )
}

#[cfg_attr(
    not(test),
    expect(dead_code, reason = "tests compare the surface and the distance")
)]
pub enum Hit {
    Wall(WallPoint),
    Other(Surface, f32),
}

/// One line that rises by `rise` for every meter forward.
pub struct Sight {
    pub height: f32,
    pub rise: f32,
    pub hit: Option<Hit>,
}

impl Sight {
    fn height_at(&self, at: f32) -> f32 {
        self.height + self.rise * at
    }

    fn meet(&mut self, surface: Surface, at: f32) {
        if self.hit.is_none() {
            self.hit = Some(Hit::Other(surface, at));
        }
    }

    /// The line meets a floor or a ceiling when it changes from one copy of it to the next one: down through a floor, or up
    /// through a ceiling.
    fn cross(&mut self, surface: Surface, [from, to]: [End; 2], is_floor: bool) {
        let [a, b] = [from, to].map(|end| (self.height_at(end.at) - end.height) / FLOOR_HEIGHT);
        if a.floor() != b.floor() && (a > b) == is_floor {
            let plane = if is_floor { a.floor() } else { b.floor() };
            self.meet(surface, from.at + (to.at - from.at) * (plane - a) / (b - a));
        }
    }
}

impl Painter for Sight {
    fn face(&mut self, surface: Surface, at: f32, [low, high]: [f32; 2], _plane: f32) {
        if (self.height_at(at) - low).rem_euclid(FLOOR_HEIGHT) < high - low {
            self.meet(surface, at);
        }
    }

    fn floor(&mut self, surface: Surface, from: End, to: End) {
        self.cross(surface, [from, to], true);
    }

    fn ceiling(&mut self, surface: Surface, from: End, to: End) {
        self.cross(surface, [from, to], false);
    }

    fn bar(&mut self, _at: f32, _heights: [f32; 2], _aside: f32) {}

    fn wall(&mut self, point: WallPoint) {
        if self.hit.is_none() {
            self.hit = Some(Hit::Wall(point));
        }
    }

    fn is_done(&self) -> bool {
        self.hit.is_some()
    }
}
