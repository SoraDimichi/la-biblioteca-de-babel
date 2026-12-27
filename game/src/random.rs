/// Random numbers that repeat for the same seed (xoshiro128**).
pub struct SeededRandom([u32; 4]);

impl SeededRandom {
    pub fn new(seed: u32) -> Self {
        let a = splitmix(seed);
        let b = splitmix(a);
        let c = splitmix(b);
        Self([a, b, c, splitmix(c)])
    }

    fn bits(&mut self) -> u32 {
        let [a, b, c, d] = &mut self.0;
        let result = b.wrapping_mul(5).rotate_left(7).wrapping_mul(9);
        let shifted = *b << 9;
        *c ^= *a;
        *d ^= *b;
        *b ^= *c;
        *a ^= *d;
        *c ^= shifted;
        *d = d.rotate_left(11);
        result
    }

    /// From 0 up to 1, without 1.
    pub fn share(&mut self) -> f64 {
        f64::from(self.bits()) / 4_294_967_296.0
    }

    /// From `low` to `high`, both included.
    pub fn int(&mut self, low: usize, high: usize) -> usize {
        low + (self.share() * (high - low + 1) as f64) as usize
    }

    pub fn one<T: Copy>(&mut self, list: &[T]) -> T {
        list[self.int(0, list.len() - 1)]
    }
}

fn splitmix(state: u32) -> u32 {
    let mixed = state.wrapping_add(0x9e3779b9);
    let mixed = (mixed ^ (mixed >> 16)).wrapping_mul(0x21f0aaad);
    let mixed = (mixed ^ (mixed >> 15)).wrapping_mul(0x735a2d97);
    mixed ^ (mixed >> 15)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_keep_the_old_order() {
        // from the first version of the game, which was written in TypeScript
        let mut random = SeededRandom::new(42);
        assert_eq!(
            [(); 5].map(|_| random.bits()),
            [1962818870, 1222316584, 3741832822, 3850430075, 671138601]
        );
        let mut random = SeededRandom::new(u32::MAX);
        assert_eq!(
            [(); 5].map(|_| random.bits()),
            [696241826, 760868925, 3356891147, 3570395685, 2844075664]
        );
        let mut random = SeededRandom::new(99);
        assert_eq!(
            [(); 12].map(|_| random.int(0, 24)),
            [0, 21, 2, 17, 21, 9, 3, 20, 0, 10, 12, 18]
        );
    }

    #[test]
    fn numbers_stay_in_range() {
        let mut random = SeededRandom::new(12345);
        for _ in 0..10_000 {
            assert!((0.0..1.0).contains(&random.share()));
            assert!((3..=5).contains(&random.int(3, 5)));
        }
    }
}
