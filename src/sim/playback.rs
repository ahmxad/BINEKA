use std::time::Duration;

/// A one-shot animation: plays its frames once, then stays on the last frame
/// and reports that it is finished.
///
/// Used for short moments such as the cat landing when it is put down.
///
/// # Examples
///
/// ```
/// use std::time::Duration;
/// use bineka::sim::Playback;
///
/// let mut landing = Playback::new(3, Duration::from_millis(100));
/// assert_eq!(landing.current_frame(), 0);
/// assert!(!landing.is_finished());
///
/// landing.advance(Duration::from_millis(250));
/// assert_eq!(landing.current_frame(), 2);
/// assert!(!landing.is_finished());
///
/// landing.advance(Duration::from_millis(100));
/// assert!(landing.is_finished());
/// assert_eq!(landing.current_frame(), 2); // stays on the last frame
/// ```
#[derive(Debug, Clone)]
pub struct Playback {
    frame_count: usize,
    frame_duration: Duration,
    elapsed: Duration,
}

impl Playback {
    /// Creates a playback of `frame_count` frames, each shown for
    /// `frame_duration`.
    ///
    /// # Panics
    ///
    /// Panics if `frame_count` is zero or `frame_duration` is zero.
    pub fn new(frame_count: usize, frame_duration: Duration) -> Self {
        assert!(frame_count > 0, "a playback needs at least one frame");
        assert!(
            !frame_duration.is_zero(),
            "frame duration must be greater than zero"
        );
        Self {
            frame_count,
            frame_duration,
            elapsed: Duration::ZERO,
        }
    }

    /// Index of the frame that should currently be displayed.
    pub fn current_frame(&self) -> usize {
        let index = self.elapsed.as_nanos() / self.frame_duration.as_nanos();
        (index as usize).min(self.frame_count - 1)
    }

    /// Returns `true` once every frame has been shown for its full duration.
    pub fn is_finished(&self) -> bool {
        self.elapsed >= self.frame_duration * self.frame_count as u32
    }

    /// Moves time forward by `dt`. Returns `true` if the displayed frame
    /// changed.
    pub fn advance(&mut self, dt: Duration) -> bool {
        let before = self.current_frame();
        self.elapsed += dt;
        self.current_frame() != before
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    const MS_100: Duration = Duration::from_millis(100);

    #[test]
    fn starts_on_the_first_frame() {
        let p = Playback::new(4, MS_100);
        assert_eq!(p.current_frame(), 0);
        assert!(!p.is_finished());
    }

    #[test]
    fn reports_frame_changes() {
        let mut p = Playback::new(4, MS_100);
        assert!(!p.advance(Duration::from_millis(50)));
        assert!(p.advance(Duration::from_millis(60)));
        assert_eq!(p.current_frame(), 1);
    }

    #[test]
    fn finishes_after_all_frames_and_holds_the_last_one() {
        let mut p = Playback::new(3, MS_100);
        p.advance(Duration::from_millis(299));
        assert!(!p.is_finished());
        p.advance(Duration::from_millis(1));
        assert!(p.is_finished());
        p.advance(Duration::from_secs(10));
        assert_eq!(p.current_frame(), 2);
    }

    #[test]
    #[should_panic(expected = "at least one frame")]
    fn rejects_zero_frames() {
        let _ = Playback::new(0, MS_100);
    }

    proptest! {
        #[test]
        fn frame_is_always_in_range_and_never_goes_backwards(
            frame_count in 1usize..16,
            frame_ms in 1u64..500,
            steps_ms in prop::collection::vec(0u64..2_000, 0..40),
        ) {
            let mut p = Playback::new(frame_count, Duration::from_millis(frame_ms));
            let mut last = 0;
            let mut total = 0u64;
            for ms in steps_ms {
                p.advance(Duration::from_millis(ms));
                total += ms;
                prop_assert!(p.current_frame() < frame_count);
                prop_assert!(p.current_frame() >= last);
                prop_assert_eq!(p.is_finished(), total >= frame_ms * frame_count as u64);
                last = p.current_frame();
            }
        }
    }
}
