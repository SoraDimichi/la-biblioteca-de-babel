//! Keeps the game smooth: a slow machine gets a picture with fewer pixels.

/// Frames to measure before a decision.
const WINDOW: usize = 10;
/// Milliseconds of a frame that is too slow, and of a good one.
const SLOW: f64 = 24.0;
const GOOD: f64 = 16.0;
const SMALLEST: f64 = 0.35;

pub struct Pace {
    /// Share of the full width and height of the picture.
    pub scale: f64,
    times: Vec<f64>,
    /// Milliseconds of a normal frame: now, and with all pixels.
    now: f64,
    full: f64,
    is_settled: bool,
}

impl Pace {
    pub fn new() -> Self {
        Self {
            scale: 1.0,
            times: vec![],
            now: 1000.0 / 60.0,
            full: 0.0,
            is_settled: false,
        }
    }

    /// Takes the milliseconds since the last frame.
    pub fn add(&mut self, ms: f64) {
        self.times.push(ms);
        if self.times.len() < WINDOW {
            return;
        }
        self.times.sort_unstable_by(f64::total_cmp);
        self.now = self.times[WINDOW / 2];
        self.times.clear();
        if self.now < SLOW || self.is_settled {
            return;
        }
        if self.scale == 1.0 {
            self.full = self.now;
        }
        if self.scale > SMALLEST {
            // half the pixels take half the time
            self.scale = (self.scale * (GOOD / self.now).sqrt()).max(SMALLEST);
            return;
        }
        // Still slow with the fewest pixels. If they did not help, the screen or the processor is slow: give them back.
        self.is_settled = true;
        if self.now > self.full * 0.9 {
            self.scale = 1.0;
        }
    }

    pub fn fps(&self) -> f64 {
        1000.0 / self.now
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Runs a machine whose frame time depends on the size of the picture.
    fn run(frame: impl Fn(f64) -> f64) -> Pace {
        let mut pace = Pace::new();
        (0..1000).for_each(|_| pace.add(frame(pace.scale)));
        pace
    }

    #[test]
    fn fast_machine_keeps_all_pixels() {
        let pace = run(|_| 16.7);
        assert_eq!(pace.scale, 1.0);
        assert!((pace.fps() - 60.0).abs() < 1.0);
    }

    #[test]
    fn slow_machine_loses_pixels_until_it_is_fast() {
        let pace = run(|scale| 10.0 + 40.0 * scale * scale);
        assert!((0.4..0.6).contains(&pace.scale), "{}", pace.scale);
        assert!(pace.fps() > 41.0);
    }

    #[test]
    fn very_slow_machine_stays_at_the_smallest_picture() {
        let pace = run(|scale| 40.0 + 100.0 * scale * scale);
        assert_eq!(pace.scale, 0.35);
    }

    #[test]
    fn slow_machine_waits_less_than_two_seconds() {
        let frame = |scale: f64| 15.0 + 100.0 * scale * scale;
        let mut pace = Pace::new();
        let mut waited = 0.0;
        while waited < 2000.0 {
            waited += frame(pace.scale);
            pace.add(frame(pace.scale));
        }
        assert!(frame(pace.scale) < 33.0, "{}", pace.scale);
    }

    #[test]
    fn slow_screen_gets_its_pixels_back() {
        assert_eq!(run(|_| 33.3).scale, 1.0);
    }

    #[test]
    fn one_long_pause_changes_nothing() {
        let mut pace = run(|_| 16.7);
        pace.add(60_000.0);
        (0..100).for_each(|_| pace.add(16.7));
        assert_eq!(pace.scale, 1.0);
    }
}
