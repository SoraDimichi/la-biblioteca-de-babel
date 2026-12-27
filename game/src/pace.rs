//! Keeps the game smooth: a slow machine gets a picture with fewer pixels.

/// Milliseconds of a frame that is too slow, and of a good one.
const SLOW: f64 = 24.0;
const GOOD: f64 = 16.0;
const SMALLEST: f64 = 0.35;
/// Seconds without slow frames before the picture grows again. Every slow time doubles the wait, up to a minute.
const FIRST_WAIT: u32 = 5;
const LONGEST_WAIT: u32 = 60;

pub struct Pace {
    /// Share of the full width and height of the picture.
    pub scale: f64,
    times: Vec<f64>,
    /// Milliseconds of a normal frame: now, and when the picture had all pixels.
    now: f64,
    full: f64,
    /// A frame that takes longer than this is slow.
    limit: f64,
    wait: u32,
    next_wait: u32,
}

impl Pace {
    pub fn new() -> Self {
        Self {
            scale: 1.0,
            times: vec![],
            now: GOOD,
            full: GOOD,
            limit: SLOW,
            wait: 0,
            next_wait: FIRST_WAIT,
        }
    }

    /// Takes the milliseconds since the last frame.
    pub fn add(&mut self, ms: f64) {
        self.times.push(ms);
        // one decision in a second
        if self.times.len() < 5 || self.times.iter().sum::<f64>() < 1000.0 {
            return;
        }
        self.times.sort_unstable_by(f64::total_cmp);
        self.now = self.times[self.times.len() / 2];
        self.times.clear();
        if self.scale == 1.0 {
            self.full = self.now;
        }
        if self.now < SLOW {
            self.limit = SLOW;
        }
        if self.now < self.limit {
            self.grow();
        } else {
            self.shrink();
        }
    }

    fn grow(&mut self) {
        if self.wait > 0 {
            self.wait -= 1;
            return;
        }
        self.scale = (self.scale * 1.25).min(1.0);
    }

    fn shrink(&mut self) {
        if self.scale > SMALLEST {
            // half the pixels take half the time
            self.scale = (self.scale * (GOOD / self.now).sqrt()).max(SMALLEST);
            self.wait = self.next_wait;
            self.next_wait = (self.next_wait * 2).min(LONGEST_WAIT);
            return;
        }
        // Fewer pixels did not help: the screen or the processor is slow. Show all pixels, and accept this speed.
        if self.now > self.full * 0.9 {
            self.limit = self.now * 1.2;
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

    impl Pace {
        /// Runs for some seconds on a machine whose frame time depends on the size of the picture.
        fn run(&mut self, seconds: f64, frame: impl Fn(f64) -> f64) {
            let mut ms = 0.0;
            while ms < seconds * 1000.0 {
                let time = frame(self.scale);
                self.add(time);
                ms += time;
            }
        }
    }

    fn run(seconds: f64, frame: impl Fn(f64) -> f64) -> Pace {
        let mut pace = Pace::new();
        pace.run(seconds, frame);
        pace
    }

    #[test]
    fn fast_machine_keeps_all_pixels() {
        let pace = run(60.0, |_| 16.7);
        assert_eq!(pace.scale, 1.0);
        assert!((pace.fps() - 60.0).abs() < 1.0);
    }

    #[test]
    fn slow_machine_gets_a_fast_picture_in_three_seconds() {
        let frame = |scale: f64| 15.0 + 100.0 * scale * scale;
        let pace = run(3.0, frame);
        assert!(frame(pace.scale) < 33.0, "{}", pace.scale);
    }

    #[test]
    fn slow_machine_is_fast_almost_all_the_time() {
        let frame = |scale: f64| 10.0 + 40.0 * scale * scale;
        let mut pace = run(60.0, frame);
        let slow_seconds = (0..600)
            .filter(|_| {
                pace.run(1.0, frame);
                pace.fps() < 41.0
            })
            .count();
        assert!(slow_seconds < 20, "{slow_seconds} of 600 seconds are slow");
    }

    #[test]
    fn very_slow_machine_stays_at_the_smallest_picture() {
        assert_eq!(
            run(60.0, |scale| 40.0 + 100.0 * scale * scale).scale,
            SMALLEST
        );
    }

    #[test]
    fn slow_screen_gets_all_pixels() {
        let pace = run(60.0, |_| 33.3);
        assert_eq!(pace.scale, 1.0);
    }

    #[test]
    fn short_busy_moment_changes_nothing() {
        let mut pace = run(5.0, |_| 16.7);
        pace.run(0.3, |_| 50.0);
        pace.run(1.5, |_| 16.7);
        assert_eq!(pace.scale, 1.0);
    }

    #[test]
    fn long_pause_changes_nothing() {
        let mut pace = run(5.0, |_| 16.7);
        pace.add(60_000.0);
        pace.run(1.5, |_| 16.7);
        assert_eq!(pace.scale, 1.0);
    }

    #[test]
    fn pixels_come_back_after_a_busy_time() {
        let mut pace = run(5.0, |_| 16.7);
        for _ in 0..5 {
            pace.run(4.0, |_| 50.0);
            pace.run(120.0, |_| 16.7);
            assert_eq!(pace.scale, 1.0);
        }
        // and the machine still gets help when the picture is the reason
        let frame = |scale: f64| 15.0 + 100.0 * scale * scale;
        pace.run(6.0, frame);
        assert!(frame(pace.scale) < 33.0, "{}", pace.scale);
    }
}
