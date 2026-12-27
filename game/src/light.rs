//! Light and color. The only light is just behind the eyes.

/// Steps of brightness. The level is the root of the light, because eyes see small changes in the dark.
const LEVELS: usize = 1024;
const LEVEL: f32 = 310.0;

/// The light.
const POWER: f32 = 32.0;
const FALL: f32 = 2.3;
const NEAR: f32 = 3.0;
const BOUNCE: f32 = 0.008;
/// The film: how it takes bright, very bright and dark places.
const PRESS: f32 = 1.1;
const WHITE: f32 = 0.14;
const TOE: f32 = 0.06;

/// Entries of the distance table for one meter.
const FINE: f32 = 32.0;
const FARTHEST: usize = 40;

/// The stairs have this number of paints.
const SURFACES: usize = 6;

pub struct Light {
    /// By distance: the light for every meter between the lamp and the plane of a surface, and the light that comes from everywhere.
    lamp: Vec<[f32; 2]>,
    /// By level: what the light does to red, green and blue. Dim light is more red.
    tints: Vec<[f32; 3]>,
    /// By the root of a brightness: the number for the screen.
    screen: Vec<u32>,
    /// The paints of the walls: a color, and how bright it is.
    known: Vec<(Color, f64)>,
    /// The color on the screen, by paint and level. The surfaces of the stairs are the first paints.
    colors: Vec<u32>,
}

pub type Color = [u8; 3];

impl Light {
    pub fn new() -> Self {
        let lamp = |n: usize| {
            let far = (n as f32 / FINE).max(0.1);
            [
                POWER / (far * (far.powf(FALL) + NEAR)),
                POWER * BOUNCE / (1.0 + far * far * 0.12),
            ]
        };
        let tint = |n: usize| {
            let light = (n as f32 / LEVEL).powi(2);
            [light, light.powf(1.08) * 0.73, light.powf(1.2) * 0.44]
        };
        // a row can get its paint in several parts, and every part is rounded: 252 leaves room for that
        let screen = |n: usize| ((n as f32 / 1023.0).powf(2.0 / 2.2) * 252.0 + 0.5) as u32;
        let mut light = Self {
            lamp: (0..FARTHEST * FINE as usize + 2).map(lamp).collect(),
            tints: (0..LEVELS).map(tint).collect(),
            screen: (0..1024).map(screen).collect(),
            known: vec![],
            colors: vec![],
        };
        let surfaces = [
            [0.34, 0.255, 0.165],
            [0.62, 0.47, 0.30],
            [0.26, 0.195, 0.13],
            [0.42, 0.315, 0.20],
            [0.23, 0.125, 0.065],
            [0.10, 0.085, 0.075],
        ];
        for paint in surfaces {
            light.add(paint);
        }
        light
    }

    /// The number of a paint for walls. The same paint always has the same number.
    pub fn number(&mut self, color: Color, bright: f64) -> u8 {
        let known = self
            .known
            .iter()
            .position(|known| *known == (color, bright))
            .unwrap_or_else(|| {
                self.known.push((color, bright));
                self.add(
                    color.map(|part| (f64::from(part) * bright / 255.0).min(1.0).powf(2.2) as f32),
                );
                self.known.len() - 1
            });
        (SURFACES + known) as u8
    }

    fn add(&mut self, paint: [f32; 3]) {
        let colors: Vec<_> = (0..LEVELS)
            .map(|level| self.color(paint, level as f32))
            .collect();
        self.colors.extend(colors);
    }

    /// The color of a paint at a level.
    pub fn shade(&self, paint: u8, level: f32) -> u32 {
        self.colors[usize::from(paint) * LEVELS + level as usize]
    }

    /// The colors of a paint, by level.
    pub fn colors(&self, paint: u8) -> &[u32] {
        &self.colors[usize::from(paint) * LEVELS..][..LEVELS]
    }

    /// The level on a surface. `far` is the distance to the lamp, squared, and `plane` is the distance from the lamp to the plane
    /// of the surface.
    pub fn level(&self, far: f32, plane: f32) -> f32 {
        let place = (far.sqrt() * FINE).min((FARTHEST * FINE as usize) as f32);
        let n = place as usize;
        let [[near_a, all_a], [near_b, all_b]] = [self.lamp[n], self.lamp[n + 1]];
        let part = place - n as f32;
        let strength = near_a + (near_b - near_a) * part;
        let everywhere = all_a + (all_b - all_a) * part;
        ((plane * strength + everywhere).sqrt() * LEVEL).min(LEVELS as f32 - 1.0)
    }

    /// The level of the aimed book.
    pub fn bright(level: f32) -> f32 {
        (level * 1.225).max(0.949 * LEVEL).min(LEVELS as f32 - 1.0)
    }

    /// The color of the screen for a paint in this light.
    fn color(&self, paint: [f32; 3], level: f32) -> u32 {
        let tint = self.tints[level as usize];
        let [red, green, blue] = [paint[0] * tint[0], paint[1] * tint[1], paint[2] * tint[2]];
        let top = red.max(green).max(blue) + 1e-5;
        let toe = top / (top + TOE);
        let press = (1.0 - WHITE) / (1.0 + top * toe * PRESS);
        let part = |part: f32| {
            let part = part * toe;
            self.screen
                [((part * press + part * WHITE / (1.0 + part * PRESS)).sqrt() * 1023.0) as usize]
        };
        part(red) | part(green) << 8 | part(blue) << 16 | 0xff00_0000
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    impl Light {
        /// Everything has the same color.
        pub fn even(gray: u32) -> Self {
            let color = (gray * 0x01_0101) | 0xff00_0000;
            let light = Self::new();
            Self {
                screen: vec![gray; 1024],
                colors: vec![color; LEVELS * SURFACES],
                ..light
            }
        }

        /// Every paint has its number as its gray.
        pub fn by_number() -> Self {
            let color = |paint: u32| (paint * 0x01_0101) | 0xff00_0000;
            Self {
                colors: (0..256)
                    .flat_map(|paint| vec![color(paint); LEVELS])
                    .collect(),
                ..Self::new()
            }
        }

        /// Every surface of the stairs has its own gray, and all walls have the same.
        pub fn by_paint() -> Self {
            let color = |paint: usize| (Self::gray(paint as u8) * 0x01_0101) | 0xff00_0000;
            Self {
                colors: (0..256)
                    .flat_map(|paint| vec![color(paint); LEVELS])
                    .collect(),
                ..Self::new()
            }
        }

        pub fn gray(paint: u8) -> u32 {
            (u32::from(paint).min(SURFACES as u32) + 1) * 20
        }
    }

    fn brightness(color: u32) -> u32 {
        (color & 255) + (color >> 8 & 255) + (color >> 16 & 255)
    }

    #[test]
    fn near_things_are_bright_and_far_things_are_black() {
        let light = Light::new();
        let shine = |far: f32| brightness(light.color([0.5; 3], light.level(far * far, far)));
        assert!(shine(1.0) > 500, "{}", shine(1.0));
        assert!((0..30).all(|n| shine(n as f32 + 1.0) <= shine(n as f32 + 0.5)));
        assert!(shine(25.0) < 40, "{}", shine(25.0));
    }

    #[test]
    fn faces_get_more_light_than_edges() {
        let light = Light::new();
        assert!(light.level(9.0, 3.0) > light.level(9.0, 1.0) * 1.5);
        assert!(light.level(9.0, 0.0) > 0.0);
    }

    #[test]
    fn white_paint_near_the_lamp_does_not_break_the_tables() {
        let light = Light::new();
        assert_eq!(light.color([1.0; 3], light.level(0.0, 0.5)) >> 24, 255);
        assert_eq!(
            light.color([1.0; 3], Light::bright(light.level(0.0, 9.0))) >> 24,
            255
        );
    }

    #[test]
    fn every_paint_has_its_own_number() {
        let mut light = Light::new();
        let red = light.number([200, 0, 0], 1.0);
        let dark_red = light.number([200, 0, 0], 0.5);
        assert!(red != dark_red && light.number([200, 0, 0], 1.0) == red);
        let shine = |paint: u8| light.colors(paint)[500] & 255;
        assert!(shine(red) > shine(dark_red) + 30 && shine(dark_red) > 30);
    }

    #[test]
    fn aimed_book_is_always_visible() {
        let light = Light::new();
        assert!(brightness(light.color([0.05; 3], Light::bright(0.0))) > 60);
    }
}
