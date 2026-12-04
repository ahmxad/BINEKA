//! A repeating timer driven by elapsed time instead of a clock.

use std::time::Duration;

/// Reports once every `period` of accumulated time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Interval {
    period: Duration,
    elapsed: Duration,
}

impl Interval {
    /// Creates an interval that fires after every `period`.
    pub fn new(period: Duration) -> Self {
        Self {
            period,
            elapsed: Duration::ZERO,
        }
    }

    /// Adds `dt` and returns `true` if the period has passed. The
    /// accumulated time is reset when it fires.
    pub fn advance(&mut self, dt: Duration) -> bool {
        self.elapsed += dt;
        if self.elapsed < self.period {
            return false;
        }
        self.elapsed = Duration::ZERO;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SECOND: Duration = Duration::from_secs(1);

    #[test]
    fn does_not_fire_before_the_period() {
        let mut interval = Interval::new(2 * SECOND);
        assert!(!interval.advance(SECOND));
    }

    #[test]
    fn fires_when_the_period_is_reached() {
        let mut interval = Interval::new(2 * SECOND);
        assert!(!interval.advance(SECOND));
        assert!(interval.advance(SECOND));
    }

    #[test]
    fn fires_when_a_single_step_overshoots() {
        let mut interval = Interval::new(SECOND);
        assert!(interval.advance(5 * SECOND));
    }

    #[test]
    fn restarts_after_firing() {
        let mut interval = Interval::new(2 * SECOND);
        assert!(interval.advance(2 * SECOND));
        assert!(!interval.advance(SECOND));
        assert!(interval.advance(SECOND));
    }

    #[test]
    fn small_steps_add_up() {
        let mut interval = Interval::new(SECOND);
        let step = Duration::from_millis(80);
        let mut fired = 0;
        for _ in 0..25 {
            if interval.advance(step) {
                fired += 1;
            }
        }
        // Fires at the 13th step (1040 ms); the remaining 12 steps (960 ms) are not enough.
        assert_eq!(fired, 1);
    }

    #[test]
    fn zero_period_fires_every_time() {
        let mut interval = Interval::new(Duration::ZERO);
        assert!(interval.advance(Duration::ZERO));
        assert!(interval.advance(Duration::from_millis(1)));
    }
}
