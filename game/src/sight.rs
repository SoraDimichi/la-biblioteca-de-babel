//! What the eyes point at: the middle of the picture. It uses the same rays as the picture, so the aimed book is the visible book.

use crate::picture::View;
use crate::raycaster::{End, Painter, Raycaster, WallPoint};
use crate::shelf::{Aim, book_at};
use crate::tower::FLOOR_HEIGHT;
#[cfg(test)]
use crate::wood::BALUSTER;

/// Eyes read no books that are further away.
const FARTHEST: f32 = 12.0;

/// The book in the middle of the view. The steps and the handrail hide books. The thin balusters do not.
pub fn aim(map: &Raycaster, view: &View) -> Option<Aim> {
    let mut sight = Sight {
        height: view.height,
        rise: view.rise(),
        hit: None,
    };
    map.cast(&view.ray(0.0), &mut sight);
    let Some(Hit::Wall(point)) = &sight.hit else {
        return None;
    };
    if point.at / view.pitch.cos() > FARTHEST {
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
    expect(dead_code, reason = "tests compare the distance and the paint")
)]
pub enum Hit {
    Wall(WallPoint),
    /// The distance, and the place in the picture of the wood.
    Wood(f32, [f32; 2]),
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

    fn meet(&mut self, at: f32, spot: [f32; 2]) {
        if self.hit.is_none() {
            self.hit = Some(Hit::Wood(at, spot));
        }
    }

    /// The line meets a floor or a ceiling when it changes from one copy of it to the next one: down through a floor, or up
    /// through a ceiling.
    fn cross(&mut self, [from, to]: [End; 2], is_floor: bool) {
        let [a, b] = [from, to].map(|end| (self.height_at(end.at) - end.height) / FLOOR_HEIGHT);
        if a.floor() != b.floor() && (a > b) == is_floor {
            // a steep line can meet several copies: the first one counts
            let plane = if is_floor { a.floor() } else { a.floor() + 1.0 };
            let part = (plane - a) / (b - a);
            let between = |from: f32, to: f32| from + (to - from) * part;
            let spot = [0, 1].map(|n| between(from.spot[n], to.spot[n]));
            self.meet(between(from.at, to.at), spot);
        }
    }
}

impl Painter for Sight {
    fn face(&mut self, at: f32, [low, high]: [f32; 2], _plane: f32, spot: [f32; 2]) {
        if (self.height_at(at) - low).rem_euclid(FLOOR_HEIGHT) < high - low {
            self.meet(at, spot);
        }
    }

    fn floor(&mut self, from: End, to: End) {
        self.cross([from, to], true);
    }

    fn ceiling(&mut self, from: End, to: End) {
        self.cross([from, to], false);
    }

    fn baluster(&mut self, _at: f32, _heights: [f32; 2], _aside: f32) {}

    fn wall(&mut self, point: WallPoint) {
        if self.hit.is_none() {
            self.hit = Some(Hit::Wall(point));
        }
    }

    fn is_done(&self) -> bool {
        self.hit.is_some()
    }
}

/// A line of sight for tests. It sees the balusters too.
#[cfg(test)]
pub struct Eyes {
    pub sight: Sight,
    /// The distance to a baluster that hides everything else, and its half: left or right.
    pub baluster: Option<(f32, usize)>,
}

#[cfg(test)]
impl Eyes {
    pub fn new(height: f32, rise: f32) -> Self {
        Self {
            sight: Sight {
                height,
                rise,
                hit: None,
            },
            baluster: None,
        }
    }
}

#[cfg(test)]
impl Painter for Eyes {
    fn face(&mut self, at: f32, heights: [f32; 2], plane: f32, spot: [f32; 2]) {
        self.sight.face(at, heights, plane, spot);
    }

    fn floor(&mut self, from: End, to: End) {
        self.sight.floor(from, to);
    }

    fn ceiling(&mut self, from: End, to: End) {
        self.sight.ceiling(from, to);
    }

    fn baluster(&mut self, at: f32, [low, high]: [f32; 2], aside: f32) {
        let part = (self.sight.height_at(at) - low).rem_euclid(FLOOR_HEIGHT) / (high - low);
        let wide = BALUSTER.get((part * BALUSTER.len() as f32) as usize);
        if !self.is_done() && wide.is_some_and(|wide| aside.abs() < *wide) {
            self.baluster = Some((at, usize::from(aside < 0.0)));
        }
    }

    fn wall(&mut self, point: WallPoint) {
        self.sight.wall(point);
    }

    fn is_done(&self) -> bool {
        self.sight.is_done() || self.baluster.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lens::STEEPEST;
    use crate::random::SeededRandom;
    use crate::shelf::{SHELVES, WALLS, WIDE};
    use crate::tower::{LAP_FLOORS, WALL, climb, keep_inside, outward};

    /// Somebody on the stairs of floor 0 looks at a point.
    fn random_view(random: &mut SeededRandom, [x, y]: [f32; 2], height: f32) -> View {
        let place = keep_inside([(); 2].map(|_| random.share() as f32 * 10.0 - 5.0));
        let way = [x - place[0], y - place[1]];
        let far = way[0].hypot(way[1]);
        let eyes = climb(place) + 2.0;
        View {
            place,
            height: eyes,
            forward: way.map(|part| part / far),
            pitch: ((height - eyes) / far).atan(),
            floor: 0,
            aim: None,
        }
    }

    #[test]
    fn every_book_can_be_read() {
        let map = Raycaster::new();
        let mut random = SeededRandom::new(9);
        for place in 0..WALLS * SHELVES * WIDE {
            let (wall, row, x) = (
                place / WIDE / SHELVES,
                place / WIDE % SHELVES + 1,
                place % WIDE,
            );
            let u = (x as f32 + 0.5) / WIDE as f32;
            let [ox, oy] = outward(wall);
            let along = (u - 0.5) * 5.0;
            let point = [ox * WALL - oy * along, oy * WALL + ox * along];
            let bottom = ((wall as f32 + u) * 2.0).floor();
            // nobody walks on these floors: people read their books from the floors below and above
            let books = [1, 1 - LAP_FLOORS as i32].map(|floor| {
                (
                    floor,
                    book_at(floor, wall, u.into(), (row as f64 + 0.5) / 6.0),
                )
            });
            let is_read = |_: u32| {
                books.iter().any(|(floor, book)| {
                    let up = (3.2 + random.share() as f32 * 6.0) / 16.0;
                    let height = *floor as f32 * FLOOR_HEIGHT + bottom + row as f32 + up;
                    let view = random_view(&mut random, point, height);
                    view.pitch.abs() < STEEPEST && aim(&map, &view) == *book
                })
            };
            assert!((0..3000).any(is_read), "wall {wall}, row {row}, column {x}");
        }
    }

    #[test]
    fn far_books_are_out_of_reach() {
        let map = Raycaster::new();
        let mut random = SeededRandom::new(2);
        let mut far = 0;
        for _ in 0..5000 {
            let height = random.share() as f32 * 30.0 - 15.0;
            let view = random_view(&mut random, [0.0, 0.0], height);
            let mut sight = Sight {
                height: view.height,
                rise: view.rise(),
                hit: None,
            };
            map.cast(&view.ray(0.0), &mut sight);
            let Some(Hit::Wall(point)) = sight.hit else {
                continue;
            };
            if point.at.hypot(point.at * view.rise()) > 12.0 {
                assert!(aim(&map, &view).is_none());
                far += 1;
            }
        }
        assert!(far > 100, "{far}");
    }
}
