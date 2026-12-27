//! Keeps the game smooth: a slow machine gets a picture with larger pixels.

/// Milliseconds of a frame that is too slow, and of a good one.
const SLOW: f64 = 24.0;
const GOOD: f64 = 16.0;
const COARSEST: usize = 4;
/// Seconds without slow frames before the pixels get smaller again. Every slow time doubles the wait, up to a minute.
const FIRST_WAIT: u32 = 5;
const LONGEST_WAIT: u32 = 60;

pub struct Pace {
    /// One pixel of the picture is as wide and as high as this number of pixels of the screen.
    pub coarse: usize,
    times: Vec<f64>,
    /// Milliseconds of a normal frame.
    now: f64,
    /// A frame that takes longer than this is slow.
    limit: f64,
    wait: u32,
    next_wait: u32,
}

impl Pace {
    pub fn new() -> Self {
        Self {
            coarse: 1,
            times: vec![],
            now: GOOD,
            limit: SLOW,
            wait: 0,
            next_wait: FIRST_WAIT,
        }
    }

    /// Takes the milliseconds that a frame needed.
    pub fn add(&mut self, ms: f64) {
        self.times.push(ms);
        // one decision in a second
        if self.times.len() < 5 || self.times.iter().sum::<f64>() < 1000.0 {
            return;
        }
        self.times.sort_unstable_by(f64::total_cmp);
        self.now = self.times[self.times.len() / 2];
        self.times.clear();
        if self.now < SLOW {
            self.limit = SLOW;
        }
        if self.now < self.limit {
            self.refine();
        } else {
            self.coarsen();
        }
    }

    fn refine(&mut self) {
        if self.wait > 0 {
            self.wait -= 1;
            return;
        }
        self.coarse = (self.coarse - 1).max(1);
    }

    fn coarsen(&mut self) {
        if self.coarse < COARSEST {
            self.coarse += 1;
            self.wait = self.next_wait;
            self.next_wait = (self.next_wait * 2).min(LONGEST_WAIT);
            return;
        }
        // Even the largest pixels are slow. Accept this speed, and look for the smallest pixels that keep it.
        self.limit = self.now * 1.2;
        self.wait = 0;
    }
}

/// Counts the frames of a second.
pub struct Meter {
    /// 0 until the first count.
    pub fps: u32,
    frames: u32,
    start: f64,
}

impl Meter {
    pub fn new() -> Self {
        Self {
            fps: 0,
            frames: 0,
            start: f64::NEG_INFINITY,
        }
    }

    /// A frame comes at a time in milliseconds. The number changes twice in a second, so eyes can read it.
    pub fn count(&mut self, time: f64) {
        self.frames += 1;
        let span = time - self.start;
        if span < 500.0 {
            return;
        }
        self.fps = (f64::from(self.frames) * 1000.0 / span).round() as u32;
        (self.frames, self.start) = (0, time);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    impl Pace {
        /// Runs for some seconds on a machine whose frame time depends on the size of the pixels.
        fn run(&mut self, seconds: f64, frame: impl Fn(f64) -> f64) {
            let mut ms = 0.0;
            while ms < seconds * 1000.0 {
                let time = frame(self.coarse as f64);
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
    fn fast_machine_keeps_small_pixels() {
        let pace = run(60.0, |_| 16.7);
        assert_eq!(pace.coarse, 1);
        assert!((1000.0 / pace.now - 60.0).abs() < 1.0);
    }

    #[test]
    fn slow_machine_gets_larger_pixels_in_a_few_seconds() {
        assert_eq!(run(2.0, |coarse| 16.0 + 20.0 / coarse / coarse).coarse, 2);
        assert_eq!(run(5.0, |coarse| 5.0 + 60.0 / coarse).coarse, 4);
    }

    #[test]
    fn slow_machine_is_fast_almost_all_the_time() {
        let frame = |coarse: f64| 10.0 + 30.0 / coarse / coarse;
        let mut pace = run(60.0, frame);
        let is_slow = |_: &u32| {
            pace.run(1.0, frame);
            pace.now > 1000.0 / 41.0
        };
        let slow_seconds = (0..600).filter(is_slow).count();
        assert!(slow_seconds < 20, "{slow_seconds} of 600 seconds are slow");
    }

    #[test]
    fn slow_screen_keeps_small_pixels() {
        assert_eq!(run(60.0, |_| 33.3).coarse, 1);
    }

    #[test]
    fn slow_start_on_a_slow_screen_is_forgotten() {
        let mut pace = run(1.2, |_| 50.0);
        pace.run(60.0, |_| 33.3);
        assert_eq!(pace.coarse, 1);
    }

    #[test]
    fn pixels_are_only_as_large_as_it_helps() {
        // the screen shows a new picture every 16.7 ms
        let frame = |coarse: f64| ((22.0 + 12.0 / coarse / coarse) / 16.7).ceil() * 16.7;
        assert_eq!(run(300.0, frame).coarse, 2);
    }

    #[test]
    fn short_busy_moment_changes_nothing() {
        let mut pace = run(5.0, |_| 16.7);
        pace.run(0.3, |_| 50.0);
        pace.run(1.5, |_| 16.7);
        assert_eq!(pace.coarse, 1);
    }

    #[test]
    fn long_pause_changes_nothing() {
        let mut pace = run(5.0, |_| 16.7);
        pace.add(60_000.0);
        pace.run(1.5, |_| 16.7);
        assert_eq!(pace.coarse, 1);
    }

    #[test]
    fn small_pixels_come_back_after_a_busy_time() {
        let mut pace = run(5.0, |_| 16.7);
        for _ in 0..5 {
            pace.run(4.0, |_| 50.0);
            pace.run(120.0, |_| 16.7);
            assert_eq!(pace.coarse, 1);
        }
    }
}
