use std::time::Duration;

/// Frame bookkeeping for a looping animation: decides which frame to show.
///
/// This type knows nothing about sprites or pixels; it only counts time.
///
/// # Examples
///
/// ```
/// use std::time::Duration;
/// use desktop_cat::sim::Animation;
///
/// let mut walk = Animation::new(4, Duration::from_millis(100));
/// assert_eq!(walk.current_frame(), 0);
///
/// // Not enough time has passed to switch frames.
/// assert!(!walk.advance(Duration::from_millis(60)));
///
/// // 60 ms + 60 ms crosses the 100 ms boundary once.
/// assert!(walk.advance(Duration::from_millis(60)));
/// assert_eq!(walk.current_frame(), 1);
/// ```
#[derive(Debug, Clone)]
pub struct Animation {
    frame_count: usize,
    frame_duration: Duration,
    current: usize,
    elapsed: Duration,
}

impl Animation {
    /// Creates an animation of `frame_count` frames, each shown for
    /// `frame_duration`.
    ///
    /// # Panics
    ///
    /// Panics if `frame_count` is zero or `frame_duration` is zero.
    ///
    /// ```should_panic
    /// use std::time::Duration;
    /// use desktop_cat::sim::Animation;
    ///
    /// let _ = Animation::new(0, Duration::from_millis(100));
    /// ```
    pub fn new(frame_count: usize, frame_duration: Duration) -> Self {
        assert!(frame_count > 0, "an animation needs at least one frame");
        assert!(
            !frame_duration.is_zero(),
            "frame duration must be greater than zero"
        );
        Self {
            frame_count,
            frame_duration,
            current: 0,
            elapsed: Duration::ZERO,
        }
    }

    /// Index of the frame that should currently be displayed.
    pub fn current_frame(&self) -> usize {
        self.current
    }

    /// Moves time forward by `dt`.
    ///
    /// Returns `true` if the displayed frame changed, i.e. a redraw is needed.
    pub fn advance(&mut self, dt: Duration) -> bool {
        self.elapsed += dt;

        let period = self.frame_duration.as_nanos();
        let steps = self.elapsed.as_nanos() / period;
        if steps == 0 {
            return false;
        }

        // Keep the remainder so no time is lost between calls.
        self.elapsed = Duration::from_nanos((self.elapsed.as_nanos() % period) as u64);

        let before = self.current;
        let advance_by = (steps % self.frame_count as u128) as usize;
        self.current = (self.current + advance_by) % self.frame_count;
        self.current != before
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    const MS_100: Duration = Duration::from_millis(100);

    #[test]
    fn no_change_before_duration() {
        let mut a = Animation::new(4, MS_100);
        assert!(!a.advance(Duration::from_millis(60)));
        assert_eq!(a.current_frame(), 0);
    }

    #[test]
    fn advances_and_wraps() {
        let mut a = Animation::new(3, MS_100);
        assert!(a.advance(MS_100));
        assert_eq!(a.current_frame(), 1);
        a.advance(MS_100);
        a.advance(MS_100);
        assert_eq!(a.current_frame(), 0); // wrapped after three frames
    }

    #[test]
    fn leftover_time_carries_over() {
        let mut a = Animation::new(4, MS_100);
        a.advance(Duration::from_millis(60));
        assert!(a.advance(Duration::from_millis(60))); // 120 ms in total
        assert_eq!(a.current_frame(), 1);
    }

    #[test]
    fn a_single_frame_animation_never_reports_a_change() {
        let mut a = Animation::new(1, MS_100);
        assert!(!a.advance(Duration::from_secs(5)));
        assert_eq!(a.current_frame(), 0);
    }

    #[test]
    #[should_panic(expected = "greater than zero")]
    fn zero_frame_duration_is_rejected() {
        let _ = Animation::new(2, Duration::ZERO);
    }

    proptest! {
        #[test]
        fn frame_index_matches_total_elapsed_time(
            frame_count in 1usize..32,
            frame_ms in 1u64..1000,
            steps_ms in prop::collection::vec(0u64..10_000, 0..50),
        ) {
            let mut anim = Animation::new(frame_count, Duration::from_millis(frame_ms));
            let mut total_ms = 0u64;

            for ms in steps_ms {
                let before = anim.current_frame();
                let changed = anim.advance(Duration::from_millis(ms));
                total_ms += ms;

                let expected = (total_ms / frame_ms) % frame_count as u64;
                prop_assert_eq!(anim.current_frame() as u64, expected);
                prop_assert_eq!(changed, anim.current_frame() != before);
            }
        }
    }
}
